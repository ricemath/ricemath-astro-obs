//! Gate check: each public Rust function `<name>_u` whose plain function is in the C header has its
//! `_u` or `_propagate` call in the uncertainty C header. Remove a call and this test fails.
use std::fs;

/// Functions that are left out on purpose: `(plain name, technical reason)`.
const EXCEPTIONS: &[(&str, &str)] = &[(
    "magnitude_total",
    "measured source slices and caller workspace need a separate C binding; see docs/c-api.md",
)];

/// Names of the public functions `<name>_u` in `src/`, without the `_u` suffix.
fn rust_u_names(src: &str) -> Vec<String> {
    let mut v = Vec::new();
    for line in src.lines() {
        if let Some(rest) = line.strip_prefix("pub fn ") {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if let Some(plain) = name.strip_suffix("_u") {
                v.push(plain.to_string());
            }
        }
    }
    v
}

/// The rule: the names of `names` whose plain C call is in `plain_headers` and that have no `_u`
/// or `_propagate` call in `uncertain_header`, and no exception.
fn missing(names: &[String], plain_headers: &str, uncertain_header: &str) -> Vec<String> {
    names
        .iter()
        .filter(|n| {
            plain_headers.contains(&format!("rm_astroobs_{n}("))
                && !uncertain_header.contains(&format!("rm_astroobs_{n}_u("))
                && !uncertain_header.contains(&format!("rm_astroobs_{n}_propagate("))
                && !EXCEPTIONS.iter().any(|(e, why)| e == n && !why.is_empty())
        })
        .cloned()
        .collect()
}

#[test]
fn every_rust_u_function_with_a_c_plain_call_has_its_uncertain_c_call() {
    let mut names = Vec::new();
    for entry in fs::read_dir("src").unwrap() {
        let p = entry.unwrap().path();
        if p.extension().is_some_and(|e| e == "rs") {
            names.extend(rust_u_names(&fs::read_to_string(p).unwrap()));
        }
    }
    assert!(names.len() > 50, "the scan found too few functions");
    let plain = fs::read_to_string("capi/include/ricemath_astroobs.h").unwrap()
        + &fs::read_to_string("capi/include/ricemath_astroobs_settings.h").unwrap();
    let unc = fs::read_to_string("capi/include/ricemath_astro_obs_uncertain.h").unwrap();
    let m = missing(&names, &plain, &unc);
    assert!(m.is_empty(), "no uncertain C call for: {m:?}");
}

#[test]
fn the_check_fails_when_a_call_is_removed() {
    let names = vec!["dust_extinction_magnitude_with".to_string()];
    let plain = "int32_t rm_astroobs_dust_extinction_magnitude_with(";
    let with_u = "rm_astroobs_dust_extinction_magnitude_with_u(";
    let with_p = "rm_astroobs_dust_extinction_magnitude_with_propagate(";
    assert_eq!(missing(&names, plain, "").len(), 1);
    assert_eq!(missing(&names, plain, with_u), Vec::<String>::new());
    assert_eq!(missing(&names, plain, with_p), Vec::<String>::new());
}
