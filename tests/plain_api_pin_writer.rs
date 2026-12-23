//! Writes `tests/data/plain_api.txt`. Ignored by default; the check `plain_api_unchanged.rs` never
//! writes. Command:
//! `cargo test --test plain_api_pin_writer -- --ignored`
//! The sample points below are inputs (normal points of each function), not results; the results
//! are the bits that the current code returns.

mod plain_api_support;

use core::fmt::Write as _;

use plain_api_support::{c_signatures, call, rust_signatures};

const HEADER: &str = "# Pinned plain API of ricemath-astro-obs: signatures and result bits.\n\
# Written by: cargo test --test plain_api_pin_writer -- --ignored\n\
# Read by tests/plain_api_unchanged.rs, which never writes it.\n\
# rust <signature>; c <declaration>; val <type> <function> <argument bits...> = <result bits or err>\n";

const SAMPLES: &[(&str, &[&str])] = &[
    ("airmass_plane_parallel", &["0.3", "0.8", "1.2"]),
    ("airmass_spherical", &["0.3,800", "0.8,800", "1.2,600"]),
    ("airmass_exponential", &["0.3,800", "0.8,800", "1.2,600"]),
    (
        "observed_magnitude",
        &["12.5,0.2,1.3", "15,0.15,2", "9.8,0.3,1.05"],
    ),
    (
        "extra_atmospheric_magnitude",
        &["12.5,0.2,1.3", "15,0.15,2", "9.8,0.3,1.05"],
    ),
    ("transmission", &["0.1,1.2", "0.25,2.0", "0.05,1.5"]),
    ("extinction_from_optical_depth", &["0.1", "0.25", "0.5"]),
    ("optical_depth_from_extinction", &["0.1", "0.3", "0.5"]),
    (
        "optical_depth_power_law",
        &["0.2,450,550,1.3", "0.1,700,550,1.0", "0.3,400,500,1.5"],
    ),
    (
        "angstrom_exponent",
        &["0.3,400,0.2,600", "0.25,450,0.1,700", "0.4,500,0.15,800"],
    ),
    (
        "rayleigh_optical_depth",
        &[
            "0.1,450,550,900,1013.25",
            "0.05,600,550,1000,1013.25",
            "0.2,400,500,800,1013.25",
        ],
    ),
    ("ab_magnitude", &["3631", "1.5", "0.001"]),
    ("flux_density_from_ab", &["0", "10.5", "20"]),
    ("st_magnitude", &["3.63e-9", "1e-10", "1e-12"]),
    ("flux_density_from_st", &["0", "10", "20"]),
    (
        "flux_nu_from_lambda",
        &["3.63e-9,5500", "1e-10,4500", "2e-11,7000"],
    ),
    (
        "flux_lambda_from_nu",
        &["3631,5500", "1.5,4500", "0.01,7000"],
    ),
    (
        "zenith_distance",
        &["0.5,0.3,0.7", "1.0,-0.2,0.6", "-0.8,0.5,0.9"],
    ),
    (
        "parallactic_angle",
        &["0.5,0.3,0.7", "1.0,-0.2,0.6", "-0.8,0.5,0.9"],
    ),
    (
        "hour_angle_at_zenith_distance",
        &["1.0,0.3,0.7", "1.2,0.1,0.6", "0.9,0.2,0.8"],
    ),
    (
        "zenith_distance_rate",
        &["0.5,0.3,0.7", "1.0,-0.2,0.6", "-0.8,0.5,0.9"],
    ),
    (
        "parallactic_angle_rate",
        &["0.5,0.3,0.7", "1.0,-0.2,0.6", "-0.8,0.5,0.9"],
    ),
    ("magnitude_from_flux_ratio", &["0.5", "2", "10"]),
    ("flux_ratio_from_magnitude", &["0.5", "2.5", "5"]),
    ("magnitude_sum", &["10,11", "12.3,12.3", "8.5,14"]),
    ("distance_modulus", &["10", "100", "1500"]),
    ("distance_from_modulus", &["5", "10", "15.5"]),
    ("absolute_magnitude", &["12.5,100", "8,10", "15,2500"]),
    ("apparent_magnitude", &["4.8,10", "-2,100", "1.5,1500"]),
    ("magnitude_per_pixel", &["21.5,0.25", "20,1", "23,4"]),
    ("surface_brightness", &["15,0.25", "12,1", "18,4"]),
    ("count_rate", &["15,25", "18,26.5", "12,24"]),
    ("magnitude_error_from_snr", &["5", "20", "100"]),
    ("ozone_column_from_dobson", &["300", "250", "400"]),
    (
        "ozone_optical_depth",
        &["1e-21,300", "3e-21,350", "5e-22,250"],
    ),
    (
        "ozone_extinction_magnitude",
        &["0.03,1.2", "0.1,2", "0.01,1.5"],
    ),
    ("plate_scale", &["2000", "3500", "10000"]),
    ("angular_size", &["0.01,2000", "5,3500", "0.1,10000"]),
    ("size_from_angle", &["1e-5,2000", "4e-6,3500", "1e-4,1000"]),
    ("focal_plane_angle", &["1,2000", "0.5,3500", "10,1000"]),
    (
        "focal_plane_offset",
        &["1e-4,2000", "2e-5,3500", "1e-3,1000"],
    ),
    ("diffraction_limit", &["5.5e-7,0.2", "1e-6,1.5", "4e-7,0.1"]),
    (
        "refraction_from_apparent",
        &["0.5,1.000277", "1.0,1.000277", "1.3,1.00029"],
    ),
    (
        "refraction_from_true",
        &["0.5,1.000277", "1.0,1.000277", "1.3,1.00029"],
    ),
    (
        "differential_refraction",
        &[
            "0.8,1.000277,1.00029",
            "1.0,1.0003,1.00028",
            "0.5,1.00027,1.00031",
        ],
    ),
    (
        "refraction_tan_series",
        &[
            "0.5,2.9e-4,-3.2e-7",
            "0.9,2.9e-4,-3.2e-7",
            "1.1,2.8e-4,-3e-7",
        ],
    ),
    (
        "refraction_shell_from_apparent",
        &["0.5,1.000277,800", "1.0,1.000277,800", "1.3,1.00029,1000"],
    ),
    (
        "refraction_shell_from_true",
        &["0.5,1.000277,800", "1.0,1.000277,800", "1.3,1.00029,1000"],
    ),
    ("dawes_limit", &["0.1", "0.2", "0.5"]),
    (
        "seeing_fwhm_fried",
        &["5e-7,0.1", "6.5e-7,0.05", "1e-6,0.2"],
    ),
    (
        "seeing_fwhm_power",
        &["1.0,4.5e-7,5.5e-7", "1.5,7e-7,5.5e-7", "0.8,1e-6,5e-7"],
    ),
    (
        "signal_to_noise",
        &[
            "100,10,0.1,5,25,60",
            "50,20,0.5,3,16,300",
            "1000,5,0.01,10,9,10",
        ],
    ),
    (
        "exposure_time",
        &[
            "20,100,10,0.1,5,25",
            "10,50,20,0.5,3,16",
            "50,1000,5,0.01,10,9",
        ],
    ),
    (
        "limiting_source_rate",
        &[
            "10,60,10,0.1,5,25",
            "5,300,20,0.5,3,16",
            "20,10,5,0.01,10,9",
        ],
    ),
    (
        "signal_to_noise_ccd",
        &[
            "100,10,0.1,5,0.3,25,400,60",
            "50,20,0.5,3,0.3,16,300,300",
            "1000,5,0.01,10,0.5,9,200,10",
        ],
    ),
    (
        "exposure_time_ccd",
        &[
            "20,100,10,0.1,5,0.3,25,400",
            "10,50,20,0.5,3,0.3,16,300",
            "50,1000,5,0.01,10,0.5,9,200",
        ],
    ),
    (
        "limiting_source_rate_ccd",
        &[
            "10,60,10,0.1,5,0.3,25,400",
            "5,300,20,0.5,3,0.3,16,300",
            "20,10,5,0.01,10,0.5,9,200",
        ],
    ),
];

