"""Write the `_u` forms that no person wrote, and their test.

Usage: python3 -I tools/gen_uncertain_rest.py [--check]
Writes src/generated/uncertain_rest.rs and tests/uncertain_rest.rs from the list
tools/uncertain_rest.tsv, one line for each function: function, inputs, standard deviations.
 - function: MODULE::NAME, the public function; its signature is read from src/MODULE.rs
 - inputs: one value for each argument, with `;` between them; an argument that is not a
   real number is Rust text (`{crate}` is the crate name)
 - standard deviations: one for each argument; `-` for an argument that has none
Lines `#set NAME VALUE`: crate (name in `use`), use (paths that the wrappers need, with
spaces), error (path of the error type).
This library has `f64` forms (`NAME_u`) and separate `f32` forms, so a generic plain function is
called with `f64` here.
"""

import pathlib
import re
import subprocess
import shutil
import sys
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parent.parent
RUSTFMT = shutil.which("rustfmt") or "rustfmt"
HEAD = "// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.\n"


def grouped(number: str) -> str:
    """Put `_` between groups of three digits, as clippy wants it."""
    return re.sub(r"^(-?)(\d{5,})(?=\.|$)", lambda m: m[1] + f"{int(m[2]):_}", number)


def signature(module: str, name: str) -> dict[str, Any]:
    """Read the arguments and the result of a public function."""
    path = ROOT / "src" / (module.replace("::", "/") + ".rs")
    m = re.search(
        r"\npub fn "
        + name
        + r"\s*(<[^>(]*>)?\s*\(([^)]*)\)\s*(?:->\s*([^{]+?))?\s*(?:where[^{]*)?\{",
        path.read_text(),
    )
    if not m:
        msg = f"{module}::{name}: signature not found in {path}"
        raise SystemExit(msg)
    params = [tuple(p.strip().split(":", 1)) for p in m[2].split(",") if p.strip()]
    result = re.sub(r"\s+", " ", m[3])
    inner = re.fullmatch(r"Result<\s*(.+?),\s*[\w:]+\s*>", result)
    value = inner[1] if inner else result
    count = re.fullmatch(r"\[(T|f64); (\d+)\]", value)
    if value not in ("T", "f64") and not count:
        msg = (
            f"{module}::{name}: result {value} is not a real number or an array of them"
        )
        raise SystemExit(msg)
    generic = "T" in (m[1] or "")
    return {
        "module": module,
        "name": name,
        "params": [
            (
                a.strip(),
                b.strip().replace("T", "f64")
                if generic and b.strip() == "T"
                else b.strip(),
            )
            for a, b in params
        ],
        "fallible": bool(inner),
        "count": int(count[2]) if count else 0,
        "generic": generic,
    }


def wrapper(
    s: dict[str, Any], conf: dict[str, str], values: list[str], sds: list[str]
) -> str:
    """Give the Rust text of one form."""
    real = [p for p, t in s["params"] if t == "f64"]
    path = f"crate::{s['module']}::{s['name']}"
    args = ", ".join(
        f"{p}: Measured<f64>" if p in real else f"{p}: {ty}" for p, ty in s["params"]
    )
    plain = ", ".join(f"{p}.value()" if p in real else p for p, _ in s["params"])
    inner = ", ".join(f"*{p}" if p in real else p for p, _ in s["params"])
    call64 = f"{path}{'::<f64>' if s['generic'] else ''}({inner})"
    body64 = f"{call64}.ok()" if s["fallible"] else f"Some({call64})"
    if not s["count"]:
        body64 += ".map(|r| [r])"
    names = ", ".join(f'"{p}"' for p in real)
    out_type = f"[Uncertain<f64>; {s['count']}]" if s["count"] else "Uncertain<f64>"
    call = f"{path}{'::<f64>' if s['generic'] else ''}({plain})" + (
        "?" if s["fallible"] else ""
    )
    if s["count"]:
        end = (
            f"    let mut out = [Uncertain {{ value: 0.0, std_dev: 0.0, warning }}; "
            f"{s['count']}];\n"
            "    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {\n"
            "        o.value = v;\n        o.std_dev = d;\n    }\n    Ok(out)\n"
        )
    else:
        end = (
            "    let [d] = spread;\n"
            "    Ok(Uncertain { value: plain_result, std_dev: d, warning })\n"
        )
    example = ", ".join(
        f"m({v}, {d})" if d != "-" else v for v, d in zip(values, sds, strict=False)
    )
    first = "r[0]" if s["count"] else "r"
    return f"""
/// [`{s["name"]}`]({path}) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on
/// the two sides.
///
/// # Usage
/// ```
/// use {conf["crate"]}::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = {conf["crate"]}::uncertain_rest::{s["name"]}_u({example}).unwrap();
/// assert!({first}.std_dev >= 0.0);
/// ```
pub fn {s["name"]}_u({args}) -> Result<{out_type}, UncertainError> {{
    let plain_result = {call};
    let (spread, warning) = std_devs(
        |[{", ".join(real)}]: &[f64; {len(real)}]| {body64},
        &[{names}],
        &[{", ".join(p + ".value()" for p in real)}],
        &[{", ".join(p + ".std_dev()" for p in real)}],
    )?;
{end}}}
"""


