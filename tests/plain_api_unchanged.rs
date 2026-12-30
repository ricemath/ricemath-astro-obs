//! A caller who does not use uncertainty must see no change. This test pins each public Rust
//! signature, each function of the C header and the result bits (f64 and f32) of each public scalar
//! function at normal points, all in `tests/data/plain_api.txt`. A new function is allowed; a
//! changed or missing pinned item fails and names the function. The test only reads; the data is
//! written by `tests/plain_api_pin_writer.rs` (command in the header of the data file).

mod plain_api_support;

use std::collections::BTreeMap;
use std::fs;

use plain_api_support::{c_signatures, call, root, rust_signatures};

fn name_of(sig: &str, c: bool) -> String {
    if c {
        let head = sig.split('(').next().unwrap_or("");
        head.rsplit("rm_astroobs_").next().unwrap_or("").to_string()
    } else {
        sig.trim_start_matches("pub fn ")
            .split(['<', '('])
            .next()
            .unwrap_or("")
            .to_string()
    }
}

fn pinned() -> String {
    fs::read_to_string(root().join("tests/data/plain_api.txt")).unwrap()
}

fn check_signatures(prefix: &str, current: &[(String, String)], c: bool) {
    let now: BTreeMap<&str, &str> = current
        .iter()
        .map(|(n, s)| (n.as_str(), s.as_str()))
        .collect();
    let data = pinned();
    let mut failures = Vec::new();
    let mut count = 0_usize;
    for sig in data.lines().filter_map(|l| l.strip_prefix(prefix)) {
        count += 1;
        let name = name_of(sig, c);
        match now.get(name.as_str()) {
            None => failures.push(format!("{name}: missing")),
            Some(s) if *s != sig => failures.push(format!(
                "{name}: signature changed\n  pinned:  {sig}\n  current: {s}"
            )),
            Some(_) => {}
        }
    }
    assert!(count >= 50, "{prefix}: only {count} pinned signatures");
    assert!(
        failures.is_empty(),
        "plain API changed:\n{}",
        failures.join("\n")
    );
}

#[test]
fn rust_signatures_are_unchanged() {
    check_signatures("rust ", &rust_signatures(), false);
}

#[test]
fn c_header_functions_are_unchanged() {
    check_signatures("c ", &c_signatures(), true);
}

fn parse_bits(word: &str) -> Option<u64> {
    u64::from_str_radix(word, 16).ok()
}

fn replay<const F32: bool>() -> BTreeMap<String, usize> {
    let tag = if F32 { "val f32 " } else { "val f64 " };
    let data = pinned();
    let mut failures = Vec::new();
    let mut points: BTreeMap<String, usize> = BTreeMap::new();
    for rest in data.lines().filter_map(|l| l.strip_prefix(tag)) {
        let (left, want) = rest.split_once(" = ").unwrap();
        let mut words = left.split(' ');
        let name = words.next().unwrap().to_string();
        let args: Vec<u64> = words.map(|w| parse_bits(w).unwrap()).collect();
        *points.entry(name.clone()).or_insert(0) += 1;
        let got = if F32 {
            let a: Vec<f32> = args
                .iter()
                .map(|b| f32::from_bits(u32::try_from(*b).unwrap()))
                .collect();
            call::<f32>(&name, &a)
                .map(|r| r.map_or_else(|_| "err".to_string(), |v| format!("{:08x}", v.to_bits())))
        } else {
            let a: Vec<f64> = args.iter().map(|b| f64::from_bits(*b)).collect();
            call::<f64>(&name, &a)
                .map(|r| r.map_or_else(|_| "err".to_string(), |v| format!("{:016x}", v.to_bits())))
        };
        match got {
            None => failures.push(format!(
                "{name}: cannot be called with {} arguments",
                args.len()
            )),
            Some(g) if g != want => failures.push(format!(
                "{name}: result bits changed, pinned {want}, now {g}"
            )),
            Some(_) => {}
        }
    }
    assert!(
        failures.is_empty(),
        "plain API changed:\n{}",
        failures.join("\n")
    );
    points
}

#[test]
fn f64_results_are_unchanged() {
    let points = replay::<false>();
    assert!(
        points.len() >= 50 && points.values().all(|n| *n >= 3),
        "too few pinned points"
    );
}

#[test]
fn scope_table_lists_every_public_function() {
    let doc = fs::read_to_string(root().join("docs/uncertainty-scope.md")).unwrap();
    let mut missing = Vec::new();
    for (name, _) in rust_signatures() {
        // An uncertain form is listed under the row of its plain function.
        // A `_with` form (it uses the settings) is listed under the row of the same plain
        // function, also its `_with_u` form.
        let strip = |n: &str| {
            ["_u_f32", "_u", "_propagate"]
                .iter()
                .find_map(|s| n.strip_suffix(s))
                .map_or(n.to_string(), str::to_string)
        };
        let name = strip(&name);
        let name = name.strip_suffix("_with").unwrap_or(&name).to_string();
        let prefix = format!("| `{name}` |");
        let ok = doc
            .lines()
            .find(|l| l.starts_with(&prefix))
            .is_some_and(|r| {
                let cells: Vec<&str> = r.split('|').map(str::trim).collect();
                match cells.get(3) {
                    Some(&"in scope") => true,
                    Some(&"not in scope") => cells.get(4).is_some_and(|reason| !reason.is_empty()),
                    _ => false,
                }
            });
        if !ok {
            missing.push(name);
        }
    }
    assert!(
        missing.is_empty(),
        "docs/uncertainty-scope.md has no valid row for: {missing:?}"
    );
}

#[test]
fn f32_results_are_unchanged() {
    let points = replay::<true>();
    assert!(
        points.len() >= 50 && points.values().all(|n| *n >= 3),
        "too few pinned points"
    );
}

/// All ricemath libraries use one version of libm; another one makes two of them unusable together.
#[test]
fn libm_version_is_exact() {
    let manifest = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let line = manifest
        .lines()
        .find(|l| l.trim_start().starts_with("libm"))
        .expect("Cargo.toml names libm");
    assert!(
        line.contains("\"=0.2.16\""),
        "libm is not pinned to =0.2.16: {line}"
    );
    assert!(
        !line.contains("force-soft-floats"),
        "the feature force-soft-floats is on: {line}"
    );
}
