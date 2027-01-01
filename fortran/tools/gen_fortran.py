"""Make the Fortran sources from the C header: `python3 -I fortran/tools/gen_fortran.py`.

It writes fortran/src/ricemath_astro_obs.f90 (the module) and fortran/test/replay_dispatch.f90
(the call table of the replay test). It reads only capi/include/ricemath_astroobs.h.
`--check` writes nothing and exits 1 when a file differs.
"""

from __future__ import annotations

import re
import runpy
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
HEADER = ROOT / "capi/include/ricemath_astroobs.h"
KINDS = {"double": "c_double", "float": "c_float"}
PROTO = re.compile(r"^int32_t rm_astroobs_(\w+)\((.*)\);$")


def parse() -> list[dict]:
    """Return one record per C function with a lane (f64 or f32)."""
    sys.path.insert(0, str(ROOT / "tools"))
    added = __import__("gen_c_number_forms").added_names()
    funcs = []
    for line in HEADER.read_text().splitlines():
        m = PROTO.match(line)
        if not m or m.group(1) == "error_kind" or "rm_astroobs_" + m.group(1) in added:
            continue
        name, params = m.group(1), [p.strip() for p in m.group(2).split(", ")]
        lane = "f32" if name.endswith("_f32") else "f64"
        base = name[:-4] if lane == "f32" else name
        kind = KINDS["float" if lane == "f32" else "double"]
        inputs = []
        ints = []
        shape = "scalar"
        for p in params[:-2]:
            if p.startswith("int32_t "):
                ints.append(p.split()[-1])
                inputs.append(p.split()[-1])
            elif p.startswith("size_t"):
                shape = "arrays"
            elif p.startswith("const"):
                inputs.append(p.split("*")[1].strip())
            else:
                inputs.append(p.split()[-1])
        if shape == "arrays":
            shape = "fit" if base == "langley_fit" else "total"
            if shape == "total" and sum(p.startswith("size_t") for p in params) > 1:
                shape = "table"
        funcs.append(
            {"base": base, "lane": lane, "kind": kind, "args": inputs, "shape": shape, "ints": ints}
        )
        if shape == "table":
            funcs[-1]["arrs"] = inputs[:2]
            funcs[-1]["scalars"] = inputs[2:]
    return funcs


UHEADER = ROOT / "capi/include/ricemath_astro_obs_uncertain.h"
UPROTO = re.compile(r"^int32_t rm_astroobs_(\w+)_u\((.*)\);$")


def parse_measured() -> list[dict]:
    """Return the f64 functions that have a measured call and a `_propagate` export."""
    text = UHEADER.read_text()
    funcs = []
    for line in text.splitlines():
        m = UPROTO.match(line)
        if not m or m.group(1).endswith("_f32") or m.group(2).startswith("const uint8_t *settings"):
            continue
        base = m.group(1)
        if f"rm_astroobs_{base}_propagate(" not in text:
            continue
        params = [p.strip() for p in m.group(2).split(", ")]
        names = [p.split()[-1] for p in params if p.startswith("rm_measured ")]
        funcs.append({"base": base, "names": names})
    return funcs


def measured_c(f: dict) -> str:
    """Return the C interface of the `_propagate` export."""
    b = f["base"]
    return (
        f'    function c_{b}_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &\n'
        f'      out_grad, detail) bind(C, name="rm_astroobs_{b}_propagate") result(r)\n'
        "      import :: c_int32_t, c_ptr\n"
        "      type(c_ptr), value :: value, std_dev, corr, out_value, out_std_dev, "
        "out_note, out_grad, detail\n"
        "      integer(c_int32_t) :: r\n"
        f"    end function c_{b}_propagate"
    )


def measured_wrapper(f: dict) -> str:
    """Return the measured specific of one function."""
    b, names = f["base"], f["names"]
    n = len(names)
    lines = [f"  subroutine {b}_measured({', '.join(names)}, out, status, detail, corr)"]
    lines += [f"    type(astroobs_measured), intent(in) :: {a}" for a in names]
    lines += [
        "    type(astroobs_propagated), intent(inout) :: out",
        "    integer(c_int32_t), intent(out) :: status",
        "    type(astroobs_error_detail), intent(inout), optional, target :: detail",
        "    real(c_double), intent(in), optional :: corr(:,:)",
        f"    character(len=32), parameter :: names({n}) = [character(len=32) :: &",
        "      " + ", ".join(f"'{a}'" for a in names) + "]",
        f"    call propagate_run(c_{b}_propagate, [{', '.join(a + '%value' for a in names)}], &",
        f"      [{', '.join(a + '%std_dev' for a in names)}], names, out, status, detail, corr)",
        f"  end subroutine {b}_measured",
    ]
    return "\n".join(lines)


