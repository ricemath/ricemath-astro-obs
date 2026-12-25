//! Native results of the module calls on every fixture row, for the replay under Node.
//!
//! Each row of the fixture files (f64 and f32) goes through [`call`] with the number of its
//! function. A row without an error must give `Ok`; a row with an error must give the error of
//! its column; a `BadCall` is a failure (stderr, exit 1). Stdout has one `R` line per row, with
//! tab-separated fields: `R`, type, function number, case (`<file>:<row>`), the arguments and
//! the results as comma-separated 16 hex digits of `to_bits` (`-` for no result), status and
//! the detail field (`-` for none). The last line is `END <count>`.
use std::io::{self, BufWriter, Write as _};
use std::process::ExitCode;

use ricemath_astro_obs_wasm::{FUNCTION_NAMES, Fault, Lane, SPECTRAL_NAMES, call};

/// The fixture files: name, text and whether the rows are f32.
const FILES: [(&str, &str, bool); 16] = [
    ("ozone", include_str!("../../tests/data/ozone.tsv"), false),
    (
        "ozone_f32",
        include_str!("../../tests/data/ozone_f32.tsv"),
        true,
    ),
    (
        "values",
        include_str!("../../tests/fixtures/values.tsv"),
        false,
    ),
    (
        "values_f32",
        include_str!("../../tests/fixtures/values_f32.tsv"),
        true,
    ),
    (
        "seeing",
        include_str!("../../tests/fixtures/seeing.tsv"),
        false,
    ),
    (
        "seeing_f32",
        include_str!("../../tests/fixtures/seeing_f32.tsv"),
        true,
    ),
    ("ccdeq", include_str!("../../tests/data/ccdeq.tsv"), false),
    (
        "ccdeq_f32",
        include_str!("../../tests/data/ccdeq_f32.tsv"),
        true,
    ),
    (
        "horizonrate",
        include_str!("../../tests/data/horizonrate.tsv"),
        false,
    ),
    (
        "horizonrate_f32",
        include_str!("../../tests/data/horizonrate_f32.tsv"),
        true,
    ),
    ("magsum", include_str!("../../tests/data/magsum.tsv"), false),
    (
        "magsum_f32",
        include_str!("../../tests/data/magsum_f32.tsv"),
        true,
    ),
    (
        "shellrefraction",
        include_str!("../../tests/data/shellrefraction.tsv"),
        false,
    ),
    (
        "shellrefraction_f32",
        include_str!("../../tests/data/shellrefraction_f32.tsv"),
        true,
    ),
    (
        "wavelaw",
        include_str!("../../tests/data/wavelaw.tsv"),
        false,
    ),
    (
        "wavelaw_f32",
        include_str!("../../tests/data/wavelaw_f32.tsv"),
        true,
    ),
];

/// What one call gave: the status, the detail field and the result values.
struct Outcome {
    status: i32,
    field: String,
    values: Vec<f64>,
    bad_call: Option<&'static str>,
}

fn run<T: Lane>(number: u32, args: &[f64]) -> Outcome {
    let mut values = Vec::new();
    match call::<T>(number, args, &mut values) {
        Ok(()) => Outcome {
            status: 0,
            field: String::new(),
            values,
            bad_call: None,
        },
        Err(Fault::BadCall(why)) => Outcome {
            status: 100,
            field: String::new(),
            values: Vec::new(),
            bad_call: Some(why),
        },
        Err(Fault::Core(fault)) => {
            let detail = fault.detail();
            let bytes: Vec<u8> = detail
                .field
                .iter()
                .map(|c| u8::from_ne_bytes(c.to_ne_bytes()))
                .take_while(|b| *b != 0)
                .collect();
            Outcome {
                status: detail.code,
                field: String::from_utf8_lossy(&bytes).into_owned(),
                values: Vec::new(),
                bad_call: None,
            }
        }
    }
}

fn hex(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".to_string();
    }
    let parts: Vec<String> = values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect();
    parts.join(",")
}

/// Whether the outcome is the one that the column `error` of the row asks for.
fn matches_error(error: &str, o: &Outcome) -> bool {
    if error == "-" {
        return o.status == 0;
    }
    match error.strip_prefix("InvalidInput:") {
        Some(name) => o.status & 0xff == 1 && o.field == name,
        None => o.status == 2,
    }
}

fn column(columns: &[&str], name: &str) -> Result<usize, String> {
    columns
        .iter()
        .position(|c| *c == name)
        .ok_or_else(|| format!("no column {name}"))
}

