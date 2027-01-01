# Language coverage

Each language folder of this library should have each function of the C header. Some functions are
not there yet, and a few cannot be there. This page lists the functions that a language will not
have, with the technical reason. The functions that are only not written yet are in
`tools/language_gaps/LANGUAGE.txt`, one file for each language; other tasks write them.

| language | function | reason |
| --- | --- | --- |
| csharp | align | the settings block is a managed byte array that the runtime aligns to 8 bytes, so the package needs no align call |
| csharp | info | the result is a record with five fixed text buffers that a .NET caller reads only through an unsafe struct; Describe() gives the keys, the values and the layers |
| csharp | key_count | the package has no call that lists the C key table; the count of keys is the count of entries that Describe() returns |
| go | align | the Go package is pure Go and holds the settings in the Settings struct, not in a C memory block, so no alignment exists |
| go | key_count | the name is len(Info()) |
| go | write_yaml | the name is YAML |
| java | info | the result is a record with five fixed text buffers that a Java caller reads only through a foreign memory layout; describe() gives the keys, the values and the layers |
| java | key_count | the package has no call that lists the C key table; the count of keys is the count of entries that describe() returns |
| ada | align | Ada owns a typed Settings_Record, not an opaque C settings handle; the compiler supplies its alignment. |
| ada | apply_env_var | the name is Ricemath_Astro_Obs.Settings.Apply_Env_Text for a NAME=value line; Ada takes caller-supplied text rather than reading the process environment. |
| ada | get | the name is Ricemath_Astro_Obs.Settings.Get_Value |
| ada | info | Ada exposes the fields of Settings_Record directly; Kind_Name describes configuration errors. There is no C key metadata record in this native binding. |
| ada | key_count | Ada exposes the keys as fields of Settings_Record rather than a C key registry to enumerate. |
| ada | validate | Ada checks values through Settings.Set, Set_Named and the text parsers when they are assigned; direct record edits bypass those checks. |
| ada | write_yaml | the name is Ricemath_Astro_Obs.Settings.Yaml |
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

