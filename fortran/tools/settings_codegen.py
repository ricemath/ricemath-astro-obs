"""Generate the settings portion of the Fortran module from the C declarations."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def wrapped(head: str, args: list[str], tail: str) -> str:
    """Wrap a Fortran argument list within the free form line limit."""
    if not args:
        return head + tail
    lines = []
    line = head
    for i, arg in enumerate(args):
        part = arg + (", " if i + 1 < len(args) else tail)
        if len(line + part) > 96:
            lines.append(line.rstrip() + " &")
            line = "      "
        line += part
    return "\n".join([*lines, line])


def declarations() -> list[tuple[str, str, list[tuple[str, str]]]]:
    """Read the settings C signatures, preserving their argument order."""
    text = (ROOT / "capi/include/ricemath_astroobs_settings.h").read_text()
    return [
        (
            ret,
            name,
            [
                (p.strip()[: m.start()].strip(), m.group())
                for p in args.split(",")
                if (m := re.search(r"\w+$", p.strip()))
            ]
            if args != "void"
            else [],
        )
        for ret, name, args in re.findall(
            r"(size_t|int32_t) rm_astroobs_(\w+)\(([^)]*)\);", text
        )
    ]


TYPES = """
  public :: astroobs_settings, astroobs_key_info
  type :: astroobs_settings
    private
    integer(c_int8_t), allocatable :: bytes(:)
    integer :: offset = 1
  end type astroobs_settings
  type, bind(C) :: astroobs_key_info
    integer(c_int32_t) :: kind
    real(c_double) :: default_value, min, max
    character(c_char) :: key(32), default_name(32), unit(128), citation(128), locator(128), text(128)
  end type astroobs_key_info
"""

HELPERS = """
  function settings_pointer(settings) result(p)
    type(astroobs_settings), intent(in), target :: settings
    type(c_ptr) :: p
    p = c_null_ptr
    if (allocated(settings%bytes)) p = c_loc(settings%bytes(settings%offset))
  end function settings_pointer

  function optional_detail(detail) result(p)
    type(astroobs_error_detail), optional, intent(inout), target :: detail
    type(c_ptr) :: p
    p = c_null_ptr
    if (present(detail)) p = c_loc(detail)
  end function optional_detail