MEASURED_TAIL = """\
  !> Shared body of every measured specific: calls the C propagate export.
  subroutine propagate_run(fn, v, s, names, out, status, detail, corr)
    procedure(c_propagate_fn) :: fn
    real(c_double), intent(in), target :: v(:), s(:)
    character(len=32), intent(in) :: names(:)
    type(astroobs_propagated), intent(inout) :: out
    integer(c_int32_t), intent(out) :: status
    type(astroobs_error_detail), intent(inout), optional, target :: detail
    real(c_double), intent(in), optional :: corr(:,:)
    real(c_double), target :: rm(size(v) * size(v)), grad(8), ov, os
    integer(c_int32_t), target :: note
    integer :: n, i, pos
    n = size(v)
    grad = 0
    if (present(corr)) then
      if (size(corr, 1) /= n .or. size(corr, 2) /= n) then
        status = astroobs_invalid_input
        return
      end if
      rm = reshape(transpose(corr), [n * n])
    end if
    if (present(detail)) then
      if (present(corr)) then
        status = fn(c_loc(v), c_loc(s), c_loc(rm), \
c_loc(ov), c_loc(os), c_loc(note), c_loc(grad), c_loc(detail))
      else
        status = fn(c_loc(v), c_loc(s), c_null_ptr, \
c_loc(ov), c_loc(os), c_loc(note), c_loc(grad), c_loc(detail))
      end if
    else
      if (present(corr)) then
        status = fn(c_loc(v), c_loc(s), c_loc(rm), \
c_loc(ov), c_loc(os), c_loc(note), c_loc(grad), c_null_ptr)
      else
        status = fn(c_loc(v), c_loc(s), c_null_ptr, \
c_loc(ov), c_loc(os), c_loc(note), c_loc(grad), c_null_ptr)
      end if
    end if
    if (status /= astroobs_ok) return
    out%value = ov
    out%std_dev = os
    out%note = note
    out%n = n
    out%gradient = grad
    out%input = ' '
    pos = note / 256
    if (pos >= 1 .and. pos <= n) out%input = names(pos)
    i = 0
  end subroutine propagate_run

  !> An exact measured input (deviation zero).
  function astroobs_exact(value) result(m)
    real(c_double), intent(in) :: value
    type(astroobs_measured) :: m
    m%value = value
    m%std_dev = 0
  end function astroobs_exact

  !> The static text of the kind of a note: "no report", "near_limit", "unavailable" or "unknown".
  function astroobs_note_kind_text(note) result(s)
    integer(c_int32_t), intent(in) :: note
    character(len=:), allocatable :: s
    s = from_c_string(c_note_text(iand(note, 255_c_int32_t)))
  end function astroobs_note_kind_text

  !> The text of the note of a result: the kind, then ": " and the input name when there is one.
  function astroobs_note_text(p) result(s)
    type(astroobs_propagated), intent(in) :: p
    character(len=:), allocatable :: s
    s = astroobs_note_kind_text(p%note)
    if (len_trim(p%input) > 0) s = s // ": " // trim(p%input)
  end function astroobs_note_text

  function astroobs_measured_note_text(p) result(s)
    type(astroobs_propagated), intent(in) :: p
    character(len=:), allocatable :: s
    s = astroobs_note_text(p)
  end function astroobs_measured_note_text

"""


def fill(head: str, items: list[str], tail: str, indent: str = "      ") -> str:
    """Join items with commas and continuation lines, at most 100 columns."""
    lines, cur = [], head
    for i, it in enumerate(items):
        piece = it + (", " if i < len(items) - 1 else tail)
        if len(cur) + len(piece) > 98:
            lines.append(cur.rstrip() + " &")
            cur = indent + piece
        else:
            cur += piece
    lines.append(cur)
    return "\n".join(lines)


