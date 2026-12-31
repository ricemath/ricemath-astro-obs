# Worked examples

These examples show common observing tasks with the Rust crate and Python package.

## Estimate the air and extinction

An object is 1.2 radians from the zenith. The atmosphere has a planet radius to shell height ratio of 758, and extinction is 0.2 magnitudes per airmass.

```rust
use ricemath_astro_obs::{airmass_spherical, observed_magnitude};

fn main() -> Result<(), ricemath_astro_obs::Error> {
    let airmass = airmass_spherical(1.2_f64, 758.0)?;
    let observed = observed_magnitude(12.0, 0.2, airmass)?;
    println!("airmass={airmass:.4}, observed={observed:.4} mag");
    Ok(())
}
```

```python
import pyrmathastroobs as astro

airmass = astro.airmass_spherical(1.2, 758.0)
observed = astro.observed_magnitude(12.0, 0.2, airmass)
print(f"airmass={airmass:.4f}, observed={observed:.4f} mag")
```

Printed result:

```text
airmass=2.7478, observed=12.5496 mag
```

The estimate gives the observed brightness after the light crosses the atmosphere.

## Convert a star's magnitude to flux

A star with AB magnitude 20 is measured at 5500 angstroms. Convert its flux density to wavelength units, then recover the magnitude.

```rust
use ricemath_astro_obs::{ab_magnitude, flux_density_from_ab, flux_lambda_from_nu};
use ricemath_astro_obs::{flux_nu_from_lambda, flux_density_from_st};

fn main() -> Result<(), ricemath_astro_obs::Error> {
    let f_nu = flux_density_from_ab(20.0_f64)?;
    let f_lambda = flux_lambda_from_nu(f_nu, 5500.0)?;
    let recovered = ab_magnitude(flux_nu_from_lambda(f_lambda, 5500.0)?)?;
    let st = ricemath_astro_obs::st_magnitude(f_lambda)?;
    let st_flux = flux_density_from_st(st)?;
    println!("f_nu={f_nu:.6} Jy, recovered AB={recovered:.4} mag, ST flux={st_flux:.6e} erg s^-1 cm^-2 A^-1");
    Ok(())
}
```

```python
import pyrmathastroobs as astro

f_nu = astro.flux_density_from_ab(20.0)
f_lambda = astro.flux_lambda_from_nu(f_nu, 5500.0)
recovered = astro.ab_magnitude(astro.flux_nu_from_lambda(f_lambda, 5500.0))
st = astro.st_magnitude(f_lambda)
st_flux = astro.flux_density_from_st(st)
print(f"f_nu={f_nu:.6f} Jy, recovered AB={recovered:.4f} mag, ST flux={st_flux:.6e} erg s^-1 cm^-2 A^-1")
```

Printed result:

```text
f_nu=0.000036 Jy, recovered AB=20.0000 mag, ST flux=3.598283e-17 erg s^-1 cm^-2 A^-1
```

The flux values let you compare measurements reported in either magnitude system.

## Plan a camera exposure

A source produces 100 electrons per second. Sky and dark rates are 20 and 0.01 electrons per pixel per second, read noise is 5 electrons rms, and the aperture covers 25 pixels. Find the signal-to-noise ratio for 60 seconds and recover the exposure time.

```rust
use ricemath_astro_obs::{exposure_time, signal_to_noise};

fn main() -> Result<(), ricemath_astro_obs::Error> {
    let snr = signal_to_noise(100.0_f64, 20.0, 0.01, 5.0, 25.0, 60.0)?;
    let seconds = exposure_time(snr, 100.0, 20.0, 0.01, 5.0, 25.0)?;
    println!("signal-to-noise={snr:.4}, exposure={seconds:.2} s");
    Ok(())
}
```

```python
import pyrmathastroobs as astro

snr = astro.signal_to_noise(100.0, 20.0, 0.01, 5.0, 25.0, 60.0)
seconds = astro.exposure_time(snr, 100.0, 20.0, 0.01, 5.0, 25.0)
print(f"signal-to-noise={snr:.4f}, exposure={seconds:.2f} s")
```

Printed result:

```text
signal-to-noise=31.3454, exposure=60.00 s
```

The exposure estimate shows how long the camera needs for this source and noise level.
