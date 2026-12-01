# Convert AB and ST magnitudes to flux density

Convert an AB magnitude (Oke and Gunn, 1983) to flux density f_nu in jansky (Jy), an ST magnitude to flux density f_lambda in erg s^-1 cm^-2 Å^-1, and convert between f_nu and f_lambda at a wavelength in angstrom.
The definitions are m_AB = 8.90 − 2.5 log10(f_nu / Jy) and m_ST = −2.5 log10(f_lambda) − 21.10.

## Convert an AB magnitude to Jy and to f_lambda

These are illustrative inputs, not calibration data. In a Cargo project using this crate, run this example:

```rust
use ricemath_astro_obs::{ab_magnitude, flux_density_from_ab, flux_density_from_st};
use ricemath_astro_obs::{flux_lambda_from_nu, flux_nu_from_lambda, st_magnitude};
let ab = 20.0_f64; // AB magnitude
let wavelength = 5500.0; // angstrom
let f_nu = flux_density_from_ab(ab)?; // Jy
let f_lambda = flux_lambda_from_nu(f_nu, wavelength)?; // erg s^-1 cm^-2 A^-1
let st = st_magnitude(f_lambda)?;
let recovered_lambda = flux_density_from_st(st)?;
let recovered_nu = flux_nu_from_lambda(recovered_lambda, wavelength)?;
let recovered_ab = ab_magnitude(recovered_nu)?;
println!("f_nu={f_nu} Jy, f_lambda={f_lambda}, ST={st} mag");
assert!((recovered_ab - ab).abs() < 1e-10);
Ok::<(), ricemath_astro_obs::Error>(())
```

## Inputs

All inputs must be finite.

| Name | Unit | Valid range | Outside range |
|---|---|---|---|
| `flux_density`, `ab_magnitude` | Jy | > 0 | `InvalidInput` |
| `flux_density`, `st_magnitude` | erg s^-1 cm^-2 Å^-1 | > 0 | `InvalidInput` |
| `magnitude`, flux-density inverses | mag | Any finite value | `InvalidInput` |
| `flux_density`, `flux_nu_from_lambda` | erg s^-1 cm^-2 Å^-1 | Either sign, finite | `InvalidInput` |
| `flux_density`, `flux_lambda_from_nu` | Jy | Either sign, finite | `InvalidInput` |
| `wavelength` | Å | > 0 | `InvalidInput` |

## Errors

Propagate errors with `?`, or match the non-exhaustive root `Error` with a fallback arm.
Correct the named input for `InvalidInput { name, reason }`. `NoValue { reason }` means the result is not finite, for example a very bright magnitude that overflows the type. A very faint magnitude can underflow to zero.

## Accuracy

[Validation report](../validation-report.json): worst `abs(result − oracle) / (eps × condition scale)` on committed fixtures. `eps` is machine epsilon; the condition scale accounts for input sensitivity. These are measured values, not relative-error guarantees; each fixture has its own bound.

| Function | f64 worst | f32 worst |
|---|---|---|
| `ab_magnitude` | 1.664e+00 | 1.400e+00 |
| `flux_density_from_ab` | 6.769e+00 | 2.326e+00 |
| `st_magnitude` | 1.046e+01 | 9.144e+00 |
| `flux_density_from_st` | 5.130e+00 | 5.090e+00 |
| `flux_nu_from_lambda` | 1.719e-01 | 1.401e-01 |
| `flux_lambda_from_nu` | 2.294e-01 | 9.602e-02 |

## Pitfalls

The wavelength is in angstrom, not nanometres, and f_lambda is per angstrom.
f_nu is in jansky here, not in erg s^-1 cm^-2 Hz^-1.
A zero or negative measured flux can be converted between f_nu and f_lambda, but has no AB or ST magnitude.

## Related

[Convert magnitudes and flux ratios](magnitudes-flux-ratios-and-distances.md) · [Guide index](index.md).
See the [flux-density spec](../../spec/fluxdensity.yaml) and [function rustdoc source](../../src/fluxdensity.rs).