HEAD = """\
! Generated by python3 -I fortran/tools/gen_fortran.py from capi/include/ricemath_astroobs.h.
! Do not edit by hand.
module ricemath_astro_obs
  use, intrinsic :: iso_c_binding
  implicit none
  private

  public :: astroobs_error_detail, astroobs_ok, astroobs_invalid_input, astroobs_no_value
  public :: astroobs_null_pointer, astroobs_panic, astroobs_unknown_error
  public :: astroobs_error_kind, astroobs_error_kind_name, astroobs_version
  public :: astroobs_detail_field, astroobs_detail_reason
  public :: astroobs_measured, astroobs_propagated, astroobs_measured_note_text
  public :: astroobs_note_none, astroobs_note_near_limit, astroobs_note_unavailable
  public :: astroobs_note_kind_text, astroobs_note_text, astroobs_exact

  integer(c_int32_t), parameter :: astroobs_note_none = 0_c_int32_t
  integer(c_int32_t), parameter :: astroobs_note_near_limit = 1_c_int32_t
  integer(c_int32_t), parameter :: astroobs_note_unavailable = 2_c_int32_t

  integer(c_int32_t), parameter :: astroobs_ok = 0_c_int32_t
  integer(c_int32_t), parameter :: astroobs_invalid_input = 1_c_int32_t
  integer(c_int32_t), parameter :: astroobs_no_value = 2_c_int32_t
  integer(c_int32_t), parameter :: astroobs_null_pointer = 3_c_int32_t
  integer(c_int32_t), parameter :: astroobs_panic = 4_c_int32_t
  integer(c_int32_t), parameter :: astroobs_unknown_error = 5_c_int32_t

  !> The error detail of the C library; pass it as the optional last argument.
  type, bind(C) :: astroobs_error_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type astroobs_error_detail

  !> A measured input: a value and its standard deviation (same unit as the value).
  type :: astroobs_measured
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
  end type astroobs_measured

  !> A measured result: value, deviation, the full gradient (first n entries), the note and
  !> the name of the input that the note names (blank when there is no note).
  type :: astroobs_propagated
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
    integer(c_int32_t) :: note = 0
    integer :: n = 0
    real(c_double) :: gradient(8) = 0
    character(len=32) :: input = ' '
  end type astroobs_propagated

  type, bind(C) :: line_fit_f64
    real(c_double) :: slope
    real(c_double) :: intercept
  end type line_fit_f64

  type, bind(C) :: line_fit_f32
    real(c_float) :: slope
    real(c_float) :: intercept
  end type line_fit_f32

  abstract interface
    function c_propagate_fn(value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, &
      detail) result(r)
      import :: c_int32_t, c_ptr
      type(c_ptr), value :: value, std_dev, corr, out_value, out_std_dev, out_note, out_grad, detail
      integer(c_int32_t) :: r
    end function c_propagate_fn
  end interface

  interface
    function c_note_text(note) bind(C, name="rm_astro_obs_note_text") result(r)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: note
      type(c_ptr) :: r
    end function c_note_text
    function c_error_kind(code) bind(C, name="rm_astroobs_error_kind") result(r)
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: r
    end function c_error_kind
    function c_error_kind_name(code) bind(C, name="rm_astroobs_error_kind_name") result(r)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: r
    end function c_error_kind_name
    function c_version() bind(C, name="rm_astroobs_version") result(r)
      import :: c_ptr
      type(c_ptr) :: r
    end function c_version
"""


def decl_arg(f: dict, a: str, attr: str) -> str:
    """Return the declaration of one scalar argument: a whole-number selector or a real."""
    if a in f["ints"]:
        return f"      integer(c_int32_t), {attr} :: {a}"
    return f"      real({f['kind']}), {attr} :: {a}"


