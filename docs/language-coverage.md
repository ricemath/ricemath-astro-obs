# Language coverage

Each language folder of this library should have each function of the C header. Some functions are
not there yet, and a few cannot be there. This page lists the functions that a language will not
have, with the technical reason. The functions that are only not written yet are in
`tools/language_gaps/LANGUAGE.txt`, one file for each language; other tasks write them.

| language | function | reason |
| --- | --- | --- |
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
