# Compute airmass from zenith distance

Compute dimensionless astronomical airmass from zenith distance in radians with the plane-parallel secant, homogeneous spherical shell, or Chapman exponential atmosphere model.
The shell uses planet radius / atmosphere height; the Chapman integral (Chapman, 1931) uses planet radius / scale height. These models omit refraction.

## Compare airmass models

These are illustrative inputs, not atmospheric calibration data. In a Cargo project using this crate, run:

```rust
use ricemath_astro_obs::{airmass_exponential, airmass_plane_parallel, airmass_spherical};
let zenith = 1.2_f64; // radians from the zenith, not altitude
let radius_ratio = 6371.0 / 8.4; // lengths in the same unit; height or scale height
let flat = airmass_plane_parallel(zenith)?;
let shell = airmass_spherical(zenith, radius_ratio)?;
let exponential = airmass_exponential(zenith, radius_ratio)?;
println!("airmass: plane={flat}, shell={shell}, exponential={exponential}");
assert!(shell < flat && exponential < flat);
Ok::<(), ricemath_astro_obs::Error>(())
```

## Inputs

All inputs must be finite. Bounds use the selected float type's rounded constants.

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `zenith`, plane-parallel | rad | [0, π/2) | `InvalidInput` |
| `zenith`, shell or exponential | rad | [0, π/2] | `InvalidInput` |
| `radius_ratio`, shell or exponential | ratio | > 0 and ≤ `T::MAX / 4` | `InvalidInput` |

## Errors

Propagate errors with `?`, as above, or match the non-exhaustive root `Error` with a fallback arm.
`InvalidInput { name, reason }` identifies the input to correct. `NoValue { reason }` means the computed result is not finite; handle it as an unavailable result.

## Accuracy

[Validation report](../validation-report.json): worst `abs(result − oracle) / (eps × condition scale)` on committed fixtures. `eps` is machine epsilon; the condition scale accounts for input sensitivity. These are measured values, not relative-error guarantees; each fixture has its own bound.

| Function | f64 worst | f32 worst |
|---|---|---|
| `airmass_plane_parallel` | 9.851e-01 | 5.098e-01 |
| `airmass_spherical` | 1.000e+00 | 1.016e+00 |
| `airmass_exponential` | 4.829e+00 | 2.667e+00 |

## Pitfalls

Use zenith distance, not elevation, and radians, not degrees. The horizon is excluded from the secant model.
At the zenith all three models return one; spherical models remain finite at the horizon.
With `f32`, π/2 rounds above the mathematical horizon. Use the type's bounds and prefer `f64` when resolving small angular changes.
The Chapman fixtures cover radius ratios 0.01 to 1e6; the accepted input domain is wider than the measured cases.

## Related

[Correct extinction with airmass](extinction-and-langley-fit.md) · [Compute Snell refraction](refraction-from-refractive-index.md).
See [airmass spec](../../spec/airmass.yaml), [Chapman spec](../../spec/chapman.yaml), and [observer geometry functions](../../src/horizon.rs).