def c_interface(f: dict) -> str:
    """Return the interface body of one C function."""
    n, kind, lane = f["base"], f["kind"], f["lane"]
    cname = f"rm_astroobs_{n}" + ("_f32" if lane == "f32" else "")
    fname = f"c_{n}_{lane}"
    if f["shape"] == "table":
        arrs, scal = f["arrs"], f["scalars"]
        names = []
        for a in arrs:
            names += [a, a + "_len"]
        names += [*scal, "out", "detail"]
        decl = []
        for a in arrs:
            decl.extend((
                f"      type(c_ptr), value :: {a}",
                f"      integer(c_size_t), value :: {a}_len",
            ))
        decl += [f"      real({kind}), value :: {a}" for a in scal]
        decl += ["      type(c_ptr), value :: out", "      type(c_ptr), value :: detail"]
        return "\n".join(
            [
                fill(f"    function {fname}(", names, f') bind(C, name="{cname}") result(r)'),
                f"      import :: {kind}, c_ptr, c_size_t, c_int32_t",
                *decl,
                "      integer(c_int32_t) :: r",
                f"    end function {fname}",
            ]
        )
    if f["shape"] in ("fit", "total"):
        arrs = ["airmass", "magnitude"] if f["shape"] == "fit" else ["magnitudes"]
        out = f"line_fit_{lane}" if f["shape"] == "fit" else None
        names = []
        for a in arrs:
            names += [a, a + "_len"]
        names += ["out", "detail"]
        decl = []
        for a in arrs:
            decl.extend((
                f"      type(c_ptr), value :: {a}",
                f"      integer(c_size_t), value :: {a}_len",
            ))
        decl.append("      type(c_ptr), value :: out")
        decl.append("      type(c_ptr), value :: detail")
        del out
        return "\n".join(
            [
                fill(f"    function {fname}(", names, f') bind(C, name="{cname}") result(r)'),
                "      import :: c_ptr, c_size_t, c_int32_t",
                *decl,
                "      integer(c_int32_t) :: r",
                f"    end function {fname}",
            ]
        )
    names = [*f["args"], "out", "detail"]
    decl = [decl_arg(f, a, "value") for a in f["args"]]
    decl += ["      type(c_ptr), value :: out", "      type(c_ptr), value :: detail"]
    return "\n".join(
        [
            fill(f"    function {fname}(", names, f') bind(C, name="{cname}") result(r)'),
            f"      import :: {kind}, c_ptr, c_int32_t",
            *decl,
            "      integer(c_int32_t) :: r",
            f"    end function {fname}",
        ]
    )


