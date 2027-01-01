# Language coverage

Each language folder of this library should have each function of the C header. Some functions are
not there yet, and a few cannot be there. This page lists the functions that a language will not
have, with the technical reason. The functions that are only not written yet are in
`tools/language_gaps/LANGUAGE.txt`, one file for each language; other tasks write them.

| language | function | reason |
| --- | --- | --- |
| ada | align | Ada owns a typed Settings_Record, not an opaque C settings handle; the compiler supplies its alignment. |
| ada | apply_env_var | the name is Ricemath_Astro_Obs.Settings.Apply_Env_Text for a NAME=value line; Ada takes caller-supplied text rather than reading the process environment. |
| ada | get | the name is Ricemath_Astro_Obs.Settings.Get_Value |
| ada | info | Ada exposes the fields of Settings_Record directly; Kind_Name describes configuration errors. There is no C key metadata record in this native binding. |
| ada | key_count | Ada exposes the keys as fields of Settings_Record rather than a C key registry to enumerate. |
| ada | validate | Ada checks values through Settings.Set, Set_Named and the text parsers when they are assigned; direct record edits bypass those checks. |
| ada | write_yaml | the name is Ricemath_Astro_Obs.Settings.Yaml |
| csharp | align | the settings block is a managed byte array that the runtime aligns to 8 bytes, so the package needs no align call |
| csharp | info | the result is a record with five fixed text buffers that a .NET caller reads only through an unsafe struct; Describe() gives the keys, the values and the layers |
| csharp | key_count | the package has no call that lists the C key table; the count of keys is the count of entries that Describe() returns |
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
| excel-xll | ab_magnitude_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | air_refractivity_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | air_wavelength_from_vacuum_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | apply_env_text | Operates on a caller-owned opaque C settings block; stateless worksheet calls cannot expose or mutate that pointer across recalculations. |
| excel-xll | apply_env_var | Operates on a caller-owned opaque C settings block; stateless worksheet calls cannot expose or mutate that pointer across recalculations. |
| excel-xll | apply_yaml | Operates on a caller-owned opaque C settings block; stateless worksheet calls cannot expose or mutate that pointer across recalculations. |
| excel-xll | dawes_limit_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | default | Operates on a caller-owned opaque C settings block; stateless worksheet calls cannot expose or mutate that pointer across recalculations. |
| excel-xll | dust_extinction_coefficient_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | dust_extinction_magnitude_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | dust_extinction_magnitude_with_propagate | Requires an opaque C settings block and its configured uncertainties; the worksheet has no settings handle to pass to uncertainty propagation. |
| excel-xll | dust_extinction_magnitude_with_u | Requires an opaque C settings block and its configured uncertainties; the worksheet has no settings handle to pass to uncertainty propagation. |
| excel-xll | dust_extinction_ratio_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | fingerprint | Operates on a caller-owned opaque C settings block; stateless worksheet calls cannot expose or mutate that pointer across recalculations. |
| excel-xll | flux_density_from_ab_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | flux_density_from_st_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | get | Operates on a caller-owned opaque C settings block; stateless worksheet calls cannot expose or mutate that pointer across recalculations. |
| excel-xll | get_named | Operates on a caller-owned opaque C settings block; stateless worksheet calls cannot expose or mutate that pointer across recalculations. |
| excel-xll | rayleigh_optical_depth_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | redshift_from_velocity_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | seeing_fwhm_fried_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | seeing_fwhm_power_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | set_named | Operates on a caller-owned opaque C settings block; stateless worksheet calls cannot expose or mutate that pointer across recalculations. |
| excel-xll | st_magnitude_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | stellar_colour_excess_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | stellar_colour_excess_with_propagate | Requires an opaque C settings block and its configured uncertainties; the worksheet has no settings handle to pass to uncertainty propagation. |
| excel-xll | stellar_colour_excess_with_u | Requires an opaque C settings block and its configured uncertainties; the worksheet has no settings handle to pass to uncertainty propagation. |
| excel-xll | vacuum_wavelength_from_air_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | validate | Operates on a caller-owned opaque C settings block; stateless worksheet calls cannot expose or mutate that pointer across recalculations. |
| excel-xll | velocity_from_redshift_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | velocity_from_wavelength_with | Requires a caller-owned opaque C settings block; a worksheet value cannot carry its aligned pointer and lifetime. Use the plain worksheet function with explicit inputs. |
| excel-xll | write_yaml | Operates on a caller-owned opaque C settings block; stateless worksheet calls cannot expose or mutate that pointer across recalculations. |
| go | align | the Go package is pure Go and holds the settings in the Settings struct, not in a C memory block, so no alignment exists |
| go | key_count | the name is len(Info()) |
| go | write_yaml | the name is YAML |
| java | info | the result is a record with five fixed text buffers that a Java caller reads only through a foreign memory layout; describe() gives the keys, the values and the layers |
| java | key_count | the package has no call that lists the C key table; the count of keys is the count of entries that describe() returns |
| matlab | ab_magnitude_with | the name is `ricemath_astroobs_settings('with', s, 'ab_magnitude', ...)` |
| matlab | air_refractivity_with | the name is `ricemath_astroobs_settings('with', s, 'air_refractivity', ...)` |
| matlab | air_wavelength_from_vacuum_with | the name is `ricemath_astroobs_settings('with', s, 'air_wavelength_from_vacuum', ...)` |
| matlab | dawes_limit_with | the name is `ricemath_astroobs_settings('with', s, 'dawes_limit', ...)` |
| matlab | dust_extinction_coefficient_with | the name is `ricemath_astroobs_settings('with', s, 'dust_extinction_coefficient', ...)` |
| matlab | dust_extinction_magnitude_with | the name is `ricemath_astroobs_settings('with', s, 'dust_extinction_magnitude', ...)` |
| matlab | dust_extinction_magnitude_with_propagate | the name is `ricemath_astroobs_settings('with_propagate', s, 'dust_extinction_magnitude', ...)` |
| matlab | dust_extinction_magnitude_with_u | the name is `ricemath_astroobs_settings('with_u', s, 'dust_extinction_magnitude', ...)` |
| matlab | dust_extinction_ratio_with | the name is `ricemath_astroobs_settings('with', s, 'dust_extinction_ratio', ...)` |
| matlab | flux_density_from_ab_with | the name is `ricemath_astroobs_settings('with', s, 'flux_density_from_ab', ...)` |
| matlab | flux_density_from_st_with | the name is `ricemath_astroobs_settings('with', s, 'flux_density_from_st', ...)` |
| matlab | rayleigh_optical_depth_with | the name is `ricemath_astroobs_settings('with', s, 'rayleigh_optical_depth', ...)` |
| matlab | redshift_from_velocity_with | the name is `ricemath_astroobs_settings('with', s, 'redshift_from_velocity', ...)` |
| matlab | seeing_fwhm_fried_with | the name is `ricemath_astroobs_settings('with', s, 'seeing_fwhm_fried', ...)` |
| matlab | seeing_fwhm_power_with | the name is `ricemath_astroobs_settings('with', s, 'seeing_fwhm_power', ...)` |
| matlab | st_magnitude_with | the name is `ricemath_astroobs_settings('with', s, 'st_magnitude', ...)` |
| matlab | stellar_colour_excess_with | the name is `ricemath_astroobs_settings('with', s, 'stellar_colour_excess', ...)` |
| matlab | stellar_colour_excess_with_propagate | the name is `ricemath_astroobs_settings('with_propagate', s, 'stellar_colour_excess', ...)` |
| matlab | stellar_colour_excess_with_u | the name is `ricemath_astroobs_settings('with_u', s, 'stellar_colour_excess', ...)` |
| matlab | vacuum_wavelength_from_air_with | the name is `ricemath_astroobs_settings('with', s, 'vacuum_wavelength_from_air', ...)` |
| matlab | velocity_from_redshift_with | the name is `ricemath_astroobs_settings('with', s, 'velocity_from_redshift', ...)` |
| matlab | velocity_from_wavelength_with | the name is `ricemath_astroobs_settings('with', s, 'velocity_from_wavelength', ...)` |
| perl | ab_magnitude_with | the name is ab_magnitude(value, { settings => $settings }) |
| perl | air_refractivity_with | the name is air_refractivity(value, { settings => $settings }) |
| perl | air_wavelength_from_vacuum_with | the name is air_wavelength_from_vacuum(value, { settings => $settings }) |
| perl | dawes_limit_with | the name is dawes_limit(aperture, { settings => $settings }) |
| perl | dust_extinction_coefficient_with | the name is dust_extinction_coefficient(wavelength, { settings => $settings }) |
| perl | dust_extinction_magnitude_with | the name is dust_extinction_magnitude(wavelength, colour_excess, { settings => $settings }) |
| perl | dust_extinction_magnitude_with_propagate | the name is dust_extinction_magnitude(wavelength, { value => $value, std_dev => $sd }, { settings => $settings }); returns value, std_dev and gradient for the single measured input |
| perl | dust_extinction_magnitude_with_u | the name is dust_extinction_magnitude(wavelength, { value => $value, std_dev => $sd }, { settings => $settings }) |
| perl | dust_extinction_ratio_with | the name is dust_extinction_ratio(wavelength, { settings => $settings }) |
| perl | flux_density_from_ab_with | the name is flux_density_from_ab(magnitude, { settings => $settings }) |
| perl | flux_density_from_st_with | the name is flux_density_from_st(magnitude, { settings => $settings }) |
| perl | rayleigh_optical_depth_with | the name is rayleigh_optical_depth(tau_ref, wavelength, wavelength_ref, pressure, pressure_ref, { settings => $settings }) |
| perl | redshift_from_velocity_with | the name is redshift_from_velocity(velocity, { settings => $settings }) |
| perl | seeing_fwhm_fried_with | the name is seeing_fwhm_fried(wavelength, r0, { settings => $settings }) |
| perl | seeing_fwhm_power_with | the name is seeing_fwhm_power(fwhm_ref, wavelength, reference_wavelength, { settings => $settings }) |
| perl | st_magnitude_with | the name is st_magnitude(value, { settings => $settings }) |
| perl | stellar_colour_excess_with | the name is stellar_colour_excess(value, { settings => $settings }) |
| perl | stellar_colour_excess_with_propagate | the name is stellar_colour_excess({ value => $value, std_dev => $sd }, { settings => $settings }); returns value, std_dev and gradient for the single measured input |
| perl | stellar_colour_excess_with_u | the name is stellar_colour_excess({ value => $value, std_dev => $sd }, { settings => $settings }) |
| perl | vacuum_wavelength_from_air_with | the name is vacuum_wavelength_from_air(value, { settings => $settings }) |
| perl | velocity_from_redshift_with | the name is velocity_from_redshift(value, { settings => $settings }) |
| perl | velocity_from_wavelength_with | the name is velocity_from_wavelength(wavelength, rest_wavelength, { settings => $settings }) |
| r | ab_magnitude_with | the name is `ab_magnitude(..., settings = s)` |
| r | air_refractivity_with | the name is `air_refractivity(..., settings = s)` |
| r | air_wavelength_from_vacuum_with | the name is `air_wavelength_from_vacuum(..., settings = s)` |
| r | dawes_limit_with | the name is `dawes_limit(..., settings = s)` |
| r | dust_extinction_coefficient_with | the name is `dust_extinction_coefficient(..., settings = s)` |
| r | dust_extinction_magnitude_with | the name is `dust_extinction_magnitude(..., settings = s)` |
| r | dust_extinction_ratio_with | the name is `dust_extinction_ratio(..., settings = s)` |
| r | flux_density_from_ab_with | the name is `flux_density_from_ab(..., settings = s)` |
| r | flux_density_from_st_with | the name is `flux_density_from_st(..., settings = s)` |
| r | rayleigh_optical_depth_with | the name is `rayleigh_optical_depth(..., settings = s)` |
| r | redshift_from_velocity_with | the name is `redshift_from_velocity(..., settings = s)` |
| r | seeing_fwhm_fried_with | the name is `seeing_fwhm_fried(..., settings = s)` |
| r | seeing_fwhm_power_with | the name is `seeing_fwhm_power(..., settings = s)` |
| r | st_magnitude_with | the name is `st_magnitude(..., settings = s)` |
| r | stellar_colour_excess_with | the name is `stellar_colour_excess(..., settings = s)` |
| r | vacuum_wavelength_from_air_with | the name is `vacuum_wavelength_from_air(..., settings = s)` |
| r | velocity_from_redshift_with | the name is `velocity_from_redshift(..., settings = s)` |
| r | velocity_from_wavelength_with | the name is `velocity_from_wavelength(..., settings = s)` |
