# Compute CCD signal-to-noise ratio and exposure time

Compute the dimensionless signal-to-noise ratio (SNR, S/N) of a CCD or CMOS measurement with the CCD equation, the exposure time that reaches a wanted SNR, or the limiting source rate in electrons per unit time.
The model is SNR = S t / sqrt(S t + n ((B + D) t + R²)): Poisson noise of source, sky and dark counts and Gaussian read noise, with no gain or digitization term and no error of the sky estimate.

## Compute SNR, exposure time and limiting source rate

These are illustrative inputs, not detector data. In a Cargo project using this crate, run this example:

```rust
use ricemath_astro_obs::{exposure_time, limiting_source_rate, signal_to_noise};
let source = 100.0_f64; // electrons per second, whole source
let sky = 20.0; // electrons per pixel per second
let dark = 0.01; // electrons per pixel per second
let read = 5.0; // electrons rms per pixel
let pixels = 25.0; // pixels in the aperture
let exposure = 60.0; // seconds
let snr = signal_to_noise(source, sky, dark, read, pixels, exposure)?;
let time = exposure_time(snr, source, sky, dark, read, pixels)?;
let faintest = limiting_source_rate(snr, exposure, sky, dark, read, pixels)?;
println!("SNR={snr}, time={time} s, source rate={faintest} e-/s");
assert!((time - exposure).abs() < 1e-9 && (faintest - source).abs() < 1e-9);
Ok::<(), ricemath_astro_obs::Error>(())
```

## Inputs

All inputs must be finite. Use one time unit for every rate and for the exposure.

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `source_rate`, `signal_to_noise` | electrons/time | ≥ 0 | `InvalidInput` |
| `source_rate`, `exposure_time` | electrons/time | > 0 | `InvalidInput` |
| `sky_rate`, `dark_rate` | electrons/pixel/time | ≥ 0 | `InvalidInput` |
| `read_noise` | electrons rms/pixel | ≥ 0 | `InvalidInput` |
| `pixels` | count, may be fractional | > 0 | `InvalidInput` |
| `exposure` | time | > 0 | `InvalidInput` |
| `snr` | ratio | > 0 | `InvalidInput` |

## Errors

Propagate errors with `?`, or match the non-exhaustive root `Error` with a fallback arm.
Correct the named input for `InvalidInput { name, reason }`. `NoValue { reason }` means zero variance (no source and no noise) or a result that is not finite.

## Accuracy

[Validation report](../validation-report.json): worst `abs(result − oracle) / (eps × condition scale)` on committed fixtures. `eps` is machine epsilon; the condition scale accounts for input sensitivity. These are measured values, not relative-error guarantees; each fixture has its own bound.

| Function | f64 worst | f32 worst |
|---|---|---|
| `signal_to_noise` | 4.048e-01 | 2.280e-01 |
| `exposure_time` | 9.593e-02 | 1.115e-01 |
| `limiting_source_rate` | 1.751e-01 | 3.196e-01 |

## Pitfalls

Sky and dark rates are per pixel; the source rate is for the whole source.
Read noise is in electrons, not electrons squared.
The argument order differs: `exposure_time` takes `snr` then `source_rate`, and `limiting_source_rate` takes `snr` then `exposure`.
Prefer `f64` for long exposures or large counts.

## Related

[Convert a magnitude to a count rate](magnitudes-flux-ratios-and-distances.md) · [Guide index](index.md).
See the [SNR spec](../../spec/snr.yaml) and [function rustdoc source](../../src/snr.rs).
