//! README examples and checks for the documented public function index.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_astro_obs::Error> {
    use ricemath_astro_obs::{airmass_plane_parallel, airmass_spherical, observed_magnitude};
    let zenith = 1.2_f64; // radians
    let radius_ratio = 6371.0 / 8.4; // planet radius / atmosphere height
    let flat = airmass_plane_parallel(zenith)?;
    let spherical = airmass_spherical(zenith, radius_ratio)?;
    let outside = 12.0; // magnitude above the atmosphere
    let coefficient = 0.2; // magnitudes per unit airmass
    let observed = observed_magnitude(outside, coefficient, spherical)?;
    assert!(spherical < flat && observed > outside);
    Ok::<(), ricemath_astro_obs::Error>(())
}

#[test]
fn readme_indexes_every_root_function_with_units() {
    // Given the root re-exports, when reading the index, then each function has a row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    assert!(readme.contains("| Function | Returns (units) | Main inputs (units) | Note |"));
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap_or_default();
        let (_, names) = declaration.rsplit_once("::").unwrap_or_default();
        for name in names.trim_matches(['{', '}', ' ', '\n']).split(',') {
            let name = name.trim();
            if name.starts_with(char::is_lowercase) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
}