<!-- C NUMBER FORMS -->
| ada | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | air_refractivity_f32 | the forms of this language come with its own task |
| ada | air_wavelength_from_vacuum_f32 | the forms of this language come with its own task |
| ada | colour_excess_from_line_ratio_f32 | the forms of this language come with its own task |
| ada | dust_extinction_coefficient_f32 | the forms of this language come with its own task |
| ada | dust_extinction_magnitude_f32 | the forms of this language come with its own task |
| ada | dust_extinction_ratio_f32 | the forms of this language come with its own task |
| ada | flux_corrected_for_extinction_f32 | the forms of this language come with its own task |
| ada | k_correction_power_law_f32 | the forms of this language come with its own task |
| ada | line_width_intrinsic_f32 | the forms of this language come with its own task |
| ada | line_width_km_s_f32 | the forms of this language come with its own task |
| ada | log10_nu_l_nu_f32 | the forms of this language come with its own task |
| ada | redshift_from_velocity_f32 | the forms of this language come with its own task |
| ada | stellar_colour_excess_f32 | the forms of this language come with its own task |
| ada | vacuum_wavelength_from_air_f32 | the forms of this language come with its own task |
| ada | velocity_from_redshift_f32 | the forms of this language come with its own task |
| ada | velocity_from_wavelength_f32 | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | air_refractivity_f32 | the forms of this language come with its own task |
| cobol | air_wavelength_from_vacuum_f32 | the forms of this language come with its own task |
| cobol | colour_excess_from_line_ratio_f32 | the forms of this language come with its own task |
| cobol | dust_extinction_coefficient_f32 | the forms of this language come with its own task |
| cobol | dust_extinction_magnitude_f32 | the forms of this language come with its own task |
| cobol | dust_extinction_ratio_f32 | the forms of this language come with its own task |
| cobol | flux_corrected_for_extinction_f32 | the forms of this language come with its own task |
| cobol | k_correction_power_law_f32 | the forms of this language come with its own task |
| cobol | line_width_intrinsic_f32 | the forms of this language come with its own task |
| cobol | line_width_km_s_f32 | the forms of this language come with its own task |
| cobol | log10_nu_l_nu_f32 | the forms of this language come with its own task |
| cobol | redshift_from_velocity_f32 | the forms of this language come with its own task |
| cobol | stellar_colour_excess_f32 | the forms of this language come with its own task |
| cobol | vacuum_wavelength_from_air_f32 | the forms of this language come with its own task |
| cobol | velocity_from_redshift_f32 | the forms of this language come with its own task |
| cobol | velocity_from_wavelength_f32 | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | air_refractivity_f32 | the forms of this language come with its own task |
| csharp | air_wavelength_from_vacuum_f32 | the forms of this language come with its own task |
| csharp | colour_excess_from_line_ratio_f32 | the forms of this language come with its own task |
| csharp | dust_extinction_coefficient_f32 | the forms of this language come with its own task |
| csharp | dust_extinction_magnitude_f32 | the forms of this language come with its own task |
| csharp | dust_extinction_ratio_f32 | the forms of this language come with its own task |
| csharp | flux_corrected_for_extinction_f32 | the forms of this language come with its own task |
| csharp | k_correction_power_law_f32 | the forms of this language come with its own task |
| csharp | line_width_intrinsic_f32 | the forms of this language come with its own task |
| csharp | line_width_km_s_f32 | the forms of this language come with its own task |
| csharp | log10_nu_l_nu_f32 | the forms of this language come with its own task |
| csharp | redshift_from_velocity_f32 | the forms of this language come with its own task |
| csharp | stellar_colour_excess_f32 | the forms of this language come with its own task |
| csharp | vacuum_wavelength_from_air_f32 | the forms of this language come with its own task |
| csharp | velocity_from_redshift_f32 | the forms of this language come with its own task |
| csharp | velocity_from_wavelength_f32 | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | air_refractivity_f32 | the forms of this language come with its own task |
| excel | air_wavelength_from_vacuum_f32 | the forms of this language come with its own task |
| excel | colour_excess_from_line_ratio_f32 | the forms of this language come with its own task |
| excel | dust_extinction_coefficient_f32 | the forms of this language come with its own task |
| excel | dust_extinction_magnitude_f32 | the forms of this language come with its own task |
| excel | dust_extinction_ratio_f32 | the forms of this language come with its own task |
| excel | flux_corrected_for_extinction_f32 | the forms of this language come with its own task |
| excel | k_correction_power_law_f32 | the forms of this language come with its own task |
| excel | line_width_intrinsic_f32 | the forms of this language come with its own task |
| excel | line_width_km_s_f32 | the forms of this language come with its own task |
| excel | log10_nu_l_nu_f32 | the forms of this language come with its own task |
| excel | redshift_from_velocity_f32 | the forms of this language come with its own task |
| excel | stellar_colour_excess_f32 | the forms of this language come with its own task |
| excel | vacuum_wavelength_from_air_f32 | the forms of this language come with its own task |
| excel | velocity_from_redshift_f32 | the forms of this language come with its own task |
| excel | velocity_from_wavelength_f32 | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | air_refractivity_f32 | the forms of this language come with its own task |
| excel-xll | air_wavelength_from_vacuum_f32 | the forms of this language come with its own task |
| excel-xll | colour_excess_from_line_ratio_f32 | the forms of this language come with its own task |
| excel-xll | dust_extinction_coefficient_f32 | the forms of this language come with its own task |
| excel-xll | dust_extinction_magnitude_f32 | the forms of this language come with its own task |
| excel-xll | dust_extinction_ratio_f32 | the forms of this language come with its own task |
| excel-xll | flux_corrected_for_extinction_f32 | the forms of this language come with its own task |
| excel-xll | k_correction_power_law_f32 | the forms of this language come with its own task |
| excel-xll | line_width_intrinsic_f32 | the forms of this language come with its own task |
| excel-xll | line_width_km_s_f32 | the forms of this language come with its own task |
| excel-xll | log10_nu_l_nu_f32 | the forms of this language come with its own task |
| excel-xll | redshift_from_velocity_f32 | the forms of this language come with its own task |
| excel-xll | stellar_colour_excess_f32 | the forms of this language come with its own task |
| excel-xll | vacuum_wavelength_from_air_f32 | the forms of this language come with its own task |
| excel-xll | velocity_from_redshift_f32 | the forms of this language come with its own task |
| excel-xll | velocity_from_wavelength_f32 | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | air_refractivity_f32 | the forms of this language come with its own task |
| fortran | air_wavelength_from_vacuum_f32 | the forms of this language come with its own task |
| fortran | colour_excess_from_line_ratio_f32 | the forms of this language come with its own task |
| fortran | dust_extinction_coefficient_f32 | the forms of this language come with its own task |
| fortran | dust_extinction_magnitude_f32 | the forms of this language come with its own task |
| fortran | dust_extinction_ratio_f32 | the forms of this language come with its own task |
| fortran | flux_corrected_for_extinction_f32 | the forms of this language come with its own task |
| fortran | k_correction_power_law_f32 | the forms of this language come with its own task |
| fortran | line_width_intrinsic_f32 | the forms of this language come with its own task |
| fortran | line_width_km_s_f32 | the forms of this language come with its own task |
| fortran | log10_nu_l_nu_f32 | the forms of this language come with its own task |
| fortran | redshift_from_velocity_f32 | the forms of this language come with its own task |
| fortran | stellar_colour_excess_f32 | the forms of this language come with its own task |
| fortran | vacuum_wavelength_from_air_f32 | the forms of this language come with its own task |
| fortran | velocity_from_redshift_f32 | the forms of this language come with its own task |
| fortran | velocity_from_wavelength_f32 | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | air_refractivity_f32 | the forms of this language come with its own task |
| go | air_wavelength_from_vacuum_f32 | the forms of this language come with its own task |
| go | colour_excess_from_line_ratio_f32 | the forms of this language come with its own task |
| go | dust_extinction_coefficient_f32 | the forms of this language come with its own task |
| go | dust_extinction_magnitude_f32 | the forms of this language come with its own task |
| go | dust_extinction_ratio_f32 | the forms of this language come with its own task |
| go | flux_corrected_for_extinction_f32 | the forms of this language come with its own task |
| go | k_correction_power_law_f32 | the forms of this language come with its own task |
| go | line_width_intrinsic_f32 | the forms of this language come with its own task |
| go | line_width_km_s_f32 | the forms of this language come with its own task |
| go | log10_nu_l_nu_f32 | the forms of this language come with its own task |
| go | redshift_from_velocity_f32 | the forms of this language come with its own task |
| go | stellar_colour_excess_f32 | the forms of this language come with its own task |
| go | vacuum_wavelength_from_air_f32 | the forms of this language come with its own task |
| go | velocity_from_redshift_f32 | the forms of this language come with its own task |
| go | velocity_from_wavelength_f32 | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | air_refractivity_f32 | the forms of this language come with its own task |
| java | air_wavelength_from_vacuum_f32 | the forms of this language come with its own task |
| java | colour_excess_from_line_ratio_f32 | the forms of this language come with its own task |
| java | dust_extinction_coefficient_f32 | the forms of this language come with its own task |
| java | dust_extinction_magnitude_f32 | the forms of this language come with its own task |
| java | dust_extinction_ratio_f32 | the forms of this language come with its own task |
| java | flux_corrected_for_extinction_f32 | the forms of this language come with its own task |
| java | k_correction_power_law_f32 | the forms of this language come with its own task |
| java | line_width_intrinsic_f32 | the forms of this language come with its own task |
| java | line_width_km_s_f32 | the forms of this language come with its own task |
| java | log10_nu_l_nu_f32 | the forms of this language come with its own task |
| java | redshift_from_velocity_f32 | the forms of this language come with its own task |
| java | stellar_colour_excess_f32 | the forms of this language come with its own task |
| java | vacuum_wavelength_from_air_f32 | the forms of this language come with its own task |
| java | velocity_from_redshift_f32 | the forms of this language come with its own task |
| java | velocity_from_wavelength_f32 | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | air_refractivity_f32 | the forms of this language come with its own task |
| matlab | air_wavelength_from_vacuum_f32 | the forms of this language come with its own task |
| matlab | colour_excess_from_line_ratio_f32 | the forms of this language come with its own task |
| matlab | dust_extinction_coefficient_f32 | the forms of this language come with its own task |
| matlab | dust_extinction_magnitude_f32 | the forms of this language come with its own task |
| matlab | dust_extinction_ratio_f32 | the forms of this language come with its own task |
| matlab | flux_corrected_for_extinction_f32 | the forms of this language come with its own task |
| matlab | k_correction_power_law_f32 | the forms of this language come with its own task |
| matlab | line_width_intrinsic_f32 | the forms of this language come with its own task |
| matlab | line_width_km_s_f32 | the forms of this language come with its own task |
| matlab | log10_nu_l_nu_f32 | the forms of this language come with its own task |
| matlab | redshift_from_velocity_f32 | the forms of this language come with its own task |
| matlab | stellar_colour_excess_f32 | the forms of this language come with its own task |
| matlab | vacuum_wavelength_from_air_f32 | the forms of this language come with its own task |
| matlab | velocity_from_redshift_f32 | the forms of this language come with its own task |
| matlab | velocity_from_wavelength_f32 | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | air_refractivity_f32 | the forms of this language come with its own task |
| perl | air_wavelength_from_vacuum_f32 | the forms of this language come with its own task |
| perl | colour_excess_from_line_ratio_f32 | the forms of this language come with its own task |
| perl | dust_extinction_coefficient_f32 | the forms of this language come with its own task |
| perl | dust_extinction_magnitude_f32 | the forms of this language come with its own task |
| perl | dust_extinction_ratio_f32 | the forms of this language come with its own task |
| perl | flux_corrected_for_extinction_f32 | the forms of this language come with its own task |
| perl | k_correction_power_law_f32 | the forms of this language come with its own task |
| perl | line_width_intrinsic_f32 | the forms of this language come with its own task |
| perl | line_width_km_s_f32 | the forms of this language come with its own task |
| perl | log10_nu_l_nu_f32 | the forms of this language come with its own task |
| perl | redshift_from_velocity_f32 | the forms of this language come with its own task |
| perl | stellar_colour_excess_f32 | the forms of this language come with its own task |
| perl | vacuum_wavelength_from_air_f32 | the forms of this language come with its own task |
| perl | velocity_from_redshift_f32 | the forms of this language come with its own task |
| perl | velocity_from_wavelength_f32 | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | air_refractivity_f32 | the forms of this language come with its own task |
| r | air_wavelength_from_vacuum_f32 | the forms of this language come with its own task |
| r | colour_excess_from_line_ratio_f32 | the forms of this language come with its own task |
| r | dust_extinction_coefficient_f32 | the forms of this language come with its own task |
| r | dust_extinction_magnitude_f32 | the forms of this language come with its own task |
| r | dust_extinction_ratio_f32 | the forms of this language come with its own task |
| r | flux_corrected_for_extinction_f32 | the forms of this language come with its own task |
| r | k_correction_power_law_f32 | the forms of this language come with its own task |
| r | line_width_intrinsic_f32 | the forms of this language come with its own task |
| r | line_width_km_s_f32 | the forms of this language come with its own task |
| r | log10_nu_l_nu_f32 | the forms of this language come with its own task |
| r | redshift_from_velocity_f32 | the forms of this language come with its own task |
| r | stellar_colour_excess_f32 | the forms of this language come with its own task |
| r | vacuum_wavelength_from_air_f32 | the forms of this language come with its own task |
| r | velocity_from_redshift_f32 | the forms of this language come with its own task |
| r | velocity_from_wavelength_f32 | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | air_refractivity_f32 | the forms of this language come with its own task |
| wasm | air_wavelength_from_vacuum_f32 | the forms of this language come with its own task |
| wasm | colour_excess_from_line_ratio_f32 | the forms of this language come with its own task |
| wasm | dust_extinction_coefficient_f32 | the forms of this language come with its own task |
| wasm | dust_extinction_magnitude_f32 | the forms of this language come with its own task |
| wasm | dust_extinction_ratio_f32 | the forms of this language come with its own task |
| wasm | flux_corrected_for_extinction_f32 | the forms of this language come with its own task |
| wasm | k_correction_power_law_f32 | the forms of this language come with its own task |
| wasm | line_width_intrinsic_f32 | the forms of this language come with its own task |
| wasm | line_width_km_s_f32 | the forms of this language come with its own task |
| wasm | log10_nu_l_nu_f32 | the forms of this language come with its own task |
| wasm | redshift_from_velocity_f32 | the forms of this language come with its own task |
| wasm | stellar_colour_excess_f32 | the forms of this language come with its own task |
| wasm | vacuum_wavelength_from_air_f32 | the forms of this language come with its own task |
| wasm | velocity_from_redshift_f32 | the forms of this language come with its own task |
| wasm | velocity_from_wavelength_f32 | the forms of this language come with its own task |
