# Observational astronomy calculations in Rust: how-to guide index

Find the page for computing airmass, atmospheric refraction, extinction, magnitudes, flux density, CCD signal-to-noise ratio, telescope plate scale or zenith distance with the `ricemath-astro-obs` crate. The [README](../../README.md) has the function index with units.

## Atmosphere

- [Compute airmass from zenith distance](airmass-from-zenith-distance.md): plane-parallel, spherical shell and Chapman exponential models.
- [Compute Snell refraction](refraction-from-refractive-index.md): refraction and differential refraction from a refractive index, in radians.
- [Correct atmospheric extinction and fit a Langley line](extinction-and-langley-fit.md): Bouguer's law, optical depth and the Langley fit.

## Photometry

- [Convert magnitudes, flux ratios and distances](magnitudes-flux-ratios-and-distances.md): flux ratios, distance modulus, surface brightness and count rates.
- [Convert AB and ST magnitudes to flux density](ab-st-magnitudes-and-flux-density.md): AB and ST systems and f_nu / f_lambda conversion.

## Detector and telescope

- [Compute CCD signal-to-noise ratio and exposure time](ccd-signal-to-noise-and-exposure-time.md): the CCD equation and its two inverses.
- [Compute telescope plate scale, field angles and diffraction limits](plate-scale-and-diffraction-limit.md): focal-plane geometry and the Airy first dark ring.

## Observer geometry

- [Compute zenith distance, parallactic angle and hour angle](zenith-distance-and-parallactic-angle.md): where an object is relative to the zenith and when it reaches a zenith distance.

## Numbers with an uncertainty

- [Use numbers with an uncertainty](numbers-with-an-uncertainty.md): when to use them, what `std_dev` means, warnings, unavailable outputs and correlated inputs.

## Which function do I need?

| Question or synonym | Function | Page |
|---|---|---|
| Airmass, air mass, secant z | `airmass_plane_parallel`, `airmass_spherical` | [Airmass](airmass-from-zenith-distance.md) |
| Airmass near the horizon, Chapman function | `airmass_exponential` | [Airmass](airmass-from-zenith-distance.md) |
| Atmospheric refraction, Snell's law | `refraction_from_apparent`, `refraction_from_true` | [Refraction](refraction-from-refractive-index.md) |
| Differential refraction, atmospheric dispersion | `differential_refraction` | [Refraction](refraction-from-refractive-index.md) |
| Bouguer's law, magnitude above the atmosphere | `extra_atmospheric_magnitude` | [Extinction](extinction-and-langley-fit.md) |
| Langley plot, extinction coefficient fit | `langley_fit` | [Extinction](extinction-and-langley-fit.md) |
| Pogson magnitude difference, brightness ratio | `magnitude_from_flux_ratio` | [Magnitudes](magnitudes-flux-ratios-and-distances.md) |
| Combined magnitude of two stars | `magnitude_sum` | [Magnitudes](magnitudes-flux-ratios-and-distances.md) |
| Distance modulus, absolute magnitude, parsecs | `distance_modulus`, `absolute_magnitude` | [Magnitudes](magnitudes-flux-ratios-and-distances.md) |
| Zero point, counts per second | `count_rate` | [Magnitudes](magnitudes-flux-ratios-and-distances.md) |
| AB magnitude to jansky (Jy) | `flux_density_from_ab`, `ab_magnitude` | [Flux density](ab-st-magnitudes-and-flux-density.md) |
| ST magnitude, f_lambda to f_nu | `st_magnitude`, `flux_nu_from_lambda` | [Flux density](ab-st-magnitudes-and-flux-density.md) |
| SNR, S/N, CCD equation | `signal_to_noise` | [CCD SNR](ccd-signal-to-noise-and-exposure-time.md) |
| Exposure time calculator | `exposure_time` | [CCD SNR](ccd-signal-to-noise-and-exposure-time.md) |
| Faintest source, limiting count rate | `limiting_source_rate` | [CCD SNR](ccd-signal-to-noise-and-exposure-time.md) |
| Plate scale, pixel scale, field of view | `plate_scale`, `angular_size` | [Plate scale](plate-scale-and-diffraction-limit.md) |
| Angular resolution, Airy disk | `diffraction_limit` | [Plate scale](plate-scale-and-diffraction-limit.md) |
| Zenith angle, altitude of an object | `zenith_distance` | [Observer geometry](zenith-distance-and-parallactic-angle.md) |
| Parallactic angle, slit orientation | `parallactic_angle` | [Observer geometry](zenith-distance-and-parallactic-angle.md) |
| When does an object reach an airmass limit or altitude? | `hour_angle_at_zenith_distance` | [Observer geometry](zenith-distance-and-parallactic-angle.md) |

## Pages still to write

None: every task group listed in the README has a page.