def wrapper(f: dict) -> str:
    """Return the Fortran wrapper subroutine of one C function."""
    n, kind, lane = f["base"], f["kind"], f["lane"]
    sub = f"{n}_{lane}"
    cfn = f"c_{n}_{lane}"
    if f["shape"] == "scalar":
        names = [*f["args"], "out", "status", "detail"]
        body = [fill(f"  subroutine {sub}(", names, ")")]
        body += [decl_arg(f, a, "intent(in)")[2:] for a in f["args"]]
        body += [
            f"    real({kind}), intent(out), target :: out",
            "    integer(c_int32_t), intent(out) :: status",
            "    type(astroobs_error_detail), intent(inout), optional, target :: detail",
            "    if (present(detail)) then",
            fill(f"      status = {cfn}(", [*f["args"], "c_loc(out)", "c_loc(detail)"], ")"),
            "    else",
            fill(f"      status = {cfn}(", [*f["args"], "c_loc(out)", "c_null_ptr"], ")"),
            "    end if",
        ]
    elif f["shape"] == "table":
        arrs, scal = f["arrs"], f["scalars"]
        names = [*arrs, *scal, "out", "status", "detail"]
        body = [fill(f"  subroutine {sub}(", names, ")")]
        body += [f"    real({kind}), intent(in), contiguous, target :: {a}(:)" for a in arrs]
        body += [f"    real({kind}), intent(in) :: {a}" for a in scal]
        body += [
            f"    real({kind}), intent(out), target :: out",
            "    integer(c_int32_t), intent(out) :: status",
            "    type(astroobs_error_detail), intent(inout), optional, target :: detail",
            f"    real({kind}), target :: empty(1)",
            "    type(c_ptr) :: p1, p2, pd",
            "    empty = 0",
            "    p1 = c_loc(empty)",
            "    p2 = c_loc(empty)",
            "    pd = c_null_ptr",
            f"    if (size({arrs[0]}) > 0) p1 = c_loc({arrs[0]})",
            f"    if (size({arrs[1]}) > 0) p2 = c_loc({arrs[1]})",
            "    if (present(detail)) pd = c_loc(detail)",
            fill(
                f"    status = {cfn}(",
                [
                    "p1", f"int(size({arrs[0]}), c_size_t)", "p2",
                    f"int(size({arrs[1]}), c_size_t)", *scal, "c_loc(out)", "pd",
                ],
                ")",
            ),
        ]
    elif f["shape"] == "fit":
        names = ["airmass", "magnitude", "slope", "intercept", "status", "detail"]
        body = [fill(f"  subroutine {sub}(", names, ")")]
        body += [
            f"    real({kind}), intent(in), contiguous, target :: airmass(:), magnitude(:)",
            f"    real({kind}), intent(out) :: slope, intercept",
            "    integer(c_int32_t), intent(out) :: status",
            "    type(astroobs_error_detail), intent(inout), optional, target :: detail",
            f"    type(line_fit_{lane}), target :: fit",
            f"    real({kind}), target :: empty(1)",
            "    type(c_ptr) :: pa, pm, pd",
            "    empty = 0",
            "    pa = c_loc(empty)",
            "    pm = c_loc(empty)",
            "    pd = c_null_ptr",
            "    if (size(airmass) > 0) pa = c_loc(airmass)",
            "    if (size(magnitude) > 0) pm = c_loc(magnitude)",
            "    if (present(detail)) pd = c_loc(detail)",
            "    fit%slope = 0",
            "    fit%intercept = 0",
            fill(
                f"    status = {cfn}(",
                [
                    "pa", "int(size(airmass), c_size_t)", "pm",
                    "int(size(magnitude), c_size_t)", "c_loc(fit)", "pd",
                ],
                ")",
            ),
            "    slope = fit%slope",
            "    intercept = fit%intercept",
        ]
    else:
        names = ["magnitudes", "out", "status", "detail"]
        body = [fill(f"  subroutine {sub}(", names, ")")]
        body += [
            f"    real({kind}), intent(in), contiguous, target :: magnitudes(:)",
            f"    real({kind}), intent(out), target :: out",
            "    integer(c_int32_t), intent(out) :: status",
            "    type(astroobs_error_detail), intent(inout), optional, target :: detail",
            f"    real({kind}), target :: empty(1)",
            "    type(c_ptr) :: pm, pd",
            "    empty = 0",
            "    pm = c_loc(empty)",
            "    pd = c_null_ptr",
            "    if (size(magnitudes) > 0) pm = c_loc(magnitudes)",
            "    if (present(detail)) pd = c_loc(detail)",
            fill(
                f"    status = {cfn}(",
                ["pm", "int(size(magnitudes), c_size_t)", "c_loc(out)", "pd"],
                ")",
            ),
        ]
    body.append(f"  end subroutine {sub}")
    return "\n".join(body)


TAIL = """\
  function astroobs_error_kind(code) result(kind)
    integer(c_int32_t), intent(in) :: code
    integer(c_int32_t) :: kind
    kind = c_error_kind(code)
  end function astroobs_error_kind

  function from_c_string(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    s = ""
    if (.not. c_associated(p)) return
    call c_f_pointer(p, chars, [4096])
    n = 0
    do while (n < 4096)
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    s = transfer(chars(1:n), repeat(' ', n))
  end function from_c_string

  function astroobs_error_kind_name(code) result(s)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: s
    s = from_c_string(c_error_kind_name(code))
  end function astroobs_error_kind_name

  function astroobs_version() result(s)
    character(len=:), allocatable :: s
    s = from_c_string(c_version())
  end function astroobs_version

  !> The name of the input that failed, from a detail record.
  function astroobs_detail_field(detail) result(s)
    type(astroobs_error_detail), intent(in) :: detail
    character(len=:), allocatable :: s
    integer :: n
    n = 0
    do while (n < 32)
      if (detail%field(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    s = transfer(detail%field(1:n), s)
  end function astroobs_detail_field

  !> The reason text of the core, from a detail record.
  function astroobs_detail_reason(detail) result(s)
    type(astroobs_error_detail), intent(in) :: detail
    character(len=:), allocatable :: s
    integer :: n
    n = 0
    do while (n < 128)
      if (detail%reason(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    s = transfer(detail%reason(1:n), s)
  end function astroobs_detail_reason

end module ricemath_astro_obs
"""


