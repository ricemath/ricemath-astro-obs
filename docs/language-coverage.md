# Language coverage

Each language folder of this library should have each function of the C header. Some functions are
not there yet, and a few cannot be there. This page lists the functions that a language will not
have, with the technical reason. The functions that are only not written yet are in
`tools/language_gaps/LANGUAGE.txt`, one file for each language; other tasks write them.

| language | function | reason |
| --- | --- | --- |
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
