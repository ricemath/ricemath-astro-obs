# Compute Snell refraction from refractive index

Compute atmospheric refraction and differential refraction in radians from the observer's refractive index using Snell's law for a plane-parallel atmosphere.
Refraction is true minus apparent zenith distance. Supply the index yourself; the crate does not compute air refractivity from weather.

## Recover true zenith distance

The index below illustrates the API, not a weather calibration. In a Cargo project using this crate, run:

```rust
use ricemath_astro_obs::{
    differential_refraction, refraction_from_apparent, refraction_from_true,
};
let apparent = 1.0_f64; // radians
let index = 1.000_293; // dimensionless refractive index at the observer
let correction = refraction_from_apparent(apparent, index)?;
let true_zenith = apparent + correction; // radians
let reverse = refraction_from_true(true_zenith, index)?;
let differential = differential_refraction(true_zenith, index, 1.000_293_1)?;
println!(
    "true zenith={true_zenith} rad, correction={correction} rad, differential={differential} rad"
);
assert!(correction > 0.0 && differential > 0.0);
assert!((reverse - correction).abs() < 1e-14);
Ok::<(), ricemath_astro_obs::Error>(())
```

## Inputs

All inputs must be finite. Angle bounds use the selected type's rounded constants.

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `apparent_zenith`, `true_zenith`, Snell functions | rad | [0, π/2] | `InvalidInput` |
| `index`, `index_1`, `index_2` | ratio | ≥ 1 | `InvalidInput` |
| `apparent_zenith`, `refraction_tan_series` | rad | [0, π/2) | `InvalidInput` |
| `a`, `b`, tangent series | rad | Any finite value | `InvalidInput` |

`refraction_tan_series` evaluates the caller's correlation `a tan(z) + b tan³(z)`; the crate supplies no fitted coefficients.

## Errors

Use `?` to propagate errors or match the non-exhaustive root `Error` with a fallback arm.
For `InvalidInput { name, reason }`, correct the named input. `NoValue { reason }` includes an apparent ray with `index * sin(apparent_zenith) > 1` and non-finite arithmetic; treat these as unavailable results.

## Accuracy

[Validation report](../validation-report.json): worst `abs(result − oracle) / (eps × condition scale)` on committed fixtures. `eps` is machine epsilon; the condition scale accounts for input sensitivity. These are measured values, not relative-error guarantees; each fixture has its own bound.

| Function | f64 worst | f32 worst |
|---|---|---|
| `refraction_from_apparent` | 2.802e-01 | 6.035e-02 |
| `refraction_from_true` | 3.555e-01 | 2.554e-01 |
| `differential_refraction` | 2.655e-01 | 2.702e-01 |
| `refraction_tan_series` | 3.179e-01 | 2.555e-01 |

## Pitfalls

Use radians and distinguish apparent from true zenith distance. Differential refraction is apparent zenith at index 1 minus apparent zenith at index 2; it is positive when index 2 is larger.
Refraction vanishes at the zenith and at index one. The tangent series excludes the horizon.
The fixtures exclude apparent-ray cases within 1e-6 of `n sin(z) = 1`; rounding can change whether a ray exists there.
With `f32`, nearby indices may round to the same value. Prefer `f64` for small index differences; no computation can recover differences lost at input.

## Related

[Compute airmass](airmass-from-zenith-distance.md) · [Correct atmospheric extinction](extinction-and-langley-fit.md).
See the [refraction spec](../../spec/refraction.yaml) and [function rustdoc source](../../src/refraction.rs).
