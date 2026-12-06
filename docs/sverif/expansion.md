# Expansion after release 0.1: candidates

Docs only. No code, no fixture value. Sources read: `PLAN.md` ("Scope of release 0.1", the list "Later, not
in 0.1"), `PROVENANCE.md`, `spec/` and the `pub use` lines of `src/lib.rs`. Every upstream source is
marked `read: none` in `PROVENANCE.md`. SKIPPED: download of astropy at the pinned version (no network
used; the astropy function names below come from the plan row ASTRO-5 and the owner's list, not from
a reading of the package). Oracle routes: O = mpmath at 60 digits, X = numpy or scipy coarse check,
P = properties (as in `spec/`). Sizes count rows of size m (a Rust function with spec, oracle and
fixtures is 1 to 2 rows; each done-bar binding C, wasm, Go, ctypes and pyo3 adds work on top).

Note: `src/` already holds functions that `src/lib.rs` does not yet re-export (for example
`magnitude_total`, `surface_brightness`, `apparent_magnitude`, `magnitude_error_from_snr`, the `_ccd`
forms, the shell refraction and the Rayleigh and power-law optical depth). They are not candidates.

## Candidates

| # | Kind | Name and Rust sketch | Why a user wants it (source) | Source and licence | Oracle | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `snr_from_magnitude_error<T: Float>(sigma_mag: T) -> Result<T, Error>` | Catalogs give a magnitude error, not the signal to noise (frequent use; inverse of `magnitude_error_from_snr`) | Textbook relation `sigma = 2.5 log10(1 + 1/snr)`; no licence issue | O, P (round trip) | 1 row | none |
| 2 | Convenience | `pixel_scale<T: Float>(pixel_size: T, focal_length: T) -> Result<T, Error>` | Users have the pixel pitch, want angle per pixel (frequent use; `plate_scale` times pixel size) | Gnomonic relations of `platescale` | O, P | 1 row | none |
| 3 | Convenience | `zenith_distance_from_airmass<T: Float>(airmass: T, radius_ratio: T) -> Result<T, Error>` | Planning tools give an airmass limit and ask for the zenith distance (frequent use; exact inverse of `airmass_spherical`) | Textbook geometry; quadratic in `cos z` | O, P | 1 row | none |
| 4 | Convenience | `airmass_from_altitude<T: Float>(altitude: T, radius_ratio: T) -> Result<T, Error>` | Observers hold altitude, not zenith distance (frequent use; `z = pi/2 - h` with the stable form near the horizon) | Textbook | O, P | 1 row | none |
| 5 | Convenience | `flux_density_jy_from_magnitude<T: Float>(magnitude: T, zero_point_jy: T) -> Result<T, Error>` | Vega-based bands give a Jy zero point, not AB (inputs users have: the caller's zero point, as `count_rate`) | Textbook; zero point is the caller's data | O, P | 1 row | none |
| 6 | Convenience | `observed_magnitude_slice<T: Float>(magnitudes: &[T], coefficient: T, airmass: &[T], out: &mut [T]) -> Result<(), Error>` | Batch form for reduction of a night of frames; no allocation (batch form) | Own code over `observed_magnitude` | P | 1 row | check on the no-allocation rule; slice length rule |
| 7 | Convenience | `plate_scale_arcsec_per_mm<T: Float>(focal_length_mm: T) -> Result<T, Error>` | The common unit of telescope specifications (other common unit) | `206264.806...` from mpmath; no licence issue | O, P | 1 row | none |
| 8 | Sibling | Empirical airmass: `airmass_kasten_young`, `airmass_young_irvine`, `airmass_pickering`, `airmass_hardie`, `airmass_rozenberg` | PLAN.md: "coefficients from papers not read". Still holds: nothing was read since. A user compares models of the horizon (astropy `Observer.airmass` style) | Papers, cite only; astropy BSD-3 (as published) for cross-check. Coefficients need an owner check of the paper terms | O (formula as the paper writes it), X, P | 3 to 5 rows (1 per model pair) | a session that reads each paper and adds it to `PROVENANCE.md` first |
| 9 | Sibling | `refractivity_of_air_edlen`, `refractivity_of_air_ciddor` -> `Result<T, Error>` (wavelength, pressure, temperature, humidity) | PLAN.md: "papers not read; data". Still holds. Feeds `refraction_from_apparent` an index | Papers (Edlen 1966; Ciddor 1996), cite only; the constants are data with their own terms (owner check) | O, P | 2 to 3 rows | papers read; constants checked |
| 10 | Sibling | `zero_point_vega<T: Float>(band: Band) -> Result<T, Error>` and filter tables | PLAN.md: "Vega zero points and filter tables need a spectrum or zero-point table (data)". Still holds | Published tables; terms differ per table (owner check). Needs an enum `Band` (a new type; C5 allows scalars only) | X (table) | 2 rows | owner decision on data and on a new type |
| 11 | Sibling | `ccd_snr_with_gain`, `exposure_time_with_gain` (gain, digitization, sky-estimate terms) | PLAN.md: "the CCD equation without gain and sky-estimate terms". Still holds: the `_ccd` forms in `src/` cover read noise and dark only | Howell, Handbook of CCD Astronomy (cite only, not read) | O, S, P | 2 rows | the book read, then `PROVENANCE.md` updated |
| 12 | Sibling | `dawes_limit<T: Float>(aperture: T) -> Result<T, Error>` and `seeing_fwhm_at_airmass<T: Float>(fwhm: T, airmass: T) -> Result<T, Error>` | PLAN.md: "seeing and Dawes' empirical limit are later". Still holds. Useful to size a plate scale (Dawes 116/D arcsec is a rule of thumb; seeing grows as `X^0.6`) | Textbook rules of thumb; no code | O, P | 1 to 2 rows | owner says whether empirical rules belong in the catalog |
| 13 | Adjacent | `moon_sky_brightness` and `twilight_sky_brightness` (Krisciunas and Schaefer 1991 type models) | A user needs a limiting magnitude for a night; this crate gives the CCD equation but no sky term | Paper, cite only | O, P | 2 to 3 rows | paper read; owner for the crate: `ricemath-sky` (needs Moon position) |
| 14 | Adjacent | `atmospheric_dispersion_arcsec`, `optimal_aperture_radius` (point source in a Gaussian PSF) | Users of `differential_refraction` want the spread over a band; users of `signal_to_noise` want the aperture that maximizes it | Textbook; no licence issue | O, S, P | 2 rows | PSF integral by mpmath; owner of the crate: this one (ASTRO-5) |
| 15 | Adjacent | `color_transform_coefficients` (least-squares fit of standard-star magnitudes to the instrument) | Next step after `langley_fit` for a night of photometry | Textbook; reuses the `langley_fit` normal equations | O, S, P | 2 rows | a result struct with 3 fields (C5 change; owner) |

## Ranked list (best use to size first)

1. #1 `snr_from_magnitude_error`: draft `docs/sverif/proposed/snr_from_magnitude_error.yaml`. Decide: the name, and the limit for a tiny error (snr above `MAX`).
2. #2 `pixel_scale`: draft `docs/sverif/proposed/pixel_scale.yaml`. Decide: the unit (radians per pixel size unit, as C2) and whether #7 is wanted at all.
3. #3 `zenith_distance_from_airmass`: draft `docs/sverif/proposed/zenith_distance_from_airmass.yaml`. Decide: range of the airmass (above the horizon value `sqrt(2r+1)` is `NoValue`).
4. #4 `airmass_from_altitude`: draft `docs/sverif/proposed/airmass_from_altitude.yaml`. Decide: whether the altitude form takes both models or one function per model.
5. #5 `flux_density_jy_from_magnitude`: draft `docs/sverif/proposed/flux_density_jy_from_magnitude.yaml`. Decide: the name against the AB functions, and the check of a zero point of 0 or less.
6. #12 `dawes_limit` and seeing: no draft. Decide: empirical rules in the catalog or not.
7. #6 batch forms: no draft. Decide: the slice rule against the no-allocation rule, and the C ABI shape.
8. #14 dispersion and optimal aperture: no draft. Decide: the PSF model.
9. #8 empirical airmass: no draft. Decide: which papers, and who reads them (the best use after #1 to #5, but it needs reading first).
10. #11 CCD equation with gain: no draft. Decide: the book read and the term list.
11. #9 refractivity of air: no draft. Decide: owner check of the constants.
12. #15 color transforms: no draft. Decide: the result struct.
13. #10 Vega zero points: no draft. Decide: data terms and the `Band` type.
14. #13 sky brightness: no draft. Decide: the owning crate (`ricemath-sky`).
15. #7 arcsec per mm: no draft. Decide: fold into #2.
