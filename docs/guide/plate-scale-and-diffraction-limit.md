# Compute telescope plate scale, field angles and diffraction limits

Compute telescope plate scale in radians per length unit, the angular size or field of view of a pixel or detector in radians, and the diffraction limit (Airy disk first dark ring, angular resolution of a circular aperture) in radians.
The relations are scale = 1 / f, size angle = 2 atan(size / (2 f)), field angle = atan2(offset, f) in a flat (gnomonic) focal plane, and asin(1.2196698912665045 λ / D) for the Airy pattern.

## Compute pixel scale and the diffraction limit

These are illustrative inputs, not data for a particular telescope. In a Cargo project using this crate, run this example:

```rust
use ricemath_astro_obs::{angular_size, diffraction_limit, focal_plane_angle};
use ricemath_astro_obs::{focal_plane_offset, plate_scale, size_from_angle};
let focal_length = 8.0_f64; // metres
let pixel = 15e-6; // metres
let scale = plate_scale(focal_length)?; // radians per metre
let pixel_angle = angular_size(pixel, focal_length)?; // radians
let recovered_size = size_from_angle(pixel_angle, focal_length)?;
let field = focal_plane_angle(0.02, focal_length)?; // offset in metres
let offset = focal_plane_offset(field, focal_length)?;
let limit = diffraction_limit(550e-9, 1.0)?; // wavelength and aperture in metres
println!("scale={scale} rad/m, pixel={pixel_angle} rad, limit={limit} rad");
assert!((recovered_size - pixel).abs() < 1e-18 && (offset - 0.02).abs() < 1e-15);
assert!(limit > 0.0);
Ok::<(), ricemath_astro_obs::Error>(())
```

## Inputs

All inputs must be finite.

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `focal_length` | length | > 0 | `InvalidInput` |
| `size` | same length | ≥ 0 | `InvalidInput` |
| `offset` | same length | Either sign | `InvalidInput` |
| `angle`, `size_from_angle` | rad | [0, π) | `InvalidInput` |
| `angle`, `focal_plane_offset` | rad | magnitude < π/2 | `InvalidInput` |
| `wavelength`, `aperture` | one length unit | > 0 | `InvalidInput` |

## Errors

Propagate errors with `?`, or match the non-exhaustive root `Error` with a fallback arm.
Correct the named input for `InvalidInput { name, reason }`. `NoValue { reason }` means a result that is not finite, or an Airy sine above one in `diffraction_limit`.

## Accuracy

[Validation report](../validation-report.json): worst `abs(result − oracle) / (eps × condition scale)` on committed fixtures. `eps` is machine epsilon; the condition scale accounts for input sensitivity. These are measured values, not relative-error guarantees; each fixture has its own bound.

| Function | f64 worst | f32 worst |
|---|---|---|
| `plate_scale` | 0.000e+00 | 1.992e-01 |
| `angular_size` | 0.000e+00 | 2.634e-01 |
| `size_from_angle` | 2.939e-01 | 1.248e-01 |
| `focal_plane_angle` | 0.000e+00 | 2.263e-01 |
| `focal_plane_offset` | 2.939e-01 | 8.131e-02 |
| `diffraction_limit` | 2.542e-01 | 2.073e-01 |

## Pitfalls

Results are in radians, not arcseconds.
Use one length unit for focal length, size and offset, and one for wavelength and aperture.
`angular_size` is the full angle of a length centred on the axis; `focal_plane_angle` is measured from the axis to one point.
`diffraction_limit` returns an angular radius, not a diameter.
The fixtures leave out diffraction cases whose Airy sine is within 1e-6 of one.

## Related

[Compute CCD signal-to-noise ratio](ccd-signal-to-noise-and-exposure-time.md) · [Guide index](index.md).
See the [plate-scale spec](../../spec/platescale.yaml) and [function rustdoc source](../../src/platescale.rs).
