# Convert magnitudes, flux ratios and distances

Convert astronomical magnitude differences to dimensionless flux ratios, compute distance modulus in mag from parsecs, and combine source magnitudes or convert surface brightness to pixel magnitude. The same API computes absolute magnitude and count rate from an instrument zero point.

## Convert a flux ratio and distance modulus

In a Cargo project using this crate, run this example with illustrative inputs:

```rust
use ricemath_astro_obs::{absolute_magnitude, distance_modulus, flux_ratio_from_magnitude};
use ricemath_astro_obs::{magnitude_from_flux_ratio, magnitude_sum};
let ratio = 100.0_f64; // flux of source 1 / flux of source 2, in matching units
let difference = magnitude_from_flux_ratio(ratio)?; // m1 - m2, mag
let recovered = flux_ratio_from_magnitude(difference)?;
let distance_pc = 100.0; // parsecs
let modulus = distance_modulus(distance_pc)?;
let absolute = absolute_magnitude(12.0, distance_pc)?; // apparent input in mag
let combined = magnitude_sum(12.0_f64, 13.0)?; // two source magnitudes
println!(
    "difference={difference} mag, ratio={recovered}, modulus={modulus} mag, absolute={absolute} mag, combined={combined} mag"
);
assert!((recovered - ratio).abs() < 1e-12 && combined < 12.0);
Ok::<(), ricemath_astro_obs::Error>(())
```

## Inputs

All inputs must be finite.

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `ratio` | Matching-unit flux ratio | > 0 | `InvalidInput` |
| `distance_pc` | pc | > 0 | `InvalidInput` |
| Magnitudes, `magnitude_difference`, `modulus`, `zero_point` | mag | Any finite value | `InvalidInput` |
| `surface_brightness` | mag/arcsec² | Any finite value | `InvalidInput` |
| `pixel_area` | arcsec² | > 0 | `InvalidInput` |

`distance_from_modulus` reverses `distance_modulus`. `magnitude_per_pixel` combines surface brightness and pixel area. `count_rate(magnitude, zero_point)` returns counts per time unit; the zero point is the magnitude giving one count in that unit.

## Errors

Propagate errors with `?` or match the non-exhaustive root `Error` with a fallback arm.
Correct the named input for `InvalidInput { name, reason }`. `NoValue { reason }` means a non-finite result, including an overflowing exponential; report an unavailable conversion or use inputs within the type's representable range. Underflow may return zero, including for flux ratios, distances and count rates.

## Accuracy

[Validation report](../validation-report.json): worst `abs(result − oracle) / (eps × condition scale)` on committed fixtures. `eps` is machine epsilon; the condition scale accounts for input sensitivity. These are measured values, not relative-error guarantees; each fixture has its own bound.

| Function | f64 worst | f32 worst |
|---|---|---|
| `magnitude_from_flux_ratio` | 0.000e+00 | 2.314e-01 |
| `flux_ratio_from_magnitude` | 7.700e-01 | 2.227e-01 |
| `magnitude_sum` | 9.885e-01 | 5.652e-01 |
| `distance_modulus` | 6.014e-01 | 8.000e-01 |
| `distance_from_modulus` | 9.269e-01 | 3.035e-01 |
| `absolute_magnitude` | 5.348e-01 | 1.792e-01 |
| `magnitude_per_pixel` | 0.000e+00 | 1.194e-01 |
| `count_rate` | 1.155e+00 | 1.140e-01 |

## Pitfalls

A brighter source has a smaller magnitude; a flux ratio greater than one gives a negative magnitude difference.
Add fluxes with `magnitude_sum`, rather than adding magnitudes. Its stable logarithmic form avoids overflowing the direct flux sum for very bright sources, including the [plan’s](../../PLAN.md) −300 and −290 mag case in `f32`.
Use parsecs for distance. Surface brightness and pixel area must use the same solid-angle unit; count rates use the time unit of the zero point.
`f32` has a narrower exponent range than `f64`; extreme magnitude conversions can underflow or overflow earlier.

## Related

[Correct extinction before finding absolute magnitude](extinction-and-langley-fit.md) · [Compute airmass](airmass-from-zenith-distance.md).
For AB/ST magnitudes and flux densities see [the flux-density functions](../../src/fluxdensity.rs). See the [magnitude spec](../../spec/magnitude.yaml).