fn bits64(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}
fn bits32(x: f32) -> String {
    format!("{:08x}", x.to_bits())
}

#[test]
#[ignore = "writes the data file; run by hand with the command in the header"]
fn write_plain_api_pins() {
    let mut out = String::from(HEADER);
    for (_, sig) in rust_signatures() {
        writeln!(out, "rust {sig}").unwrap();
    }
    for (_, sig) in c_signatures() {
        writeln!(out, "c {sig}").unwrap();
    }
    for (name, points) in SAMPLES {
        assert!(points.len() >= 3, "{name}: fewer than 3 points");
        for point in *points {
            let a64: Vec<f64> = point.split(',').map(|s| s.parse().unwrap()).collect();
            let a32: Vec<f32> = point.split(',').map(|s| s.parse().unwrap()).collect();
            let r64 = call::<f64>(name, &a64).unwrap_or_else(|| panic!("{name}: no dispatch"));
            let r32 = call::<f32>(name, &a32).unwrap_or_else(|| panic!("{name}: no dispatch"));
            let args64: Vec<String> = a64.iter().map(|x| bits64(*x)).collect();
            let args32: Vec<String> = a32.iter().map(|x| bits32(*x)).collect();
            assert!(
                r64.is_ok() && r32.is_ok(),
                "{name} at {point}: not a normal point"
            );
            let v64 = r64.map_or_else(|_| "err".to_string(), bits64);
            let v32 = r32.map_or_else(|_| "err".to_string(), bits32);
            writeln!(out, "val f64 {name} {} = {v64}", args64.join(" ")).unwrap();
            writeln!(out, "val f32 {name} {} = {v32}", args32.join(" ")).unwrap();
        }
    }
    let path = "tests/data/plain_api.txt";
    std::fs::write(plain_api_support::root().join(path), out).unwrap();
}