def module_text(funcs: list[dict]) -> str:
    """Return the text of the module."""
    settings = runpy.run_path(str(ROOT / "fortran/tools/settings_codegen.py"))["parts"]()
    head = HEAD.replace("  abstract interface", settings[0] + "\n  abstract interface")
    out = [head.rstrip("\n"), settings[1]]
    out += [c_interface(f) for f in funcs]
    mfuncs = parse_measured()
    out += [measured_c(f) for f in mfuncs]
    out.append("  end interface\n")
    mbases = {f["base"] for f in mfuncs}
    bases = []
    for f in funcs:
        if f["base"] not in bases:
            bases.append(f["base"])
    for f in funcs:
        out.append(f"  public :: {f['base']}_{f['lane']}")
    out.append("")
    for b in bases:
        out.extend((f"  public :: {b}", f"  interface {b}"))
        extra = f", {b}_measured" if b in mbases else ""
        has_f32 = any(f["base"] == b and f["lane"] == "f32" for f in funcs)
        lanes = [f"{b}_f64"] + ([f"{b}_f32"] if has_f32 else [])
        out.extend((f"    module procedure {', '.join(lanes)}{extra}", f"  end interface {b}"))
    out.extend((settings[2], "\ncontains\n", settings[3]))
    out += [wrapper(f) + "\n" for f in funcs]
    out += [measured_wrapper(f) + "\n" for f in mfuncs]
    out.extend((MEASURED_TAIL, TAIL))
    return "\n".join(out)


def _dispatch_case(b: str, funcs: list[dict], out: list[str]) -> None:
    """Append the select-case branch of the base name b."""
    f64 = next(f for f in funcs if f["base"] == b and f["lane"] == "f64")
    k = len(f64["args"])
    out.append(f'    case ("{b}")')
    if f64["shape"] == "scalar":
        out.append(f"      if (n /= {k}) return")
        a64 = [
            f"int(a({i + 1}), c_int32_t)" if n in f64["ints"] else f"a({i + 1})"
            for i, n in enumerate(f64["args"])
        ]
        a32 = [f"real(a({i + 1}), c_float)" for i in range(k)]
        if not any(g["base"] == b and g["lane"] == "f32" for g in funcs):
            a32 = None
        out.append("      if (lane == 64) then")
        args64 = [*a64, "r64", "status", "detail"]
        out.append(fill(f"        call {b}(", args64, ")", "          "))
        out.append("        res(1) = r64")
        out.append("      else")
        if a32 is None:
            out.append("        known = .false.")
        else:
            args32 = [*a32, "r32", "status", "detail"]
            out.extend((
                fill(f"        call {b}(", args32, ")", "          "),
                "        res(1) = real(r32, c_double)",
            ))
        out.append("      end if")
    elif f64["shape"] == "table":
        ns = len(f64["scalars"])
        out.append(f"      if (n < {ns + 2} .or. mod(n - {ns}, 2) /= 0) return")
        m = f"(n-{ns})/2"
        sc = [f"a(n-{ns - 1 - i})" if i < ns - 1 else "a(n)" for i in range(ns)]
        out.extend((
            "      if (lane == 64) then",
            fill(
                f"        call {b}(",
                [f"a(1:{m})", f"a({m}+1:n-{ns})", *sc, "r64", "status", "detail"],
                ")", "          "),
        ))
        out.extend(("        res(1) = r64", "      else"))
        out.append(fill(
            f"        call {b}(",
            [f"real(a(1:{m}), c_float)", f"real(a({m}+1:n-{ns}), c_float)",
             *[f"real({x}, c_float)" for x in sc], "r32", "status", "detail"],
            ")", "          "))
        out.extend(("        res(1) = real(r32, c_double)", "      end if"))
    elif f64["shape"] == "fit":
        out.append("      if (n < 2 .or. mod(n, 2) /= 0) return")
        out.append("      if (lane == 64) then")
        out.append(
            "        call langley_fit(a(1:n/2), a(n/2+1:n), res(1), res(2), status, detail)"
        )
        out.append("      else")
        out.append(
            "        call langley_fit(real(a(1:n/2), c_float), real(a(n/2+1:n), c_float), &"
        )
        out.append("          r32, s32, status, detail)")
        out.append("        res(1) = real(r32, c_double)")
        out.append("        res(2) = real(s32, c_double)")
        out.append("      end if")
    else:
        out.append("      if (n < 0) return")
        out.append("      if (lane == 64) then")
        out.append("        call magnitude_total(a(1:n), r64, status, detail)")
        out.append("        res(1) = r64")
        out.append("      else")
        out.append("        call magnitude_total(real(a(1:n), c_float), r32, status, detail)")
        out.append("        res(1) = real(r32, c_double)")
        out.append("      end if")


