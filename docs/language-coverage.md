# Language coverage

Each language folder of this library should have each function of the C header. Some functions are
not there yet, and a few cannot be there. This page lists the functions that a language will not
have, with the technical reason. The functions that are only not written yet are in
`tools/language_gaps/LANGUAGE.txt`, one file for each language; other tasks write them.

| language | function | reason |
| --- | --- | --- |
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
