//! Number-form generation and checked boundary behavior.
use std::process::Command;

#[test]
fn c_number_forms_cover_the_index() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let output = Command::new("python3")
        .args(["-I", "tools/gen_c_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

use ricemath_astro_obs_capi::number_forms::*;
use ricemath_astro_obs_capi::*;

#[test]
fn rounded_forms_refuse_unrepresentable_integers_and_zero_denominators() {
    let mut out = 77.0_f64;
    let mut detail = core::mem::MaybeUninit::<RmAstroobsErrorDetail>::uninit();
    for x in [
        RmRatio {
            num: 9_007_199_254_740_993,
            den: 1,
        },
        RmRatio { num: 1, den: 0 },
        RmRatio {
            num: -9_007_199_254_740_993,
            den: -1,
        },
    ] {
        // SAFETY: both outputs are writable, aligned and disjoint locals.
        let code = unsafe {
            rm_astroobs_observed_magnitude_ratio(
                x,
                RmRatio { num: 0, den: 1 },
                RmRatio { num: 1, den: 1 },
                &raw mut out,
                detail.as_mut_ptr(),
            )
        };
        assert_eq!(rm_astroobs_error_kind(code), RM_ASTROOBS_INVALID_INPUT);
        assert_eq!(out.to_bits(), 77.0_f64.to_bits());
        // SAFETY: the function writes the supplied detail on every call.
        let written = unsafe { detail.assume_init() };
        assert_eq!(written.code, code);
        assert_eq!(written.field[0], core::ffi::c_char::from_ne_bytes(*b"m"));
    }
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_astroobs_observed_magnitude_i64(
            9_007_199_254_740_993,
            0,
            1,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rm_astroobs_error_kind(code), RM_ASTROOBS_INVALID_INPUT);
    // SAFETY: null output and detail are permitted and checked.
    let code = unsafe {
        rm_astroobs_observed_magnitude_i64(1, 0, 1, core::ptr::null_mut(), core::ptr::null_mut())
    };
    assert_eq!(code, RM_ASTROOBS_NULL_POINTER + 1024);
}

#[test]
fn exact_forms_keep_large_integers_and_refuse_output_overflow() {
    let mut out = RmRatio { num: 17, den: 19 };
    // SAFETY: output is writable and detail is null.
    assert_eq!(
        // SAFETY: output is a writable local and detail is null.
        unsafe {
            rm_astroobs_plate_scale_i64(9_007_199_254_740_993, &raw mut out, core::ptr::null_mut())
        },
        0
    );
    assert_eq!(
        out,
        RmRatio {
            num: 1,
            den: 9_007_199_254_740_993
        }
    );
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_astroobs_line_width_km_s_i64(i64::MAX, 1, &raw mut out, core::ptr::null_mut())
    };
    assert_eq!(code, RM_ASTROOBS_NO_VALUE);
    assert_eq!(out.den, 9_007_199_254_740_993);
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_astroobs_plate_scale_ratio(
            RmRatio { num: 1, den: 0 },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rm_astroobs_error_kind(code), RM_ASTROOBS_INVALID_INPUT);
}

#[test]
fn single_precision_rejects_results_above_its_range() {
    let mut out = 17.0_f32;
    // SAFETY: output is writable and detail is null.
    let code = unsafe {
        rm_astroobs_stellar_colour_excess_f32(f32::MAX, 2.0, &raw mut out, core::ptr::null_mut())
    };
    assert_eq!(code, RM_ASTROOBS_NO_VALUE);
    assert_eq!(out.to_bits(), 17.0_f32.to_bits());
}

#[test]
fn settings_number_forms_check_the_block_before_reading_it() {
    let mut out = 17.0_f64;
    // SAFETY: null settings is checked; output is a writable local and detail is null.
    let code = unsafe {
        rm_astroobs_stellar_colour_excess_with_i64(
            core::ptr::null(),
            1,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_ASTROOBS_NULL_POINTER + 256);
    assert_eq!(out.to_bits(), 17.0_f64.to_bits());
    let block = ricemath_astro_obs::settings::Settings::DEFAULT;
    let misaligned = (&raw const block).cast::<u8>().wrapping_add(1);
    // SAFETY: misalignment is checked before a read; output and detail meet their contracts.
    let code = unsafe {
        rm_astroobs_stellar_colour_excess_with_i64(
            misaligned,
            1,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_ASTROOBS_INVALID_INPUT + 256);
    assert_eq!(out.to_bits(), 17.0_f64.to_bits());
}

// Given the shared index, when C coverage runs, then every form is declared or explained.
fn coverage_errors(index: &str, table: &str, header: &str, omissions: &str) -> Vec<String> {
    let rows: std::collections::BTreeMap<_, _> = table
        .lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<_> = line.split('\t').collect();
            (cells.first().copied().unwrap_or_default(), cells)
        })
        .collect();
    let mut errors = Vec::new();
    for line in index.lines().skip(1) {
        let indexed: Vec<_> = line.split('\t').collect();
        let name = indexed.get(1).copied().unwrap_or_default();
        let Some(bound) = rows.get(name) else {
            errors.push(format!("{name}: missing C coverage row"));
            continue;
        };
        for (form, source, target) in [("f32", 3, 1), ("ratio", 5, 2), ("i64", 6, 3)] {
            let export = format!("rm_astroobs_{name}_{form}");
            let declared = bound.get(target).copied().unwrap_or_default();
            if declared == "-" {
                let reason = format!("{form}:");
                let entry = format!("- `{name}`:");
                if !bound.get(4).copied().unwrap_or_default().contains(&reason)
                    || !omissions
                        .lines()
                        .any(|line| line.starts_with(&entry) && line.contains(&reason))
                {
                    errors.push(format!("{export}: missing omission reason"));
                }
            } else if indexed.get(source) == Some(&"-") {
                errors.push(format!("{export}: form absent from shared index"));
            } else if declared != export || !header.contains(&format!(" {export}(")) {
                errors.push(format!("{export}: missing C declaration"));
            }
        }
    }
    errors
}

#[test]
fn every_indexed_form_is_declared_or_has_a_documented_omission() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let read = |path| std::fs::read_to_string(root.join(path)).unwrap();
    let errors = coverage_errors(
        &read("docs/number-forms.tsv"),
        &read("docs/c-number-forms.tsv"),
        &read("capi/include/ricemath_astroobs.h"),
        &read("docs/c-number-form-omissions.md"),
    );
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    for page in ["docs/c-api.md", "capi/README.md"] {
        assert!(read(page).contains("c-number-form-omissions.md"), "{page}");
    }
}

