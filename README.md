# ricemath-astro-obs

Observational astronomy in Rust for `f32` and `f64`: the airmass of plane-parallel, homogeneous and
exponential spherical atmospheres; the refraction of a plane-parallel atmosphere from its refractive
index and the differential refraction of two wavelengths; extinction (Bouguer's law, optical depth, the
Langley fit); magnitudes, the distance modulus and surface brightness; the AB and ST systems and the
`f_nu` / `f_lambda` conversion; the CCD signal-to-noise equation with the exposure time and the limiting
source rate; plate scale, field angles and the diffraction limit; and the zenith distance, the
parallactic angle and the hour angle of a given zenith distance. `no_std`, no allocation, no unsafe
code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All 39 functions of release 0.1.0 are implemented and validated. The owner does the first publish.
Nothing is on crates.io yet; the crate keeps `publish = false`.

Every function is checked against an mpmath oracle at 60 digits and a second, independent mpmath route
(another formula, a quadrature of another integral, the root of the inverse relation, or the vector
geometry of the sphere), against numpy or scipy in float64, and by properties (inverse pairs, limits,
symmetries). Each tolerance is a small multiple of the rounding unit times the condition scale of the
row; the textbook forms fail it where their cancellation is larger than the condition of the problem
(the spherical chord near the zenith, `asin(n sin z) - z` for the index of air, the `acos` form of the
zenith distance near the zenith; `PLAN.md` lists the cases). There is no comparison with another
astronomy package yet.

```rust
use ricemath_astro_obs::{airmass_plane_parallel, airmass_spherical};

let z = 1.2_f64; // zenith distance in radians
let flat = airmass_plane_parallel(z).unwrap(); // 2.7597...
let round = airmass_spherical(z, 6371.0 / 8.4).unwrap(); // a little less
assert!(round < flat);
```

Two equal stars combine to a brighter magnitude:

```rust
use ricemath_astro_obs::magnitude_sum;

let combined = magnitude_sum(10.0_f64, 10.0).unwrap();
assert!((combined - 9.247425010840047).abs() < 1e-12);
```

Angles are in radians. The spherical airmass takes the ratio of the planet radius to the height of the
atmosphere; the other units are in `PLAN.md` (design point C2) and in each module doc.

## Functions

All inputs must be finite. Angles are radians; bounds use the chosen type's rounded constants.
Descriptions and ranges are short forms of `summary` and `range_note` in `spec/`.
The last two columns are the largest measured route O errors from
[the validation report](docs/validation-report.json), in units of `eps * scale`:
`abs(result - oracle) / (eps * scale)`. These are condition-scaled errors, not relative errors
or fractions of the tolerance; each fixture allows `k` such units. Zero-scale rows must match exactly.
Measurements cover the committed fixtures, not every input in the stated range.

