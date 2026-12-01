# Compute zenith distance, parallactic angle and hour angle

Compute the zenith distance (zenith angle, 90° minus altitude) and the parallactic angle of an object in radians from hour angle, declination and observer latitude, or the hour angle in radians at which it reaches a chosen zenith distance.
The crate uses haversine forms of the spherical-astronomy relations.

## Find the zenith distance and when it is reached

These are illustrative inputs, not a particular object or site. In a Cargo project using this crate, run this example:

```rust
use ricemath_astro_obs::{hour_angle_at_zenith_distance, parallactic_angle, zenith_distance};
let hour_angle = 0.5_f64; // radians, positive to the west
let declination = 0.3; // radians, positive north
let latitude = 0.7; // radians, positive north
let zenith = zenith_distance(hour_angle, declination, latitude)?;
let angle = parallactic_angle(hour_angle, declination, latitude)?;
let crossing = hour_angle_at_zenith_distance(zenith, declination, latitude)?;
println!("zenith={zenith} rad, parallactic={angle} rad, hour angle={crossing} rad");
assert!((crossing - hour_angle).abs() < 1e-12 && angle > 0.0);
Ok::<(), ricemath_astro_obs::Error>(())
```

## Inputs

All inputs must be finite. Bounds use the selected float type's rounded constants.

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `hour_angle` | rad, west positive | Any finite value | `InvalidInput` |
| `declination`, `latitude` | rad, north positive | [−π/2, π/2] | `InvalidInput` |
| `zenith` | rad | [0, π] | `InvalidInput` |

`zenith_distance` returns a value in [0, π]. `parallactic_angle` returns a value in (−π, π], from the north celestial pole toward the zenith, positive west of the meridian.
`hour_angle_at_zenith_distance` returns a value in [0, π]; the crossings are at +h and −h.

## Errors

Propagate errors with `?`, or match the non-exhaustive root `Error` with a fallback arm.
Correct the named input for `InvalidInput { name, reason }`. `NoValue { reason }` means the object never reaches the zenith distance (or is always beyond it), the parallactic angle has no direction (object at the zenith or at a pole), or the result is not finite.

## Accuracy

[Validation report](../validation-report.json): worst `abs(result − oracle) / (eps × condition scale)` on committed fixtures. `eps` is machine epsilon; the condition scale accounts for input sensitivity. These are measured values, not relative-error guarantees; each fixture has its own bound.

| Function | f64 worst | f32 worst |
|---|---|---|
| `zenith_distance` | 2.056e+00 | 1.290e+00 |
| `parallactic_angle` | 7.085e-01 | 3.691e-01 |
| `hour_angle_at_zenith_distance` | 3.947e-01 | 9.890e-01 |

## Pitfalls

Convert hours of hour angle and degrees to radians first.
Zenith distance is not altitude, and the parallactic angle is not azimuth.
An object below the horizon has a zenith distance outside the domain of the airmass functions.
The fixtures leave out cases near a `NoValue` edge and near the wrap of the parallactic angle at π.

## Related

[Compute airmass from zenith distance](airmass-from-zenith-distance.md) · [Guide index](index.md).
See the [horizon spec](../../spec/horizon.yaml) and [function rustdoc source](../../src/horizon.rs).