TEST_RUSTFMT = shutil.which("rustfmt") or "rustfmt"
HEAD = """//! Monte Carlo test with a fixed seed for each generated form.
use CRATE::uncertain::Measured;

struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}

/// Compares each standard deviation with the spread of 4000 samples; 5 % is more than four
/// times the error of the sample.
fn check<const N: usize, const M: usize>(
    name: &str,
    x: [f64; N],
    u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M],
    got: [(f64, f64); M],
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) {
            *a += s * random.normal();
        }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j];
            sum[j] += d;
            square[j] += d * d;
        }
    }
    for j in 0..M {
        let spread = libm::sqrt((square[j] - sum[j] * sum[j] / n) / (n - 1.0));
        assert_eq!(got[j].0.to_bits(), centre[j].to_bits(), "{name}: value {j}");
        assert!(
            (got[j].1 - spread).abs() <= 0.05 * spread + 1e-300,
            "{name}: result {j}: {} and {spread}",
            got[j].1
        );
    }
}

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}
"""


def test(
    s: dict[str, Any], conf: dict[str, str], values: list[str], sds: list[str]
) -> str:
    """Give the Rust text of one test."""
    real = [i for i, (_, t) in enumerate(s["params"]) if t == "f64"]
    crate = conf["crate"]
    names = {i: f"a{i}" for i in real}
    plain = ", ".join(
        f"*{names[i]}" if i in names else values[i] for i in range(len(values))
    )
    call = f"{crate}::{s['module']}::{s['name']}({plain})" + (
        ".unwrap()" if s["fallible"] else ""
    )
    form = (
        f"{crate}::uncertain_rest::{s['name']}_u("
        + ", ".join(
            f"m({v}, {d})" if d != "-" else v for v, d in zip(values, sds, strict=False)
        )
        + ").unwrap()"
    )
    got = "r.map(|r| (r.value, r.std_dev))" if s["count"] else "[(r.value, r.std_dev)]"
    args = ", ".join(names[i] for i in real)
    body = call if s["count"] else "[" + call + "]"
    xs = ", ".join(values[i] for i in real)
    us = ", ".join("0.0" if sds[i] == "-" else sds[i] for i in real)
    return f"""
#[test]
fn {s["name"]}_u_agrees_with_monte_carlo() {{
    let r = {form};
    let f = |[{args}]: &[f64; {len(real)}]| {body};
    check("{s["name"]}", [{xs}], [{us}], f, {got});
}}
"""


def main() -> int:
    """Write or check the two files."""
    conf, src, tests = {"error": "crate::uncertain::UncertainError"}, [], []
    for line in (ROOT / "tools/uncertain_rest.tsv").read_text().splitlines():
        if line.startswith("#set "):
            _, key, value = line.split(None, 2)
            conf[key] = value
        elif line.strip() and not line.startswith("#"):
            name, values, sds = line.replace("{crate}", conf["crate"]).split("\t")
            values, sds = (
                [grouped(p.strip()) for p in part.split(";")] for part in (values, sds)
            )
            s = signature(*name.rsplit("::", 1))
            if not len(values) == len(sds) == len(s["params"]):
                msg = (
                    f"{name}: {len(s['params'])} arguments, {len(values)} values, "
                    f"{len(sds)} standard deviations"
                )
                raise SystemExit(msg)
            src.append(wrapper(s, conf, values, sds))
            tests.append(test(s, conf, values, sds))
    uses = "".join(f"use {p};\n" for p in conf.get("use", "").split())
    text = {
        ROOT / "src/generated/uncertain_rest.rs": HEAD
        + "//! Forms with uncertainty that are written from the plain functions by a tool.\n"
        f"use crate::numeric_slope::std_devs;\nuse {conf['error']};\n{uses}"
        "use crate::uncertain::{Measured, Uncertain};\n"
        + "".join(src),
        ROOT / "tests/uncertain_rest.rs": HEAD
        + TEST_HEAD.replace("CRATE", conf["crate"])
        + "".join(tests),
    }
    # rustfmt gives the final form, so that `cargo fmt --check` and `--check` agree.
    stale = []
    for path, body in text.items():
        final = subprocess.run(
            [RUSTFMT, "--edition", "2024", "--emit", "stdout"],
            input=body,
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        if path.exists() and path.read_text() == final:
            continue
        stale.append(path)
        if "--check" not in sys.argv:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(final)
    print(
        f"{len(src)} forms; "
        + (", ".join(str(p.relative_to(ROOT)) for p in stale) or "no file")
        + (" stale" if "--check" in sys.argv else " written")
    )
    return 1 if stale and "--check" in sys.argv else 0


if __name__ == "__main__":
    raise SystemExit(main())