/// Packs scalar inputs and the two ozone table slices into the module protocol.
fn arguments(name: &str, cells: &[&str]) -> Result<Vec<f64>, String> {
    let table = matches!(
        name,
        "ozone_cross_section_interpolated" | "ozone_optical_depth_from_table"
    );
    let mut args = Vec::new();
    let mut lengths = Vec::new();
    for (i, text) in cells.iter().enumerate() {
        if *text == "-" {
            continue;
        }
        let values = text
            .split(',')
            .map(|v| v.parse::<f64>().map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        if table && i < 2 {
            lengths.push(f64::from(
                u32::try_from(values.len()).map_err(|e| e.to_string())?,
            ));
        }
        args.extend(values);
    }
    lengths.extend(args);
    Ok(lengths)
}

/// Writes the `R` lines of one file; returns the number of rows.
fn replay(
    (file, text, f32_rows): (&str, &str, bool),
    out: &mut impl io::Write,
    failures: &mut Vec<String>,
) -> Result<usize, String> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let head: Vec<&str> = lines.next().ok_or("no column line")?.split('\t').collect();
    let function = column(&head, "function")?;
    let error = column(&head, "error")?;
    let arg_cols = ["a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8"]
        .iter()
        .filter_map(|c| column(&head, c).ok())
        .collect::<Vec<usize>>();
    let mut rows = 0;
    for (n, line) in lines.enumerate() {
        let f: Vec<&str> = line.split('\t').collect();
        let case = format!("{file}:{}", n + 1);
        let cell = |i: usize| {
            f.get(i)
                .copied()
                .ok_or_else(|| format!("{case}: short row"))
        };
        let name = cell(function)?;
        let number = FUNCTION_NAMES
            .iter()
            .chain(SPECTRAL_NAMES.iter())
            .position(|c| c.to_str() == Ok(name))
            .and_then(|p| u32::try_from(p).ok())
            .ok_or_else(|| format!("{case}: unknown function {name}"))?;
        let cells = arg_cols
            .iter()
            .map(|i| cell(*i))
            .collect::<Result<Vec<_>, _>>()?;
        let mut args = arguments(name, &cells)?;
        if name == "langley_fit" {
            let half = u32::try_from(args.len() / 2).map_err(|e| e.to_string())?;
            args.insert(0, f64::from(half));
        }
        let o = if f32_rows {
            run::<f32>(number, &args)
        } else {
            run::<f64>(number, &args)
        };
        let want = cell(error)?;
        if let Some(why) = o.bad_call {
            failures.push(format!("{case}: {name}: BadCall: {why}"));
        } else if !matches_error(want, &o) {
            failures.push(format!(
                "{case}: {name}: want {want}, got status {}",
                o.status
            ));
        }
        let detail = if o.field.is_empty() { "-" } else { &o.field };
        let kind = if f32_rows { "f32" } else { "f64" };
        writeln!(
            out,
            "R\t{kind}\t{number}\t{case}\t{}\t{}\t{}\t{detail}",
            hex(&args),
            hex(&o.values),
            o.status
        )
        .map_err(|e| e.to_string())?;
        rows += 1;
    }
    Ok(rows)
}

/// The reference table of the six interpolative air mass formulas (name, zenith degrees, value).
const AIRMASS_TABLE: &str = include_str!("../../tests/data/airmass_formulas.tsv");

/// Writes the `R` lines of the air mass formula table: each row in both float types, then one
/// invalid input (not a number) per function in both types.
fn replay_airmass(out: &mut impl io::Write, failures: &mut Vec<String>) -> Result<usize, String> {
    let mut rows = 0;
    let mut write = |name: &str, case: String, zenith: f64, valid: bool| -> Result<(), String> {
        let number = FUNCTION_NAMES
            .iter()
            .position(|c| c.to_str() == Ok(name))
            .and_then(|p| u32::try_from(p).ok())
            .ok_or_else(|| format!("{case}: unknown function {name}"))?;
        for kind in ["f64", "f32"] {
            let o = if kind == "f32" {
                run::<f32>(number, &[zenith])
            } else {
                run::<f64>(number, &[zenith])
            };
            if let Some(why) = o.bad_call {
                failures.push(format!("{case}: {name}: BadCall: {why}"));
            } else if valid != (o.status == 0) {
                failures.push(format!("{case}: {name}: status {}", o.status));
            }
            let detail = if o.field.is_empty() { "-" } else { &o.field };
            writeln!(
                out,
                "R\t{kind}\t{number}\t{case}\t{}\t{}\t{}\t{detail}",
                hex(&[zenith]),
                hex(&o.values),
                o.status
            )
            .map_err(|e| e.to_string())?;
            rows += 1;
        }
        Ok(())
    };
    let mut seen = Vec::new();
    for (n, line) in AIRMASS_TABLE
        .lines()
        .filter(|l| !l.starts_with('#'))
        .enumerate()
    {
        let mut cells = line.split('\t');
        let name = cells.next().ok_or("airmass: short row")?;
        let degrees: f64 = cells
            .next()
            .ok_or("airmass: short row")?
            .parse()
            .map_err(|e| format!("airmass:{}: {e}", n + 1))?;
        write(
            name,
            format!("airmass:{}", n + 1),
            degrees.to_radians(),
            true,
        )?;
        if !seen.contains(&name) {
            seen.push(name);
        }
    }
    for name in seen {
        write(name, format!("airmass:invalid:{name}"), f64::NAN, false)?;
    }
    Ok(rows)
}

fn main() -> ExitCode {
    let mut out = BufWriter::new(io::stdout().lock());
    let mut failures = Vec::new();
    let mut total = 0;
    // Existing consumers retain their result stream until their ozone binding is added.
    let ozone = std::env::args().any(|a| a == "--ozone");
    for file in FILES {
        if file.0.starts_with("ozone") && !ozone {
            continue;
        }
        match replay(file, &mut out, &mut failures) {
            Ok(rows) => total += rows,
            Err(e) => failures.push(format!("{}: {e}", file.0)),
        }
    }
    if ozone {
        match replay_airmass(&mut out, &mut failures) {
            Ok(rows) => total += rows,
            Err(e) => failures.push(format!("airmass: {e}")),
        }
    }
    if failures.is_empty()
        && writeln!(out, "END {total}")
            .and_then(|()| out.flush())
            .is_ok()
    {
        return ExitCode::SUCCESS;
    }
    let mut err = io::stderr().lock();
    for f in failures.iter().take(20) {
        let _ = writeln!(err, "{f}");
    }
    let _ = writeln!(err, "fixture_results: {} failures", failures.len());
    ExitCode::FAILURE
}
