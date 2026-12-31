# Language coverage

Each language folder of this library should have each function of the C header. Some functions are
not there yet, and a few cannot be there. This page lists the functions that a language will not
have, with the technical reason. The functions that are only not written yet are in
`tools/language_gaps/LANGUAGE.txt`, one file for each language; other tasks write them.

| language | function | reason |
| --- | --- | --- |
| excel | ab_magnitude_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | air_refractivity_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | air_wavelength_from_vacuum_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | align | the function works on a settings object that a cell cannot hold, or on the process environment or a file; a custom function of Office.js runs in a sandbox with no process environment and no file access |
| excel | apply_env_text | the function works on a settings object that a cell cannot hold, or on the process environment or a file; a custom function of Office.js runs in a sandbox with no process environment and no file access |
| excel | apply_env_var | the function works on a settings object that a cell cannot hold, or on the process environment or a file; a custom function of Office.js runs in a sandbox with no process environment and no file access |
| excel | apply_yaml | the function works on a settings object that a cell cannot hold, or on the process environment or a file; a custom function of Office.js runs in a sandbox with no process environment and no file access |
| excel | dawes_limit_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | dust_extinction_coefficient_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | dust_extinction_magnitude_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | dust_extinction_magnitude_with_propagate | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | dust_extinction_magnitude_with_u | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | dust_extinction_ratio_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | fingerprint | the function works on a settings object that a cell cannot hold, or on the process environment or a file; a custom function of Office.js runs in a sandbox with no process environment and no file access |
| excel | flux_density_from_ab_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | flux_density_from_st_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | get | the function works on a settings object that a cell cannot hold, or on the process environment or a file; a custom function of Office.js runs in a sandbox with no process environment and no file access |
| excel | get_named | the function works on a settings object that a cell cannot hold, or on the process environment or a file; a custom function of Office.js runs in a sandbox with no process environment and no file access |
| excel | info | the function works on a settings object that a cell cannot hold, or on the process environment or a file; a custom function of Office.js runs in a sandbox with no process environment and no file access |
| excel | key_count | the function works on a settings object that a cell cannot hold, or on the process environment or a file; a custom function of Office.js runs in a sandbox with no process environment and no file access |
| excel | rayleigh_optical_depth_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | redshift_from_velocity_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | seeing_fwhm_fried_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | seeing_fwhm_power_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | set_named | the function works on a settings object that a cell cannot hold, or on the process environment or a file; a custom function of Office.js runs in a sandbox with no process environment and no file access |
| excel | st_magnitude_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | stellar_colour_excess_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | stellar_colour_excess_with_propagate | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | stellar_colour_excess_with_u | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | vacuum_wavelength_from_air_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | validate | the function works on a settings object that a cell cannot hold, or on the process environment or a file; a custom function of Office.js runs in a sandbox with no process environment and no file access |
| excel | velocity_from_redshift_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | velocity_from_wavelength_with | the function takes a settings object that the Rust library owns as a handle; a worksheet cell holds only a number, text or a range of them, and a custom function of Office.js keeps no state between calls |
| excel | write_yaml | the function works on a settings object that a cell cannot hold, or on the process environment or a file; a custom function of Office.js runs in a sandbox with no process environment and no file access |
