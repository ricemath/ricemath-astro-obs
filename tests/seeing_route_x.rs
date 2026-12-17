//! Route X for the seeing functions: each generated fixture row of `dawes_limit`,
//! `seeing_fwhm_fried` and `seeing_fwhm_power` (tests/fixtures/seeing.tsv, column `x`, written by
//! `tools/oracle/gen_fixtures.py` from numpy float64 forms) is compared with the crate result.

use ricemath_astro_obs::{dawes_limit, seeing_fwhm_fried, seeing_fwhm_power};
use std::fs;

const FNS: [&str; 3] = ["dawes_limit", "seeing_fwhm_fried", "seeing_fwhm_power"];

fn parse(field: &str) -> f64 {
    field.parse::<f64>().expect("fixture argument is a float")
}

#[test]
fn seeing_functions_agree_with_route_x_fixture_rows() {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/seeing.tsv"
    ))
    .expect("values.tsv is readable");
    let mut checked = [0usize; 3];
    for line in text.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let Some(idx) = FNS.iter().position(|n| *n == f[0]) else {
            continue;
        };
        // columns: function, variant, a1..a8 (cols 2..9), error (10), o (11), scale (12), k (13), x (14)
        let (error, x) = (f[10], f[14]);
        if error != "-" || x == "-" {
            continue;
        }
        let want = parse(x);
        let got = match idx {
            0 => dawes_limit(parse(f[2])).expect("valid aperture"),
            1 => seeing_fwhm_fried(parse(f[2]), parse(f[3])).expect("valid inputs"),
            _ => seeing_fwhm_power(parse(f[2]), parse(f[3]), parse(f[4])).expect("valid inputs"),
        };
        let tol = 1e-12 * want.abs().max(1.0);
        assert!(
            (got - want).abs() <= tol,
            "{} row {:?}: got {got}, route X {want}",
            f[0],
            f
        );
        checked[idx] += 1;
    }
    for (name, n) in FNS.iter().zip(checked) {
        assert!(n > 0, "no route X rows for {name}");
    }
}