def dispatch_text(funcs: list[dict]) -> str:
    """Return the call table of the replay test."""
    out = [
        "! Generated by python3 -I fortran/tools/gen_fortran.py. Do not edit by hand.",
        "module replay_dispatch",
        "  use, intrinsic :: iso_c_binding",
        "  use ricemath_astro_obs",
        "  implicit none",
        "  private",
        "  public :: call_by_name",
        "contains",
        "  !> Call the function name with n arguments; lane is 32 or 64. Returns 1 or 2 results.",
        "  subroutine call_by_name(lane, name, n, a, res, status, detail, known)",
        "    integer, intent(in) :: lane, n",
        "    character(len=*), intent(in) :: name",
        "    real(c_double), intent(in) :: a(:)",
        "    real(c_double), intent(out) :: res(2)",
        "    integer(c_int32_t), intent(out) :: status",
        "    type(astroobs_error_detail), intent(inout) :: detail",
        "    logical, intent(out) :: known",
        "    real(c_float) :: r32, s32",
        "    real(c_double) :: r64",
        "    known = .true.",
        "    status = -1",
        "    res = 0",
        "    r32 = 0",
        "    s32 = 0",
        "    r64 = 0",
        "    select case (name)",
    ]
    bases = []
    for f in funcs:
        if f["base"] not in bases:
            bases.append(f["base"])
    for b in bases:
        _dispatch_case(b, funcs, out)
    out += [
        "    case default",
        "      known = .false.",
        "    end select",
        "  end subroutine call_by_name",
        "end module replay_dispatch",
        "",
    ]
    return "\n".join(out)


def measured_dispatch_text(mfuncs: list[dict]) -> str:
    """Return the call table of the measured conformance test."""
    out = [
        "! Generated by python3 -I fortran/tools/gen_fortran.py. Do not edit by hand.",
        "module uncertain_dispatch",
        "  use, intrinsic :: iso_c_binding",
        "  use ricemath_astro_obs",
        "  implicit none",
        "  private",
        "  public :: measured_by_name",
        "contains",
        "  !> Call the measured and the plain specific of one function by name.",
        "  subroutine measured_by_name(name, v, s, corr, mo, status, pv, pstatus, known)",
        "    character(len=*), intent(in) :: name",
        "    real(c_double), intent(in) :: v(:), s(:)",
        "    real(c_double), intent(in), allocatable :: corr(:,:)",
        "    type(astroobs_propagated), intent(inout) :: mo",
        "    integer(c_int32_t), intent(out) :: status, pstatus",
        "    real(c_double), intent(out) :: pv",
        "    logical, intent(out) :: known",
        "    known = .true.",
        "    select case (name)",
    ]
    for f in mfuncs:
        n = len(f["names"])
        m_args = ", ".join(f"astroobs_measured(v({i + 1}), s({i + 1}))" for i in range(n))
        p_args = ", ".join(f"v({i + 1})" for i in range(n))
        out.extend((
            f'    case ("{f["base"]}")',
            f"      call {f['base']}({m_args}, mo, status, corr=corr)",
            f"      call {f['base']}({p_args}, pv, pstatus)",
        ))
    out += [
        "    case default",
        "      known = .false.",
        "    end select",
        "  end subroutine measured_by_name",
        "end module uncertain_dispatch",
        "",
    ]
    return "\n".join(out)


def main() -> int:
    """Write the generated files, or check them."""
    funcs = parse()
    files = {
        ROOT / "fortran/src/ricemath_astro_obs.f90": module_text(funcs),
        ROOT / "fortran/test/replay_dispatch.f90": dispatch_text(funcs),
        ROOT / "fortran/test/uncertain_dispatch.f90": measured_dispatch_text(parse_measured()),
    }
    bad = 0
    for path, text in files.items():
        if "--check" in sys.argv:
            if not path.exists() or path.read_text() != text:
                print(f"gen_fortran: {path.relative_to(ROOT)} differs")
                bad = 1
        else:
            path.write_text(text)
    return bad


if __name__ == "__main__":
    sys.exit(main())
