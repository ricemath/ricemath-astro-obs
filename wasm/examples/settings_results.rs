//! Writes the answer of the Rust crate for each case of `tools/settings_cases/cases.tsv`.
//!
//! Usage: `settings_results <cases.tsv>`. One line for each case: `ok`, the count and the
//! fingerprint (hex) of the record after the case, or `err`, the kind name and line, start, end.
//! The first line is `default` and the fingerprint of the defaults. Go, Ada and Node tests read
//! this output; no expected value is typed in them.
use std::io::Write as _;

use ricemath_astro_obs::config::ConfigError;
use ricemath_astro_obs::fluxdensity;
use ricemath_astro_obs::settings::Settings;

/// Writes one line to stdout; a closed pipe ends the program quietly.
macro_rules! out {
    ($($a:tt)*) => {
        let _ = writeln!(std::io::stdout().lock(), $($a)*);
    };
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some(o) => out.push(o),
            None => {}
        }
    }
    out
}

fn show(r: Result<usize, ConfigError>, s: &Settings) -> String {
    match r {
        Ok(n) => format!("ok\t{n}\t{:016x}", s.fingerprint()),
        Err(e) => format!("err\t{:?}\t{}\t{}\t{}", e.kind, e.line, e.start, e.end),
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_default();
    if path == "--dump-sets" {
        // The written text of each named set: tools/settings_cases/gen_ada_data.py makes the Ada tables from it.
        for (key, name) in [
            ("dust_curve", "ccm89"),
            ("dust_curve", "ccm89_odonnell94"),
            ("dust_curve", "calzetti00"),
            ("dust_curve", "smc_bar_g03"),
            ("air_index", "ciddor1996"),
            ("air_index", "peck_reeder1972"),
            ("air_index", "edlen1953"),
            ("air_index", "iugg1999"),
        ] {
            let mut s = Settings::DEFAULT;
            let _ = s.set_named(key, name);
            out!("## {name}\n{}", s.yaml());
        }
        return;
    }
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    out!("default\t{:016x}", Settings::DEFAULT.fingerprint());
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let (mode, rest) = line.split_once('\t').unwrap_or((line, ""));
        let mut s = Settings::DEFAULT;
        let r = match mode {
            "yaml" => s.apply_yaml(&unescape(rest)),
            "env" => s.apply_env_text(&unescape(rest)),
            "set" => {
                let (k, v) = rest.split_once('\t').unwrap_or((rest, "0"));
                s.set(k, v.parse().unwrap_or(f64::NAN)).map(|()| 1)
            }
            _ => {
                let (k, v) = rest.split_once('\t').unwrap_or((rest, ""));
                s.set_named(k, v).map(|()| 1)
            }
        };
        out!("{}", show(r, &s));
    }
    // One function: the plain call, the default record and a changed AB zero point (argument 2).
    let mut changed = Settings::DEFAULT;
    let _ = changed.set("ab_zero_point", 48.5);
    let bits = |r: Result<f64, ricemath_astro_obs::Error>| r.map_or(0, f64::to_bits);
    out!("plain\t{:016x}", bits(fluxdensity::ab_magnitude(2.0)));
    out!(
        "with_default\t{:016x}",
        bits(fluxdensity::ab_magnitude_with(&Settings::DEFAULT, 2.0))
    );
    out!(
        "with_changed\t{:016x}",
        bits(fluxdensity::ab_magnitude_with(&changed, 2.0))
    );
}