"""


def parts() -> tuple[str, str, str, str]:
    """Return types, C interfaces, public interfaces, and wrapper bodies."""
    cdecl, public, bodies = [], [], [HELPERS]
    funcs = declarations()
    for ret, name, params in funcs:
        cargs, decl, args, wd, call, before, after = [], [], [], [], [], [], []
        result_kind = "c_size_t" if ret == "size_t" else "c_int32_t"
        for typ, arg in params:
            cargs.append(arg)
            if "*" in typ:
                decl.append(f"      type(c_ptr), value :: {arg}")
            else:
                kind = {"double": "c_double", "size_t": "c_size_t"}[typ]
                decl.append(
                    f"      {'real' if typ == 'double' else 'integer'}({kind}), value :: {arg}"
                )
            if arg == "detail":
                call.append("optional_detail(detail)")
                continue
            if arg == "settings":
                args.append(arg)
                wd.append(
                    "    type(astroobs_settings), intent(inout), target :: settings"
                )
                call.append("settings_pointer(settings)")
            elif typ == "const char *":
                args.append(arg)
                wd.append(f"    character(len=*), intent(in) :: {arg}")
                wd.append(f"    character(c_char), target :: c_{arg}(len({arg}) + 1)")
                before += [
                    f"    do i = 1, len({arg})",
                    f"      c_{arg}(i) = {arg}(i:i)",
                    "    end do",
                    f"    c_{arg}(len({arg}) + 1) = c_null_char",
                ]
                call.append(f"c_loc(c_{arg})")
            elif arg == "capacity":
                call.append("int(size(c_buffer), c_size_t)")
            elif arg == "buffer":
                args.append(arg)
                wd += [
                    "    character(len=*), intent(inout) :: buffer",
                    "    character(c_char), target :: c_buffer(len(buffer) + 1)",
                ]
                call.append("c_loc(c_buffer)")
                after += [
                    "    if (status == astroobs_ok) then",
                    "      buffer = ' '",
                    "      do i = 1, min(len(buffer), int(out_len))",
                    "        buffer(i:i) = c_buffer(i)",
                    "      end do",
                    "    end if",
                ]
            elif "*" in typ:
                args.append(arg)
                ftyp = {
                    "double *": "real(c_double)",
                    "uint64_t *": "integer(c_int64_t)",
                    "int32_t *": "integer(c_int32_t)",
                    "size_t *": "integer(c_size_t)",
                    "rm_astroobs_key_info *": "type(astroobs_key_info)",
                }[typ]
                wd.append(f"    {ftyp}, intent(inout), target :: {arg}")
                call.append(f"c_loc({arg})")
            else:
                args.append(arg)
                ftyp = "real(c_double)" if typ == "double" else "integer(c_size_t)"
                wd.append(f"    {ftyp}, intent(in) :: {arg}")
                call.append(arg)
        cdecl += [
            wrapped(
                f"    function c_{name}(",
                cargs,
                f') bind(C, name="rm_astroobs_{name}") result(r)',
            ),
            "      import :: c_ptr, c_double, c_size_t, c_int32_t",
            *decl,
            f"      integer({result_kind}) :: r",
            f"    end function c_{name}",
        ]
        public.append(f"  public :: {name}")
        specific = name
        if name.endswith("_with"):
            specific = name + "_f64"
            public += [
                f"  public :: {specific}",
                f"  interface {name}",
                f"    module procedure {specific}",
                f"  end interface {name}",
            ]
        if ret == "size_t":
            bodies += [
                f"  function {name}() result(r)",
                "    integer(c_size_t) :: r",
                f"    r = c_{name}()",
                f"  end function {name}",
            ]
            continue
        if name == "settings_default":
            wd += ["    integer(c_intptr_t) :: address, alignment"]
            before = [
                "    if (allocated(settings%bytes)) deallocate(settings%bytes)",
                "    allocate(settings%bytes(settings_size() + settings_align() - 1))",
                "    address = transfer(c_loc(settings%bytes(1)), address)",
                "    alignment = int(settings_align(), c_intptr_t)",
                "    settings%offset = 1 + int(modulo(-address, alignment))",
                *before,
            ]
        if any(typ == "const char *" or arg == "buffer" for typ, arg in params):
            wd.append("    integer :: i")
        bodies += [
            wrapped(f"  subroutine {specific}(", [*args, "status", "detail"], ")"),
            *wd,
            "    integer(c_int32_t), intent(out) :: status",
            "    type(astroobs_error_detail), optional, intent(inout), target :: detail",
            *before,
            wrapped(f"    status = c_{name}(", call, ")"),
            *after,
            f"  end subroutine {specific}",
        ]
    # The measured specifics use the propagate ABI, as do all existing measured generics.
    utext = (ROOT / "capi/include/ricemath_astro_obs_uncertain.h").read_text()
    for base, prefix in re.findall(
        r"int32_t rm_astroobs_(\w+_with)_propagate\(const uint8_t \*settings, (.*?)const double \*value,",
        utext,
    ):
        extra = [x for x in re.findall(r"double (\w+),", prefix)]
        cargs = [
            "settings",
            *extra,
            "value",
            "std_dev",
            "corr",
            "out_value",
            "out_std_dev",
            "out_note",
            "out_grad",
            "detail",
        ]
        cdecl += [
            wrapped(
                f"    function c_{base}_propagate(",
                cargs,
                f') bind(C, name="rm_astroobs_{base}_propagate") result(r)',
            ),
            "      import :: c_ptr, c_double, c_int32_t",
        ]
        cdecl += [
            f"      real(c_double), value :: {x}"
            if x in extra
            else f"      type(c_ptr), value :: {x}"
            for x in cargs
        ]
        cdecl += [
            "      integer(c_int32_t) :: r",
            f"    end function c_{base}_propagate",
        ]
        for alias in [base, base + "_u", base + "_propagate"]:
            public += [f"  public :: {alias}"] if alias != base else []
            public += [f"  interface {alias}"]
            public += [
                f"    module procedure {base}_measured",
                f"  end interface {alias}",
            ]
        measured_input = "colour_excess" if extra else "nebular_colour_excess"
        names = ["settings", *extra, measured_input, "out", "status", "detail", "corr"]
        bodies += [
            wrapped(f"  subroutine {base}_measured(", names, ")"),
            "    type(astroobs_settings), intent(inout), target :: settings",
            *[f"    real(c_double), intent(in) :: {x}" for x in extra],
            f"    type(astroobs_measured), intent(in) :: {measured_input}",
            "    type(astroobs_propagated), intent(inout) :: out",
            "    integer(c_int32_t), intent(out) :: status",
            "    type(astroobs_error_detail), optional, intent(inout), target :: detail",
            "    real(c_double), optional, intent(in), target :: corr(:,:)",
            "    real(c_double), target :: v, s, ov, os, grad(1)",
            "    integer(c_int32_t), target :: note",
            "    type(c_ptr) :: pc",
            "    pc = c_null_ptr",
            "    if (present(corr)) then",
            "      if (size(corr, 1) /= 1 .or. size(corr, 2) /= 1) then",
            "        status = astroobs_invalid_input",
            "        return",
            "      end if",
            "      pc = c_loc(corr)",
            "    end if",
            f"    v = {measured_input}%value",
            f"    s = {measured_input}%std_dev",
            wrapped(
                f"    status = c_{base}_propagate(",
                [
                    "settings_pointer(settings)",
                    *extra,
                    "c_loc(v)",
                    "c_loc(s)",
                    "pc",
                    "c_loc(ov)",
                    "c_loc(os)",
                    "c_loc(note)",
                    "c_loc(grad)",
                    "optional_detail(detail)",
                ],
                ")",
            ),
            "    if (status /= astroobs_ok) return",
            "    out = astroobs_propagated()",
            "    out%value = ov",
            "    out%std_dev = os",
            "    out%note = note",
            "    out%n = 1",
            "    out%gradient(1) = grad(1)",
            "    if (note /= astroobs_note_none) then",
            "      out%input = '"
            + ("colour_excess" if extra else "nebular_colour_excess")
            + "'",
            "    end if",
            f"  end subroutine {base}_measured",
        ]
    return TYPES, "\n".join(cdecl), "\n".join(public), "\n".join(bodies)