| Function | What it gives | Stated range (short form) | f64 error | f32 error |
|---|---|---|---:|---:|
| `airmass_plane_parallel` | Plane-parallel airmass | 0 <= zenith < pi/2 | 9.851e-1 | 5.098e-1 |
| `airmass_spherical` | Homogeneous spherical airmass | 0 <= zenith <= pi/2; 0 < radius_ratio <= MAX/4 | 1.000e0 | 1.016e0 |
| `airmass_exponential` | Exponential spherical airmass (Chapman integral) | 0 <= zenith <= pi/2; 0 < radius_ratio <= MAX/4 | 4.829e0 | 2.667e0 |
| `observed_magnitude` | Observed magnitude (Bouguer law) | Finite magnitude, coefficient; airmass >= 0 | 2.920e-1 | 1.927e-1 |
| `extra_atmospheric_magnitude` | Extra-atmospheric magnitude | Finite magnitude, coefficient; airmass >= 0 | 1.389e-1 | 1.628e-1 |
| `transmission` | Atmospheric transmission | Optical depth, airmass >= 0 | 2.181e-1 | 1.521e-1 |
| `extinction_from_optical_depth` | Extinction coefficient from optical depth | Finite optical depth | 0.000e0 | 4.766e-1 |
| `optical_depth_from_extinction` | Optical depth from extinction coefficient | Finite coefficient | 5.429e-1 | 1.229e-1 |
| `langley_fit` | Langley line fit | Equal finite slices, >= 2 points; distinct airmass values | 1.923e-1 | 2.174e-1 |
| `ab_magnitude` | AB magnitude from f_nu (Jy) | Flux density > 0 | 1.664e0 | 1.400e0 |
| `flux_density_from_ab` | f_nu (Jy) from AB magnitude | Finite magnitude; NoValue on overflow | 6.769e0 | 2.326e0 |
| `st_magnitude` | ST magnitude from f_lambda (erg s^-1 cm^-2 A^-1) | Flux density > 0 | 1.046e1 | 9.144e0 |
| `flux_density_from_st` | f_lambda (erg s^-1 cm^-2 A^-1) from ST magnitude | Finite magnitude; NoValue on overflow | 5.130e0 | 5.090e0 |
| `flux_nu_from_lambda` | f_nu (Jy) from f_lambda | Finite flux density; wavelength > 0; NoValue on overflow | 1.719e-1 | 1.401e-1 |
| `flux_lambda_from_nu` | f_lambda (erg s^-1 cm^-2 A^-1) from f_nu | Finite flux density; wavelength > 0; NoValue on overflow | 2.294e-1 | 9.602e-2 |
| `zenith_distance` | Zenith distance of an object | Finite hour angle; declination, latitude in [-pi/2, pi/2] | 2.056e0 | 1.290e0 |
| `parallactic_angle` | Parallactic angle of an object | Finite hour angle; declination, latitude in [-pi/2, pi/2]; NoValue at zenith or pole | 7.085e-1 | 3.691e-1 |
| `hour_angle_at_zenith_distance` | Hour angle at a given zenith distance | Zenith in [0, pi]; declination, latitude in [-pi/2, pi/2]; NoValue if unreachable | 3.947e-1 | 9.890e-1 |
| `magnitude_from_flux_ratio` | Magnitude difference from flux ratio | Ratio > 0 | 0.000e0 | 2.314e-1 |
| `flux_ratio_from_magnitude` | Flux ratio from magnitude difference | Finite magnitude difference; NoValue on overflow | 7.700e-1 | 2.227e-1 |
| `magnitude_sum` | Magnitude of two sources | Finite magnitudes | 9.885e-1 | 5.652e-1 |
| `distance_modulus` | Distance modulus | Distance > 0 pc | 6.014e-1 | 8.000e-1 |
| `distance_from_modulus` | Distance (pc) from distance modulus | Finite modulus; NoValue on overflow | 9.269e-1 | 3.035e-1 |
| `absolute_magnitude` | Absolute magnitude | Finite magnitude; distance > 0 pc | 5.348e-1 | 1.792e-1 |
| `magnitude_per_pixel` | Pixel magnitude from surface brightness | Finite surface brightness; pixel area > 0 | 0.000e0 | 1.194e-1 |
| `count_rate` | Count rate from magnitude and zero point | Finite magnitude, zero point; NoValue on overflow | 1.155e0 | 1.140e-1 |
| `plate_scale` | Plate scale per length unit | Focal length > 0 | 0.000e0 | 1.992e-1 |
| `angular_size` | Angle of a focal-plane length | Size >= 0; focal length > 0 | 0.000e0 | 2.634e-1 |
| `size_from_angle` | Focal-plane length from angle | Angle in [0, pi); focal length > 0 | 2.939e-1 | 1.248e-1 |
| `focal_plane_angle` | Field angle of a focal-plane offset | Finite offset; focal length > 0 | 0.000e0 | 2.263e-1 |
| `focal_plane_offset` | Focal-plane offset from field angle | abs(angle) < pi/2; focal length > 0 | 2.939e-1 | 8.131e-2 |
| `diffraction_limit` | Diffraction limit of a circular aperture | Wavelength, aperture > 0; NoValue if sine of angle > 1 | 2.542e-1 | 2.073e-1 |
| `refraction_from_apparent` | Plane-parallel refraction from apparent zenith | Zenith in [0, pi/2]; index >= 1; NoValue if n sin(zenith) > 1 | 2.802e-1 | 6.035e-2 |
| `refraction_from_true` | Plane-parallel refraction from true zenith | Zenith in [0, pi/2]; index >= 1 | 3.555e-1 | 2.554e-1 |
| `differential_refraction` | Differential refraction of two indices | Zenith in [0, pi/2]; both indices >= 1 | 2.655e-1 | 2.702e-1 |
| `refraction_tan_series` | Two-term tan(zenith) refraction series | Zenith in [0, pi/2); finite a, b | 3.179e-1 | 2.555e-1 |
| `signal_to_noise` | CCD signal-to-noise ratio | Source, sky, dark rates, read noise >= 0; pixels, exposure > 0; nonzero variance | 4.048e-1 | 2.280e-1 |
| `exposure_time` | Exposure time for a wanted signal-to-noise ratio | SNR, source rate, pixels > 0; sky, dark rates, read noise >= 0 | 9.593e-2 | 1.115e-1 |
| `limiting_source_rate` | Limiting source rate for a wanted signal-to-noise ratio | SNR, exposure, pixels > 0; sky, dark rates, read noise >= 0 | 1.751e-1 | 3.196e-1 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
