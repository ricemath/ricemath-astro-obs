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