#[test]
fn coverage_rejects_a_missing_form_row_or_omission_reason() {
    let index = "module\tfunction\tf64\tf32\tuncertain\tratio\tinteger\n\
                 demo\thalf\tyes\tnative\tyes\trounded\tyes\n";
    let head = "function\tf32\tratio\ti64\treason\n";
    let row = "half\trm_astroobs_half_f32\trm_astroobs_half_ratio\t-\ti64: no scalar ABI\n";
    let table = format!("{head}{row}");
    let header = "int32_t rm_astroobs_half_f32(float x);\n\
                  int32_t rm_astroobs_half_ratio(rm_ratio x);\n";
    let page = "- `half`: i64: no scalar ABI.\n";
    assert_eq!(
        coverage_errors(index, &table, header, page),
        Vec::<String>::new()
    );
    let missing = header.replace("rm_astroobs_half_ratio", "removed");
    assert_eq!(
        coverage_errors(index, &table, &missing, page),
        ["rm_astroobs_half_ratio: missing C declaration"]
    );
    assert_eq!(
        coverage_errors(index, head, header, page),
        ["half: missing C coverage row"]
    );
    assert_eq!(
        coverage_errors(index, &table, header, ""),
        ["rm_astroobs_half_i64: missing omission reason"]
    );
    let unexplained = table.replace("i64: no scalar ABI", "-");
    assert_eq!(
        coverage_errors(index, &unexplained, header, page),
        ["rm_astroobs_half_i64: missing omission reason"]
    );
}

#[test]
fn r_generation_defers_only_the_generated_c_number_forms() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let output = Command::new("python3")
        .args(["-I", "r/tools/gen_wrappers.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let read = |path| std::fs::read_to_string(root.join(path)).unwrap();
    let wrappers = read("r/src/wrappers.c");
    for declaration in read("capi/include/number_forms.inc").lines() {
        if let Some(rest) = declaration.strip_prefix("int32_t ") {
            let (name, _) = rest.split_once('(').unwrap();
            assert!(!wrappers.contains(&format!("{name}(")), "{name}");
        }
    }
    // The plain dust function ends in ratio; its native float sibling stays deferred.
    assert!(wrappers.contains("rm_astroobs_dust_extinction_ratio("));
    assert!(read("r/R/functions.R").contains("dust_extinction_ratio <- function("));
    assert!(wrappers.contains("rm_astroobs_airmass_plane_parallel_f32("));
}
