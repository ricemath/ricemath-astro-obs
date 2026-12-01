# Correct atmospheric extinction and fit a Langley line

Correct atmospheric extinction in magnitudes with Bouguer's law, or fit a Langley line to obtain extinction in mag/airmass and the magnitude above the atmosphere.
The relation is observed magnitude = outside magnitude + coefficient × airmass. A two-pass least-squares fit returns `LineFit { slope, intercept }`.

## Fit extinction and remove it

These synthetic points illustrate a line, not calibration observations. In a Cargo project using this crate, run:

```rust
use ricemath_astro_obs::{extra_atmospheric_magnitude, langley_fit, observed_magnitude};
use ricemath_astro_obs::{optical_depth_from_extinction, transmission};
let airmass = [1.0_f64, 2.0]; // dimensionless
let magnitudes = [12.5, 13.0]; // observed mag
let line = langley_fit(&airmass, &magnitudes)?;
let observed = observed_magnitude(line.intercept, line.slope, airmass[0])?;
let outside = extra_atmospheric_magnitude(observed, line.slope, airmass[0])?;
let tau = optical_depth_from_extinction(line.slope)?; // per unit airmass
let fraction = transmission(tau, airmass[0])?;
println!(
    "extinction={} mag/airmass, outside={outside} mag, transmission={fraction}",
    line.slope
);
assert!((outside - line.intercept).abs() < 1e-14 && fraction > 0.0 && fraction < 1.0);
Ok::<(), ricemath_astro_obs::Error>(())
```

## Inputs

All numeric inputs must be finite.

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `magnitude`, scalar functions | mag | Any finite value | `InvalidInput` |
| `coefficient` | mag/airmass | Either sign, finite | `InvalidInput` |
| `airmass`, scalar functions | ratio | ≥ 0 | `InvalidInput` |
| `optical_depth`, `transmission` | per unit airmass | ≥ 0 | `InvalidInput` |
| `optical_depth`, `extinction_from_optical_depth` | per unit airmass | Either sign, finite | `InvalidInput` |
| `airmass`, `magnitude`, `langley_fit` | ratios, mag | Equal lengths, at least 2 finite points; either sign allowed | `InvalidInput` |

`extinction_from_optical_depth` and `optical_depth_from_extinction` convert between the coefficient and optical depth per unit airmass.

## Errors

Use `?` as above, or match the non-exhaustive root `Error` with a fallback arm. Correct `InvalidInput { name, reason }` before retrying.
`NoValue { reason }` includes a fit with identical airmasses, zero computed centered variance, or non-finite arithmetic. Obtain distinct airmass samples for a degenerate fit; treat overflow as unavailable.

## Accuracy

[Validation report](../validation-report.json): worst `abs(result − oracle) / (eps × condition scale)` on committed fixtures. `eps` is machine epsilon; the condition scale accounts for input sensitivity. These are measured values, not relative-error guarantees; each fixture has its own bound.

| Function | f64 worst | f32 worst |
|---|---|---|
| `observed_magnitude` | 2.920e-01 | 1.927e-01 |
| `extra_atmospheric_magnitude` | 1.389e-01 | 1.628e-01 |
| `transmission` | 2.181e-01 | 1.521e-01 |
| `extinction_from_optical_depth` | 0.000e+00 | 4.766e-01 |
| `optical_depth_from_extinction` | 5.429e-01 | 1.229e-01 |
| `langley_fit` | 1.923e-01 | 2.174e-01 |

## Pitfalls

Extinction makes a positive-coefficient source fainter: add the correction to predict observation and subtract it to recover the outside magnitude.
Transmission takes optical depth, not a magnitude coefficient. Signed conversion inputs are accepted, but transmission requires nonnegative optical depth.
With `f32`, closely spaced airmasses can round together and make the fit degenerate. Prefer `f64` and samples spanning distinct airmasses.

## Related

[Compute the airmass input](airmass-from-zenith-distance.md) · [Convert magnitudes and flux ratios](magnitudes-flux-ratios-and-distances.md).
See the [extinction spec](../../spec/extinction.yaml) and [function rustdoc source](../../src/extinction.rs).
