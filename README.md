# ricemath-astro-obs

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-astro-obs/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-astro-obs/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-astro-obs/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-astro-obs/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

This library does the sums that an observer of the night sky needs. It answers questions like these: how much of a star's light does the air take away? How long must the camera expose to get a clean picture? How big is one pixel on the sky? Amateur astronomers, students, and people who write software for telescopes use it. For example, you plan to take a picture of a faint galaxy low in the sky. You give the library the angle of the galaxy and the numbers of your camera. It tells you how much light the air takes away and how long you must expose. You can then plan the night before you go outside. Each function takes plain numbers and gives back one number or an error.

This page is for Rust. The crate has no `unsafe` code, allocates no memory, and works in `no_std` mode. It depends on `libm` for elementary math functions and `ricemath-core` for shared measured-value types. All maths goes through `libm`, so results have the same bits on every platform.

The [bibliography](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/bibliography/README.md) names the source of each function.

## Install

```sh
cargo add ricemath-astro-obs
```

Or add this line to the `[dependencies]` section of `Cargo.toml`:

```toml
ricemath-astro-obs = "0.1"
```

- The releases are listed in [CHANGELOG.md](CHANGELOG.md).
- The crate needs Rust 1.85 or later (edition 2024).
- It works on every platform that Rust supports. It needs no operating system in `no_std` mode.
- For `no_std`, set `default-features = false` on the dependency. The `std` feature is on by default.
- The crate depends on `libm` for elementary math functions and `ricemath-core` for shared measured-value types.

Import the functions that you need:

```rust
use ricemath_astro_obs::{airmass_spherical, observed_magnitude, Error};
```

The same library exists for other languages. Use the Languages line at the top of this page. Short facts:

- Python: `pip install pyrmathastroobs`. See [docs/python.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/python.md).
- JavaScript, Node 22 or later: `npm install @ricemath/astro-obs`. See [docs/wasm.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/wasm.md).
- Go: `go get ricemath.com/astro-obs@v0.1.2`. To build from a checkout instead, see [docs/go.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/go.md) shows.
- Ada: build from a checkout, as [docs/ada.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) shows.
- Perl: `cpanm Math::RiceMath::AstroObs`. See [docs/perl.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) for the native library setup.
- C, MATLAB and Octave, Excel: in this repository, in no package registry. Build from a checkout. See [docs/c-api.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md), [docs/perl.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md), [docs/matlab.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md), [docs/excel.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) and [docs/excel-xll.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel-xll.md).

## Quick start

See [worked examples](docs/pages/examples.md) for common observing calculations in Rust and Python.

A program that gets a result:

```rust
use ricemath_astro_obs::airmass_spherical;

fn main() {
    match airmass_spherical(1.2_f64, 758.0) {
        Ok(airmass) => println!("airmass = {airmass:.4}"),
        Err(error) => println!("error: {error}"),
    }
}
```

It prints:

```text
airmass = 2.7478
```

A program that shows an error. The angle 1.7 radians is more than pi/2, so the call fails:

```rust
use ricemath_astro_obs::airmass_plane_parallel;

fn main() {
    match airmass_plane_parallel(1.7_f64) {
        Ok(airmass) => println!("airmass = {airmass:.4}"),
        Err(error) => println!("error: {error}"),
    }
}
```

It prints:

```text
error: invalid input zenith: must be finite, at least 0 and less than pi/2
```

## Functions

The crate has 39 functions. Each one is re-exported at the crate root. Each one returns `Result<T, Error>`, except `langley_fit`, which returns `Result<LineFit<T>, Error>`.
Angles are in radians, magnitudes are in mag, and airmass and ratios have no unit. Each function accepts `f32` or `f64`.

Guides with more detail: [airmass](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/airmass-from-zenith-distance.md), [refraction](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/refraction-from-refractive-index.md), [extinction](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/extinction-and-langley-fit.md), [magnitudes](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/magnitudes-flux-ratios-and-distances.md), [AB and ST flux density](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/ab-st-magnitudes-and-flux-density.md), [CCD signal and exposure](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/ccd-signal-to-noise-and-exposure-time.md), [plate scale](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/plate-scale-and-diffraction-limit.md), [position in the sky](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/zenith-distance-and-parallactic-angle.md). The [guide index](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/index.md) maps common questions to these pages.

### Words to know

- **Zenith:** The point in the sky straight above you.
- **Zenith distance:** The angle between an object and the zenith.
- **Airmass:** The amount of air that light crosses, compared with the amount straight overhead.
- **Magnitude:** A number for the brightness of a star. A lower number means a brighter star.
- **Extinction:** The loss of light in the air.
- **Optical depth:** A number for how opaque the air is.
- **Refraction:** The bend of light in the air.
- **Flux density:** The power of light for each unit of area and each unit of colour.
- **Jansky:** A unit of flux density. 1 jansky is 1e-23 erg per second per square centimetre per hertz.
- **AB and ST magnitude:** Two systems that tie a magnitude to a flux density.
- **Hour angle:** How far an object is west of the north-south line in the sky.
- **Declination:** How far an object is north of the sky equator.
- **Latitude:** How far the observer is north of the Earth equator.
- **Parallactic angle:** The tilt of the up direction of the sky at an object.
- **Plate scale:** The angle of sky for each unit of length on the sensor.
- **Focal length:** The distance from the lens or mirror to the sensor.
- **Signal-to-noise ratio:** The size of the signal divided by the size of the random noise.
- **Read noise:** The random error that the camera adds when it reads a pixel.
- **Dark rate:** The count that the camera makes with no light, from its own heat.
- **Parsec:** A unit of distance. 1 parsec is about 3.26 light years.
- **Radian:** A unit of angle. 1 radian is about 57.3 degrees.
- **InvalidInput:** An error. An input is outside its allowed range.
- **NoValue:** An error. The inputs are valid, but no finite result exists.

### Index

Here `f_lambda` means erg s^-1 cm^-2 Å^-1, and `f_nu` means Jy. For CCD inputs, choose one time unit.

- [`airmass_plane_parallel`](#airmass_plane_parallel): returns Airmass (ratio); inputs Zenith (rad). Plane-parallel secant; excludes the horizon.
- [`airmass_spherical`](#airmass_spherical): returns Airmass (ratio); inputs Zenith (rad), planet radius / shell height (ratio). Homogeneous spherical shell; includes the horizon.
- [`airmass_exponential`](#airmass_exponential): returns Airmass (ratio); inputs Zenith (rad), planet radius / scale height (ratio). Chapman integral for an exponential spherical atmosphere.
- [`airmass_young_irvine`](#airmass_young_irvine): returns Airmass (ratio); inputs Zenith (rad). True zenith angle; interpolative fit.
- [`airmass_hardie`](#airmass_hardie): returns Airmass (ratio); inputs Zenith (rad). Apparent zenith angle; interpolative fit.
- [`airmass_rozenberg`](#airmass_rozenberg): returns Airmass (ratio); inputs Zenith (rad). Apparent zenith angle; interpolative fit.
- [`airmass_kasten_young`](#airmass_kasten_young): returns Airmass (ratio); inputs Zenith (rad). Apparent zenith angle; interpolative fit.
- [`airmass_young`](#airmass_young): returns Airmass (ratio); inputs Zenith (rad). True zenith angle; interpolative fit.
- [`airmass_pickering`](#airmass_pickering): returns Airmass (ratio); inputs Zenith (rad). Apparent zenith angle; interpolative fit.
- [`refraction_from_apparent`](#refraction_from_apparent): returns True minus apparent zenith distance (rad); inputs Apparent zenith (rad), refractive index (ratio). Snell's law; a ray may have no solution.
- [`refraction_from_true`](#refraction_from_true): returns True minus apparent zenith distance (rad); inputs True zenith (rad), refractive index (ratio). Snell's law in the reverse direction.
- [`differential_refraction`](#differential_refraction): returns Apparent zenith 1 minus apparent zenith 2 (rad); inputs True zenith (rad), two indices (ratios). Positive when index 2 is larger.
- [`refraction_tan_series`](#refraction_tan_series): returns Refraction (rad); inputs Apparent zenith (rad), coefficients a and b (rad). Caller supplies a tan(z) + b tan³(z).
- [`observed_magnitude`](#observed_magnitude): returns Observed magnitude (mag); inputs Outside magnitude (mag), extinction (mag/airmass), airmass (ratio). Bouguer's law: add extinction.
- [`extra_atmospheric_magnitude`](#extra_atmospheric_magnitude): returns Outside-atmosphere magnitude (mag); inputs Observed magnitude (mag), extinction (mag/airmass), airmass (ratio). Subtract extinction.
- [`transmission`](#transmission): returns Transmitted fraction (ratio); inputs Optical depth per unit airmass (ratio), airmass (ratio). Exponential attenuation.
- [`extinction_from_optical_depth`](#extinction_from_optical_depth): returns Extinction coefficient (mag/airmass); inputs Optical depth per unit airmass (ratio). Accepts either sign.
- [`optical_depth_from_extinction`](#optical_depth_from_extinction): returns Optical depth per unit airmass (ratio); inputs Extinction coefficient (mag/airmass). Accepts either sign.
- [`langley_fit`](#langley_fit): returns Slope (mag/airmass), intercept (mag); inputs Airmass slice (ratios), magnitude slice (mag). Two-pass least squares; returns `LineFit`.
- [`magnitude_from_flux_ratio`](#magnitude_from_flux_ratio): returns Magnitude difference (mag); inputs Flux ratio (ratio). Positive flux ratio required.
- [`flux_ratio_from_magnitude`](#flux_ratio_from_magnitude): returns Flux ratio (ratio); inputs Magnitude difference (mag). Inverse of magnitude difference.
- [`magnitude_sum`](#magnitude_sum): returns Combined magnitude (mag); inputs Two magnitudes (mag). Adds source fluxes using a stable logarithmic form.
- [`distance_modulus`](#distance_modulus): returns Distance modulus (mag); inputs Distance (pc). Positive distance required.
- [`distance_from_modulus`](#distance_from_modulus): returns Distance (pc); inputs Distance modulus (mag). Inverse of distance modulus.
- [`absolute_magnitude`](#absolute_magnitude): returns Absolute magnitude (mag); inputs Apparent magnitude (mag), distance (pc). Subtracts the distance modulus.
- [`magnitude_per_pixel`](#magnitude_per_pixel): returns Magnitude in one pixel (mag); inputs Surface brightness (mag/arcsec²), pixel area (arcsec²). Area and surface brightness must use matching solid-angle units.
- [`count_rate`](#count_rate): returns Count rate (counts/time); inputs Magnitude, instrument zero point (mag). Zero point is the magnitude giving one count per time unit.
- [`ab_magnitude`](#ab_magnitude): returns AB magnitude (mag); inputs f_nu (Jy). Oke and Gunn AB definition.
- [`flux_density_from_ab`](#flux_density_from_ab): returns f_nu (Jy); inputs AB magnitude (mag). Inverse AB conversion.
- [`st_magnitude`](#st_magnitude): returns ST magnitude (mag); inputs f_lambda (erg s^-1 cm^-2 Å^-1). ST definition.
- [`flux_density_from_st`](#flux_density_from_st): returns f_lambda (erg s^-1 cm^-2 Å^-1); inputs ST magnitude (mag). Inverse ST conversion.
- [`flux_nu_from_lambda`](#flux_nu_from_lambda): returns f_nu (Jy); inputs f_lambda (erg s^-1 cm^-2 Å^-1), wavelength (Å). Signed flux is allowed; wavelength must be positive.
- [`flux_lambda_from_nu`](#flux_lambda_from_nu): returns f_lambda (erg s^-1 cm^-2 Å^-1); inputs f_nu (Jy), wavelength (Å). Signed flux is allowed; wavelength must be positive.
- [`signal_to_noise`](#signal_to_noise): returns CCD signal-to-noise ratio (dimensionless); inputs Source, sky, dark rates; read noise; pixels; exposure (time). Uses the CCD units defined above; variance must be nonzero.
- [`exposure_time`](#exposure_time): returns Exposure (chosen time unit); inputs Target SNR (ratio), source, sky, dark rates; read noise; pixels. Quadratic inverse; source rate must be positive.
- [`limiting_source_rate`](#limiting_source_rate): returns Source rate (electrons/time); inputs Target SNR (ratio), exposure (time), sky, dark rates; read noise; pixels. Quadratic inverse of the CCD equation.
- [`plate_scale`](#plate_scale): returns Central plate scale (rad/length unit); inputs Focal length (length). Reciprocal focal length.
- [`angular_size`](#angular_size): returns Full angular size (rad); inputs Full size, focal length (same length unit). Exact centered focal-plane geometry.
- [`size_from_angle`](#size_from_angle): returns Full size (length unit of focal length); inputs Full angle (rad), focal length (length). Inverse of `angular_size`.
- [`focal_plane_angle`](#focal_plane_angle): returns Signed field angle (rad); inputs Offset, focal length (same length unit). Gnomonic projection.
- [`focal_plane_offset`](#focal_plane_offset): returns Signed offset (length unit of focal length); inputs Field angle (rad), focal length (length). Inverse gnomonic projection.
- [`diffraction_limit`](#diffraction_limit): returns First dark-ring angle (rad); inputs Wavelength, aperture diameter (same length unit). Airy pattern of a clear circular aperture.
- [`dawes_limit`](#dawes_limit): returns Dawes limit (rad); inputs Aperture diameter (mm). Empirical resolving limit 116/D arcsec.
- [`seeing_fwhm_fried`](#seeing_fwhm_fried): returns Long-exposure seeing FWHM (rad); inputs Wavelength, Fried parameter r0 (same length unit). Fried 0.98 lambda/r0.
- [`seeing_fwhm_power`](#seeing_fwhm_power): returns Seeing FWHM scaled to another wavelength (rad); inputs Seeing FWHM at the reference wavelength (rad), wavelength, reference wavelength. Kolmogorov scaling lambda^(-1/5).
- [`dawes_limit`](#dawes_limit): returns Dawes limit (rad); inputs Aperture diameter (mm). Empirical resolving limit 116 / D arcsec.
- [`seeing_fwhm_fried`](#seeing_fwhm_fried): returns Seeing FWHM (rad); inputs Wavelength, Fried parameter r0 (same length unit). Long-exposure FWHM 0.98 lambda / r0.
- [`seeing_fwhm_power`](#seeing_fwhm_power): returns Seeing FWHM at wavelength (rad); inputs Reference FWHM (rad), wavelength, reference wavelength (same length unit). Scales as lambda^(-1/5).
- [`zenith_distance`](#zenith_distance): returns Zenith distance (rad); inputs Hour angle, declination, latitude (rad). Haversine form near the zenith.
- [`parallactic_angle`](#parallactic_angle): returns Parallactic angle (rad); inputs Hour angle, declination, latitude (rad). From north celestial pole toward zenith; west-positive.
- [`hour_angle_at_zenith_distance`](#hour_angle_at_zenith_distance): returns Nonnegative hour angle (rad); inputs Zenith distance, declination, latitude (rad). The two crossings have opposite hour angles.

### Airmass

Airmass tells you how much air the light of a star crosses, compared with the air above you.

### `airmass_plane_parallel`

- **In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

- **Call:**

```rust
pub fn airmass_plane_parallel<T: Float>(zenith: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `zenith` (`f32` or `f64`; unit: radians): angle from straight overhead. Limits: At least 0 and less than pi/2 (about 1.5708).

- **Result:** `T`. The airmass. It has no unit. It is 1 straight overhead.
- **Errors:**

- `InvalidInput`: `zenith` is not a finite number, is below 0, or is pi/2 or more. To correct it, give each input a value inside its limits.
- `NoValue`: the result is too large for the number type. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::airmass_plane_parallel;
let result = airmass_plane_parallel(0.5_f64);
println!("{result:?}");
```

It prints:

```text
Ok(1.139493927324549)
```

- **Method:** It returns 1 divided by the cosine of the zenith angle.

### `airmass_spherical`

- **In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

- **Call:**

```rust
pub fn airmass_spherical<T: Float>(
    zenith: T,
    radius_ratio: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `zenith` (`f32` or `f64`; unit: radians): angle from straight overhead. Limits: From 0 to pi/2, including pi/2.
- `radius_ratio` (`f32` or `f64`; unit: none): planet radius divided by the height of the air shell. Limits: It has no unit. It must be above 0 and at most the largest number of the type divided by 4. Use one length unit for both lengths.

- **Result:** `T`. The airmass. It has no unit.
- **Errors:**

- `InvalidInput`: `zenith` or `radius_ratio` is outside its range. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::airmass_spherical;
let result = airmass_spherical(1.2_f64, 758.0);
println!("{result:?}");
```

It prints:

```text
Ok(2.747779547479689)
```

- **Method:** It finds the length of a straight line through a round shell of air and divides it by the shell height.

### `airmass_exponential`

- **In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

- **Call:**

```rust
pub fn airmass_exponential<T: Float>(
    zenith: T,
    radius_ratio: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `zenith` (`f32` or `f64`; unit: radians): angle from straight overhead. Limits: From 0 to pi/2, including pi/2.
- `radius_ratio` (`f32` or `f64`; unit: none): planet radius divided by the scale height (the height over which the air density falls by a factor of e). Limits: It has no unit. It must be above 0 and at most the largest number of the type divided by 4.

- **Result:** `T`. The airmass. It has no unit. It is exactly 1 straight overhead.
- **Errors:**

- `InvalidInput`: `zenith` or `radius_ratio` is outside its range. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::airmass_exponential;
let result = airmass_exponential(1.2_f64, 758.0);
println!("{result:?}");
```

It prints:

```text
Ok(2.7363091559317616)
```

- **Method:** It adds up the air density along the ray with a numerical integral.

### `airmass_young_irvine`

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

- **Call:**

```rust
pub fn airmass_young_irvine<T: Float>(zenith: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `zenith` (`f32` or `f64`; unit: radians): angle from straight overhead. Limits: `zenith` from 0 to 80 degrees, including both.

- **Result:** `T`. The airmass. It has no unit.
- **Errors:** `InvalidInput` for `zenith` outside its range; `NoValue` when the result is not finite.
- **Example:** `let x = airmass_young_irvine(0.0_f64)?; // 1.0`

### `airmass_hardie`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

- **Call:**

```rust
pub fn airmass_hardie<T: Float>(zenith: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `zenith` (`f32` or `f64`; unit: radians): angle from straight overhead. Limits: `zenith` from 0 to 85 degrees, including both.

- **Result:** `T`. The airmass. It has no unit.
- **Errors:** `InvalidInput` for `zenith` outside its range; `NoValue` when the result is not finite.
- **Example:** `let x = airmass_hardie(core::f64::consts::FRAC_PI_3)?; // about 1.9945`

### `airmass_rozenberg`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

- **Call:**

```rust
pub fn airmass_rozenberg<T: Float>(zenith: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `zenith` (`f32` or `f64`; unit: radians): angle from straight overhead. Limits: from 0 to pi/2, including both.

- **Result:** `T`. The airmass. It has no unit.
- **Errors:** `InvalidInput` for `zenith` outside its range; `NoValue` when the result is not finite.
- **Example:** `let x = airmass_rozenberg(core::f64::consts::FRAC_PI_2)?; // 40.0`

### `airmass_kasten_young`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

- **Call:**

```rust
pub fn airmass_kasten_young<T: Float>(zenith: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `zenith` (`f32` or `f64`; unit: radians): angle from straight overhead. Limits: from 0 to pi/2, including both.

- **Result:** `T`. The airmass. It has no unit.
- **Errors:** `InvalidInput` for `zenith` outside its range; `NoValue` when the result is not finite.
- **Example:** `let x = airmass_kasten_young(core::f64::consts::FRAC_PI_3)?; // about 1.9943`

### `airmass_young`

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

- **Call:**

```rust
pub fn airmass_young<T: Float>(zenith: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `zenith` (`f32` or `f64`; unit: radians): angle from straight overhead. Limits: from 0 to pi/2, including both.

- **Result:** `T`. The airmass. It has no unit.
- **Errors:** `InvalidInput` for `zenith` outside its range; `NoValue` when the result is not finite.
- **Example:** `let x = airmass_young(core::f64::consts::FRAC_PI_3)?; // about 1.9916`

### `airmass_pickering`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

- **Call:**

```rust
pub fn airmass_pickering<T: Float>(zenith: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `zenith` (`f32` or `f64`; unit: radians): angle from straight overhead. Limits: from 0 to pi/2, including both.

- **Result:** `T`. The airmass. It has no unit.
- **Errors:** `InvalidInput` for `zenith` outside its range; `NoValue` when the result is not finite.
- **Example:** `let x = airmass_pickering(core::f64::consts::FRAC_PI_3)?; // about 1.9932`

### Extinction

Extinction is the loss of starlight in the air. It makes stars look fainter than they are.

### `observed_magnitude`

- **In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

- **Call:**

```rust
pub fn observed_magnitude<T: Float>(
    magnitude: T,
    coefficient: T,
    airmass: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `magnitude` (`f32` or `f64`; unit: magnitudes): brightness above the air. Limits: Any finite number.
- `coefficient` (`f32` or `f64`; unit: magnitudes for each unit of airmass): extinction. Limits: Any finite number.
- `airmass` (`f32` or `f64`; unit: none): no unit. Limits: Finite and at least 0.

- **Result:** `T`. The magnitude seen from the ground, in magnitudes.
- **Errors:**

- `InvalidInput`: an input is not finite, or `airmass` is below 0. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::observed_magnitude;
let result = observed_magnitude(12.0_f64, 0.2, 1.5);
println!("{result:?}");
```

It prints:

```text
Ok(12.3)
```

- **Method:** It adds the coefficient times the airmass to the magnitude.

### `extra_atmospheric_magnitude`

- **In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

- **Call:**

```rust
pub fn extra_atmospheric_magnitude<T: Float>(
    magnitude: T,
    coefficient: T,
    airmass: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `magnitude` (`f32` or `f64`; unit: magnitudes): measured brightness. Limits: Any finite number.
- `coefficient` (`f32` or `f64`; unit: magnitudes for each unit of airmass): extinction. Limits: Any finite number.
- `airmass` (`f32` or `f64`; unit: none): no unit. Limits: Finite and at least 0.

- **Result:** `T`. The magnitude above the air, in magnitudes.
- **Errors:**

- `InvalidInput`: an input is not finite, or `airmass` is below 0. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::extra_atmospheric_magnitude;
let result = extra_atmospheric_magnitude(12.3_f64, 0.2, 1.5);
println!("{result:?}");
```

It prints:

```text
Ok(12.0)
```

- **Method:** It subtracts the coefficient times the airmass from the magnitude.

### `transmission`

- **In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

- **Call:**

```rust
pub fn transmission<T: Float>(
    optical_depth: T,
    airmass: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `optical_depth` (`f32` or `f64`; unit: none): how opaque the air is. Limits: No unit. Finite and at least 0.
- `airmass` (`f32` or `f64`; unit: none): no unit. Limits: Finite and at least 0.

- **Result:** `T`. A number from 0 to 1. It has no unit.
- **Errors:**

- `InvalidInput`: `optical_depth` or `airmass` is not finite or is below 0. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::transmission;
let result = transmission(0.1_f64, 1.5);
println!("{result:?}");
```

It prints:

```text
Ok(0.8607079764250578)
```

- **Method:** It returns e raised to minus the optical depth times the airmass.

### `extinction_from_optical_depth`

- **In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

- **Call:**

```rust
pub fn extinction_from_optical_depth<T: Float>(
    optical_depth: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `optical_depth` (`f32` or `f64`; unit: none): how opaque the air is. Limits: No unit. Any finite number, also below 0.

- **Result:** `T`. The extinction coefficient, in magnitudes for each unit of airmass.
- **Errors:**

- `InvalidInput`: `optical_depth` is not finite. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::extinction_from_optical_depth;
let result = extinction_from_optical_depth(0.1_f64);
println!("{result:?}");
```

It prints:

```text
Ok(0.10857362047581297)
```

- **Method:** It multiplies the optical depth by 2.5 times the base-10 logarithm of e.

### `optical_depth_from_extinction`

- **In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

- **Call:**

```rust
pub fn optical_depth_from_extinction<T: Float>(
    coefficient: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `coefficient` (`f32` or `f64`; unit: magnitudes for each unit of airmass): extinction. Limits: Any finite number.

- **Result:** `T`. The optical depth. It has no unit.
- **Errors:**

- `InvalidInput`: `coefficient` is not finite. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::optical_depth_from_extinction;
let result = optical_depth_from_extinction(0.108_f64);
println!("{result:?}");
```

It prints:

```text
Ok(0.09947167601734279)
```

- **Method:** It multiplies the coefficient by 0.4 times the natural logarithm of 10.

### `langley_fit`

- **In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

- **Call:**

```rust
pub fn langley_fit<T: Float>(
    airmass: &[T],
    magnitude: &[T],
) -> Result<LineFit<T>, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `airmass` (slice of `f32` or `f64`; unit: none): a list of airmass values. Limits: No unit. Finite. At least 2 values. They must not all be equal.
- `magnitude` (slice of `f32` or `f64`; unit: see meaning): a list of measured magnitudes, one for each airmass value. Limits: Finite. It must have the same length as `airmass`.

- **Result:** `LineFit<T>`. A `LineFit` with a `slope` (the extinction, in magnitudes for each unit of airmass) and an `intercept` (the magnitude above the air).
  - `LineFit<T>` is a public struct. It has two public fields: `slope: T` (the extinction, in mag per unit of airmass) and `intercept: T` (the magnitude above the air, in mag).
- **Errors:**

- `InvalidInput`: the lists have different lengths, have fewer than 2 values, or hold a value that is not finite. To correct it, give each input a value inside its limits.
- `NoValue`: all airmass values are equal or the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::langley_fit;
let result = langley_fit(
    &[1.0_f64, 1.5, 2.0, 2.5],
    &[12.2, 12.31, 12.39, 12.52],
);
println!("{result:?}");
```

It prints:

```text
Ok(LineFit { slope: 0.20800000000000018, intercept: 11.991 })
```

- **Method:** It fits a straight line to the points with least squares.

### Flux density and magnitude systems

Flux density is the power of light that reaches you for each unit of area and each unit of colour. These functions change it into a magnitude and back.

### `ab_magnitude`

- **In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

- **Call:**

```rust
pub fn ab_magnitude<T: Float>(flux_density: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `flux_density` (`f32` or `f64`; unit: jansky): flux density per unit of frequency. Limits: Finite and above 0.

- **Result:** `T`. The AB magnitude, in magnitudes.
- **Errors:**

- `InvalidInput`: `flux_density` is not finite or is 0 or below. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::ab_magnitude;
let result = ab_magnitude(3631.0_f64);
println!("{result:?}");
```

It prints:

```text
Ok(-6.562228223039313e-5)
```

- **Method:** It subtracts 2.5 times the base-10 logarithm of the flux density from 8.90.

### `flux_density_from_ab`

- **In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

- **Call:**

```rust
pub fn flux_density_from_ab<T: Float>(magnitude: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `magnitude` (`f32` or `f64`; unit: see meaning): AB magnitude. Limits: Any finite number.

- **Result:** `T`. The flux density per unit of frequency, in jansky.
- **Errors:**

- `InvalidInput`: `magnitude` is not finite. To correct it, give each input a value inside its limits.
- `NoValue`: the result is too large or not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::flux_density_from_ab;
let result = flux_density_from_ab(8.9_f64);
println!("{result:?}");
```

It prints:

```text
Ok(1.0)
```

- **Method:** It raises 10 to the power of 0.4 times (8.90 minus the magnitude).

### `st_magnitude`

- **In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

- **Call:**

```rust
pub fn st_magnitude<T: Float>(flux_density: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `flux_density` (`f32` or `f64`; unit: erg per second per square centimetre per angstrom): flux density per unit of wavelength. Limits: Finite and above 0.

- **Result:** `T`. The ST magnitude, in magnitudes.
- **Errors:**

- `InvalidInput`: `flux_density` is not finite or is 0 or below. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::st_magnitude;
let result = st_magnitude(3.63e-9_f64);
println!("{result:?}");
```

It prints:

```text
Ok(0.00023343740971526472)
```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the flux density, minus 21.10.

### `flux_density_from_st`

- **In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

- **Call:**

```rust
pub fn flux_density_from_st<T: Float>(magnitude: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `magnitude` (`f32` or `f64`; unit: see meaning): ST magnitude. Limits: Any finite number.

- **Result:** `T`. The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.
- **Errors:**

- `InvalidInput`: `magnitude` is not finite. To correct it, give each input a value inside its limits.
- `NoValue`: the result is too large or not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::flux_density_from_st;
let result = flux_density_from_st(21.1_f64);
println!("{result:?}");
```

It prints:

```text
Ok(1.3182567385564043e-17)
```

- **Method:** It raises 10 to the power of minus 0.4 times (magnitude plus 21.10).

### `flux_nu_from_lambda`

- **In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

- **Call:**

```rust
pub fn flux_nu_from_lambda<T: Float>(
    flux_density: T,
    wavelength: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `flux_density` (`f32` or `f64`; unit: erg per second per square centimetre per angstrom): per unit of wavelength. Limits: Any finite number, also below 0.
- `wavelength` (`f32` or `f64`; unit: see meaning): in angstrom. Limits: Finite and above 0.

- **Result:** `T`. The flux density per unit of frequency, in jansky.
- **Errors:**

- `InvalidInput`: `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::flux_nu_from_lambda;
let result = flux_nu_from_lambda(1.0e-9_f64, 5000.0);
println!("{result:?}");
```

It prints:

```text
Ok(833.9102379953802)
```

- **Method:** It multiplies by the wavelength squared and a fixed unit factor.

### `flux_lambda_from_nu`

- **In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

- **Call:**

```rust
pub fn flux_lambda_from_nu<T: Float>(
    flux_density: T,
    wavelength: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `flux_density` (`f32` or `f64`; unit: jansky): per unit of frequency. Limits: Any finite number, also below 0.
- `wavelength` (`f32` or `f64`; unit: see meaning): in angstrom. Limits: Finite and above 0.

- **Result:** `T`. The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.
- **Errors:**

- `InvalidInput`: `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::flux_lambda_from_nu;
let result = flux_lambda_from_nu(1.0_f64, 5000.0);
println!("{result:?}");
```

It prints:

```text
Ok(1.199169832e-12)
```

- **Method:** It divides by the wavelength squared and a fixed unit factor.

### Position of an object in the sky

These functions use the place of an object in the sky and the place of the observer on Earth. All angles are in radians.

### `zenith_distance`

- **In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

- **Call:**

```rust
pub fn zenith_distance<T: Float>(
    hour_angle: T,
    declination: T,
    latitude: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `hour_angle` (`f32` or `f64`; unit: the sky, in radians): how far the object is west of the north-south line. Limits: Finite. West is positive.
- `declination` (`f32` or `f64`; unit: radians): the angle of the object north of the sky equator. Limits: From minus pi/2 to pi/2.
- `latitude` (`f32` or `f64`; unit: radians): the angle of the observer north of the Earth equator. Limits: From minus pi/2 to pi/2.

- **Result:** `T`. The zenith distance, in radians, from 0 to pi.
- **Errors:**

- `InvalidInput`: an input is not finite or is outside its range. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::zenith_distance;
let result = zenith_distance(0.5_f64, 0.3, 0.7);
println!("{result:?}");
```

It prints:

```text
Ok(0.5887908087423126)
```

- **Method:** It uses the spherical law of cosines on the triangle of the pole, the zenith and the object.

### `parallactic_angle`

- **In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

- **Call:**

```rust
pub fn parallactic_angle<T: Float>(
    hour_angle: T,
    declination: T,
    latitude: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `hour_angle` (`f32` or `f64`; unit: the sky, in radians): how far the object is west of the north-south line. Limits: Finite. West is positive.
- `declination` (`f32` or `f64`; unit: radians): the angle of the object north of the sky equator. Limits: From minus pi/2 to pi/2.
- `latitude` (`f32` or `f64`; unit: radians): the angle of the observer north of the Earth equator. Limits: From minus pi/2 to pi/2.

- **Result:** `T`. The parallactic angle, in radians, from minus pi to pi.
- **Errors:**

- `InvalidInput`: an input is not finite or is outside its range. To correct it, give each input a value inside its limits.
- `NoValue`: the object is at the zenith, where the angle has no value, or when the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::parallactic_angle;
let result = parallactic_angle(0.5_f64, 0.3, 0.7);
println!("{result:?}");
```

It prints:

```text
Ok(0.7211783798756318)
```

- **Method:** It takes the arctangent of two parts of the direction of the zenith.

### `hour_angle_at_zenith_distance`

- **In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

- **Call:**

```rust
pub fn hour_angle_at_zenith_distance<T: Float>(
    zenith: T,
    declination: T,
    latitude: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `zenith` (`f32` or `f64`; unit: radians): wanted zenith distance. Limits: From 0 to pi.
- `declination` (`f32` or `f64`; unit: radians): the angle of the object north of the sky equator. Limits: From minus pi/2 to pi/2.
- `latitude` (`f32` or `f64`; unit: radians): the angle of the observer north of the Earth equator. Limits: From minus pi/2 to pi/2.

- **Result:** `T`. The hour angle, in radians, from 0 to pi. The object also reaches that distance at the same angle on the other side, with a minus sign.
- **Errors:**

- `InvalidInput`: an input is not finite or is outside its range. To correct it, give each input a value inside its limits.
- `NoValue`: the object never reaches that zenith distance at this latitude. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::hour_angle_at_zenith_distance;
let result = hour_angle_at_zenith_distance(0.8_f64, 0.3, 0.7);
println!("{result:?}");
```

It prints:

```text
Ok(0.8052207778158178)
```

- **Method:** It solves the spherical law of cosines for the hour angle.

### Magnitudes and brightness

A magnitude is a number for brightness. A star that is 5 magnitudes lower is 100 times brighter.

### `magnitude_from_flux_ratio`

- **In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

- **Call:**

```rust
pub fn magnitude_from_flux_ratio<T: Float>(ratio: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `ratio` (`f32` or `f64`; unit: none): flux of the first source divided by flux of the second. Limits: No unit. Finite and above 0.

- **Result:** `T`. The magnitude of the first source minus the magnitude of the second, in magnitudes.
- **Errors:**

- `InvalidInput`: `ratio` is not finite or is 0 or below. To correct it, give each input a value inside its limits.

- **Example:**

```rust
use ricemath_astro_obs::magnitude_from_flux_ratio;
let result = magnitude_from_flux_ratio(100.0_f64);
println!("{result:?}");
```

It prints:

```text
Ok(-5.0)
```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the ratio.

### `flux_ratio_from_magnitude`

- **In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

- **Call:**

```rust
pub fn flux_ratio_from_magnitude<T: Float>(
    magnitude_difference: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `magnitude_difference` (`f32` or `f64`; unit: magnitudes): magnitude of the first source minus magnitude of the second. Limits: Any finite number.

- **Result:** `T`. The flux of the first source divided by the flux of the second. No unit.
- **Errors:**

- `InvalidInput`: `magnitude_difference` is not finite. To correct it, give each input a value inside its limits.
- `NoValue`: the result is too large or not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::flux_ratio_from_magnitude;
let result = flux_ratio_from_magnitude(5.0_f64);
println!("{result:?}");
```

It prints:

```text
Ok(0.009999999999999995)
```

- **Method:** It raises 10 to the power of minus 0.4 times the difference.

### `magnitude_sum`

- **In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

- **Call:**

```rust
pub fn magnitude_sum<T: Float>(
    magnitude_1: T,
    magnitude_2: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `magnitude_1` (`f32` or `f64`; unit: see meaning): in magnitudes. Limits: Finite.
- `magnitude_2` (`f32` or `f64`; unit: the same system): in magnitudes. Limits: Finite.

- **Result:** `T`. The magnitude of both sources together, in magnitudes.
- **Errors:**

- `InvalidInput`: an input is not finite. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::magnitude_sum;
let result = magnitude_sum(10.0_f64, 10.0);
println!("{result:?}");
```

It prints:

```text
Ok(9.247425010840047)
```

- **Method:** It adds the two fluxes and changes the sum back into a magnitude.

### `distance_modulus`

- **In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

- **Call:**

```rust
pub fn distance_modulus<T: Float>(distance_pc: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `distance_pc` (`f32` or `f64`; unit: parsec (1 parsec is about 3): distance.26 light years). Limits: Finite and above 0.

- **Result:** `T`. The distance modulus, in magnitudes.
- **Errors:**

- `InvalidInput`: `distance_pc` is not finite or is 0 or below. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::distance_modulus;
let result = distance_modulus(100.0_f64);
println!("{result:?}");
```

It prints:

```text
Ok(5.0)
```

- **Method:** It returns 5 times the base-10 logarithm of the distance, minus 5.

### `distance_from_modulus`

- **In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

- **Call:**

```rust
pub fn distance_from_modulus<T: Float>(modulus: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `modulus` (`f32` or `f64`; unit: magnitudes): apparent magnitude minus absolute magnitude. Limits: Finite.

- **Result:** `T`. The distance, in parsec.
- **Errors:**

- `InvalidInput`: `modulus` is not finite. To correct it, give each input a value inside its limits.
- `NoValue`: the result is too large or not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::distance_from_modulus;
let result = distance_from_modulus(5.0_f64);
println!("{result:?}");
```

It prints:

```text
Ok(100.00000000000001)
```

- **Method:** It returns 10 raised to the power of (modulus plus 5) divided by 5.

### `absolute_magnitude`

- **In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

- **Call:**

```rust
pub fn absolute_magnitude<T: Float>(
    magnitude: T,
    distance_pc: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `magnitude` (`f32` or `f64`; unit: magnitudes): apparent magnitude. Limits: Finite.
- `distance_pc` (`f32` or `f64`; unit: parsec): distance. Limits: Finite and above 0.

- **Result:** `T`. The absolute magnitude, in magnitudes.
- **Errors:**

- `InvalidInput`: `magnitude` is not finite, or `distance_pc` is not finite or is 0 or below. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::absolute_magnitude;
let result = absolute_magnitude(8.0_f64, 100.0);
println!("{result:?}");
```

It prints:

```text
Ok(3.0)
```

- **Method:** It subtracts the distance modulus from the apparent magnitude.

### `magnitude_per_pixel`

- **In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

- **Call:**

```rust
pub fn magnitude_per_pixel<T: Float>(
    surface_brightness: T,
    pixel_area: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `surface_brightness` (`f32` or `f64`; unit: see meaning): magnitudes for each square arcsecond. Limits: Finite.
- `pixel_area` (`f32` or `f64`; unit: square arcseconds): area of one pixel. Limits: Finite and above 0.

- **Result:** `T`. The magnitude of one pixel, in magnitudes.
- **Errors:**

- `InvalidInput`: `surface_brightness` is not finite, or `pixel_area` is not finite or is 0 or below. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::magnitude_per_pixel;
let result = magnitude_per_pixel(21.0_f64, 0.25);
println!("{result:?}");
```

It prints:

```text
Ok(22.505149978319906)
```

- **Method:** It adds 2.5 times the base-10 logarithm of the pixel area.

### `count_rate`

- **In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

- **Call:**

```rust
pub fn count_rate<T: Float>(
    magnitude: T,
    zero_point: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `magnitude` (`f32` or `f64`; unit: magnitudes): of the source. Limits: Finite.
- `zero_point` (`f32` or `f64`; unit: one time unit): the magnitude that gives 1 count. Limits: Finite.

- **Result:** `T`. The count rate, in counts for each time unit of the zero point.
- **Errors:**

- `InvalidInput`: an input is not finite. To correct it, give each input a value inside its limits.
- `NoValue`: the result is too large or not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::count_rate;
let result = count_rate(15.0_f64, 25.0);
println!("{result:?}");
```

It prints:

```text
Ok(10000.00000000001)
```

- **Method:** It raises 10 to the power of 0.4 times (zero point minus magnitude).

### Telescope scale and optics

These functions link the length of your telescope to the angles in the picture.

### `plate_scale`

- **In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

- **Call:**

```rust
pub fn plate_scale<T: Float>(focal_length: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `focal_length` (`f32` or `f64`; unit: see meaning): length of the telescope focus. Limits: Finite and above 0. The result uses the same unit.

- **Result:** `T`. Radians for each unit of length.
- **Errors:**

- `InvalidInput`: `focal_length` is not finite or is 0 or below. To correct it, give each input a value inside its limits.

- **Example:**

```rust
use ricemath_astro_obs::plate_scale;
let result = plate_scale(2000.0_f64);
println!("{result:?}");
```

It prints:

```text
Ok(0.0005)
```

- **Method:** It returns 1 divided by the focal length.

### `angular_size`

- **In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

- **Call:**

```rust
pub fn angular_size<T: Float>(
    size: T,
    focal_length: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `size` (`f32` or `f64`; unit: see meaning): length of the pixel or sensor, centred on the axis. Limits: Finite and at least 0.
- `focal_length` (`f32` or `f64`; unit: see meaning): in the same unit as `size`. Limits: Finite and above 0.

- **Result:** `T`. The angle, in radians.
- **Errors:**

- `InvalidInput`: `size` is not finite or is below 0, or `focal_length` is not finite or is 0 or below. To correct it, give each input a value inside its limits.

- **Example:**

```rust
use ricemath_astro_obs::angular_size;
let result = angular_size(10.0_f64, 2000.0);
println!("{result:?}");
```

It prints:

```text
Ok(0.004999989583372395)
```

- **Method:** It returns 2 times the arctangent of the size divided by twice the focal length.

### `size_from_angle`

- **In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

- **Call:**

```rust
pub fn size_from_angle<T: Float>(
    angle: T,
    focal_length: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `angle` (`f32` or `f64`; unit: see meaning): in radians, at least 0 and less than pi. Limits: see meaning
- `focal_length` (`f32` or `f64`; unit: see meaning): above 0. Limits: The result uses its unit.

- **Result:** `T`. The length on the sensor, in the unit of `focal_length`.
- **Errors:**

- `InvalidInput`: `angle` is not finite or is outside 0 to pi, or `focal_length` is not finite or is 0 or below. To correct it, give each input a value inside its limits.

- **Example:**

```rust
use ricemath_astro_obs::size_from_angle;
let result = size_from_angle(0.005_f64, 2000.0);
println!("{result:?}");
```

It prints:

```text
Ok(10.000020833385417)
```

- **Method:** It returns 2 times the focal length times the tangent of half the angle.

### `focal_plane_angle`

- **In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

- **Call:**

```rust
pub fn focal_plane_angle<T: Float>(
    offset: T,
    focal_length: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `offset` (`f32` or `f64`; unit: see meaning): signed distance from the centre of the sensor. Limits: Any finite number.
- `focal_length` (`f32` or `f64`; unit: see meaning): in the same unit. Limits: Finite and above 0.

- **Result:** `T`. The angle from the axis, in radians.
- **Errors:**

- `InvalidInput`: `offset` is not finite, or `focal_length` is not finite or is 0 or below. To correct it, give each input a value inside its limits.

- **Example:**

```rust
use ricemath_astro_obs::focal_plane_angle;
let result = focal_plane_angle(10.0_f64, 2000.0);
println!("{result:?}");
```

It prints:

```text
Ok(0.0049999583339583225)
```

- **Method:** It returns the arctangent of the offset divided by the focal length.

### `focal_plane_offset`

- **In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

- **Call:**

```rust
pub fn focal_plane_offset<T: Float>(
    angle: T,
    focal_length: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `angle` (`f32` or `f64`; unit: see meaning): in radians, between minus pi/2 and pi/2, not including the ends. Limits: see meaning
- `focal_length` (`f32` or `f64`; unit: see meaning): above 0. Limits: The result uses its unit.

- **Result:** `T`. The signed distance from the centre, in the unit of `focal_length`.
- **Errors:**

- `InvalidInput`: `angle` is not finite or is outside the range, or `focal_length` is not finite or is 0 or below. To correct it, give each input a value inside its limits.

- **Example:**

```rust
use ricemath_astro_obs::focal_plane_offset;
let result = focal_plane_offset(0.005_f64, 2000.0);
println!("{result:?}");
```

It prints:

```text
Ok(10.000083334166675)
```

- **Method:** It returns the focal length times the tangent of the angle.

### `diffraction_limit`

- **In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

- **Call:**

```rust
pub fn diffraction_limit<T: Float>(
    wavelength: T,
    aperture: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `wavelength` (`f32` or `f64`; unit: see meaning): of the light. Limits: Finite and above 0.
- `aperture` (`f32` or `f64`; unit: the same unit as the wavelength): diameter of the telescope opening. Limits: Finite and above 0.

- **Result:** `T`. The radius of the first dark ring of the blur of a point, in radians.
- **Errors:**

- `InvalidInput`: `wavelength` or `aperture` is not finite or is 0 or below. To correct it, give each input a value inside its limits.

- **Example:**

```rust
use ricemath_astro_obs::diffraction_limit;
let result = diffraction_limit(550.0e-9_f64, 0.2);
println!("{result:?}");
```

It prints:

```text
Ok(3.354092200989176e-6)
```

- **Method:** It returns 1.22 times the wavelength divided by the aperture.

### Refraction

Refraction bends light in the air. A star looks higher in the sky than it is.

### `refraction_from_apparent`

- **In plain words:** Tells you how much the air lifts a star, when you know where you see it.

- **Call:**

```rust
pub fn refraction_from_apparent<T: Float>(
    apparent_zenith: T,
    index: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `apparent_zenith` (`f32` or `f64`; unit: radians, from 0 to pi/2): seen zenith distance. Limits: see meaning
- `index` (`f32` or `f64`; unit: none): refractive index of the air at the ground. Limits: No unit. At least 1 (air is about 1.0003).

- **Result:** `T`. The size of the bend, in radians.
- **Errors:**

- `InvalidInput`: `apparent_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite. To correct it, give each input a value inside its limits.

- **Example:**

```rust
use ricemath_astro_obs::refraction_from_apparent;
let result = refraction_from_apparent(1.0_f64, 1.0003);
println!("{result:?}");
```

It prints:

```text
Ok(0.00046739244670749127)
```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `refraction_from_true`

- **In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

- **Call:**

```rust
pub fn refraction_from_true<T: Float>(
    true_zenith: T,
    index: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `true_zenith` (`f32` or `f64`; unit: radians, from 0 to pi/2): true zenith distance. Limits: see meaning
- `index` (`f32` or `f64`; unit: see meaning): refractive index of the air at the ground. Limits: At least 1.

- **Result:** `T`. The size of the bend, in radians.
- **Errors:**

- `InvalidInput`: `true_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite. To correct it, give each input a value inside its limits.

- **Example:**

```rust
use ricemath_astro_obs::refraction_from_true;
let result = refraction_from_true(1.0_f64, 1.0003);
println!("{result:?}");
```

It prints:

```text
Ok(0.0004669124466325174)
```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `differential_refraction`

- **In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

- **Call:**

```rust
pub fn differential_refraction<T: Float>(
    true_zenith: T,
    index_1: T,
    index_2: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `true_zenith` (`f32` or `f64`; unit: see meaning): in radians, from 0 to pi/2. Limits: see meaning
- `index_1` (`f32` or `f64`; unit: see meaning): refractive index for the first colour. Limits: At least 1.
- `index_2` (`f32` or `f64`; unit: see meaning): refractive index for the second colour. Limits: At least 1.

- **Result:** `T`. The difference between the two bends, in radians. It changes sign when you swap the colours.
- **Errors:**

- `InvalidInput`: `true_zenith` is outside its range, or an index is below 1 or not finite. To correct it, give each input a value inside its limits.

- **Example:**

```rust
use ricemath_astro_obs::differential_refraction;
let result = differential_refraction(1.0_f64, 1.0003, 1.0004);
println!("{result:?}");
```

It prints:

```text
Ok(0.0001554999301541832)
```

- **Method:** It subtracts the two refraction values.

### `refraction_tan_series`

- **In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

- **Call:**

```rust
pub fn refraction_tan_series<T: Float>(
    apparent_zenith: T,
    a: T,
    b: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `apparent_zenith` (`f32` or `f64`; unit: see meaning): in radians, at least 0 and less than pi/2. Limits: see meaning
- `a` (`f32` or `f64`; unit: radians): first coefficient. Limits: Finite.
- `b` (`f32` or `f64`; unit: radians): second coefficient. Limits: Finite.

- **Result:** `T`. The size of the bend, in radians.
- **Errors:**

- `InvalidInput`: `apparent_zenith` is outside its range, or `a` or `b` is not finite. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::refraction_tan_series;
let result = refraction_tan_series(1.0_f64, 2.9e-4, -3.0e-7);
println!("{result:?}");
```

It prints:

```text
Ok(0.00045051498362557184)
```

- **Method:** It returns a times the tangent of the zenith angle plus b times its cube.

### Signal and noise

Signal is the light of your target. Noise is the random change in your count. A higher ratio of the two gives a cleaner picture.

### `signal_to_noise`

- **In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

- **Call:**

```rust
pub fn signal_to_noise<T: Float>(
    source_rate: T,
    sky_rate: T,
    dark_rate: T,
    read_noise: T,
    pixels: T,
    exposure: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `source_rate` (`f32` or `f64`; unit: see meaning): electrons for each time unit from the whole source. Limits: Finite and at least 0.
- `sky_rate` (`f32` or `f64`; unit: see meaning): electrons for each pixel for each time unit from the sky. Limits: Finite and at least 0.
- `dark_rate` (`f32` or `f64`; unit: see meaning): electrons for each pixel for each time unit from the camera heat. Limits: Finite and at least 0.
- `read_noise` (`f32` or `f64`; unit: see meaning): electrons (rms) for each pixel from the camera read-out. Limits: Finite and at least 0.
- `pixels` (`f32` or `f64`; unit: the aperture): number of pixels. Limits: A part of a pixel is allowed. Finite and above 0.
- `exposure` (`f32` or `f64`; unit: the time unit of the rates): time. Limits: Finite and above 0.

- **Result:** `T`. The signal-to-noise ratio. It has no unit.
- **Errors:**

- `InvalidInput`: an input is not finite or is outside its range. To correct it, give each input a value inside its limits.
- `NoValue`: all noise and the source are 0, or the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::signal_to_noise;
let result = signal_to_noise(100.0_f64, 5.0, 0.1, 5.0, 25.0, 60.0);
println!("{result:?}");
```

It prints:

```text
Ok(50.21843703824247)
```

- **Method:** It divides the source count by the square root of the total variance of the counts.

### `exposure_time`

- **In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

- **Call:**

```rust
pub fn exposure_time<T: Float>(
    snr: T,
    source_rate: T,
    sky_rate: T,
    dark_rate: T,
    read_noise: T,
    pixels: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `snr` (`f32` or `f64`; unit: see meaning): wanted ratio. Limits: Finite and above 0.
- `source_rate` (`f32` or `f64`; unit: see meaning): electrons for each time unit. Limits: Finite and above 0.
- `sky_rate` (`f32` or `f64`; unit: see meaning): electrons for each pixel for each time unit from the sky. Limits: Finite and at least 0.
- `dark_rate` (`f32` or `f64`; unit: see meaning): electrons for each pixel for each time unit from the camera heat. Limits: Finite and at least 0.
- `read_noise` (`f32` or `f64`; unit: see meaning): electrons (rms) for each pixel from the camera read-out. Limits: Finite and at least 0.
- `pixels` (`f32` or `f64`; unit: the aperture): number of pixels. Limits: A part of a pixel is allowed. Finite and above 0.

- **Result:** `T`. The exposure time, in the time unit of the rates.
- **Errors:**

- `InvalidInput`: an input is not finite or is outside its range. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::exposure_time;
let result = exposure_time(10.0_f64, 100.0, 5.0, 0.1, 5.0, 25.0);
println!("{result:?}");
```

It prints:

```text
Ok(3.884117237621581)
```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the time.

### `limiting_source_rate`

- **In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

- **Call:**

```rust
pub fn limiting_source_rate<T: Float>(
    snr: T,
    exposure: T,
    sky_rate: T,
    dark_rate: T,
    read_noise: T,
    pixels: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `snr` (`f32` or `f64`; unit: see meaning): wanted ratio. Limits: Finite and above 0.
- `exposure` (`f32` or `f64`; unit: the time unit of the rates): time. Limits: Finite and above 0.
- `sky_rate` (`f32` or `f64`; unit: see meaning): electrons for each pixel for each time unit from the sky. Limits: Finite and at least 0.
- `dark_rate` (`f32` or `f64`; unit: see meaning): electrons for each pixel for each time unit from the camera heat. Limits: Finite and at least 0.
- `read_noise` (`f32` or `f64`; unit: see meaning): electrons (rms) for each pixel from the camera read-out. Limits: Finite and at least 0.
- `pixels` (`f32` or `f64`; unit: the aperture): number of pixels. Limits: A part of a pixel is allowed. Finite and above 0.

- **Result:** `T`. The source rate, in electrons for each time unit from the whole source.
- **Errors:**

- `InvalidInput`: an input is not finite or is outside its range. To correct it, give each input a value inside its limits.
- `NoValue`: the result is not finite. To correct it, use other inputs, so that the result is a finite number of the type.

- **Example:**

```rust
use ricemath_astro_obs::limiting_source_rate;
let result = limiting_source_rate(10.0_f64, 60.0, 5.0, 0.1, 5.0, 25.0);
println!("{result:?}");
```

It prints:

```text
Ok(16.017389298573832)
```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the source rate. --- **[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library. Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option. <!-- user-page -->


### magnitude_total_u

`magnitude::magnitude_total_u(&sources, &mut work)` gives the combined
magnitude and its standard deviation, both in magnitudes. Each source is
`Measured<f64>`; `work` is an equally long slice of `f64`.
The value has the bits of `magnitude_total`; independent errors propagate
with each source's fraction of the total flux.

Precision: analytic derivatives and standard deviations use `f64`.


## Errors

The type `Error` is non-exhaustive. It implements `Display` and `core::error::Error`. It has two kinds:

- `Error::InvalidInput { name, reason }`: an input is not finite or is outside its allowed range. `name` is the input and `reason` says why. The functions check inputs in the order of the arguments.
- `Error::NoValue { reason }`: the inputs are valid, but no finite result exists. This includes overflow. Underflow may give zero.

`Display` prefixes the kind of the error, for example: `error: invalid input zenith: must be finite, at least 0 and less than pi/2`.

Rules for the inputs:

- Airmass zenith distances are in [0, π/2], excluding π/2 for the plane-parallel model. Radius ratios must be positive and at most `T::MAX / 4`.
- Snell indices must be at least one. Refraction zenith distances are in [0, π/2], excluding π/2 for the tangent series. An apparent ray with n sin(z) > 1 gives `NoValue`.
- Scalar airmass in extinction functions is nonnegative. Transmission also requires nonnegative optical depth; extinction conversions allow either sign. Langley slices must have equal lengths and at least two finite points; identical airmasses give `NoValue`.
- Magnitude flux ratios, distances and pixel areas must be positive. AB/ST logarithms require positive flux; flux-density conversions allow signed flux and require positive wavelength.
- CCD sky and dark rates and read noise are nonnegative. Source rate is nonnegative for SNR and positive for exposure time. Target SNR, pixels and exposure are positive; zero variance gives `NoValue`.
- Focal length, wavelength and aperture are positive; size is nonnegative. Full size angles are in [0, π), and signed offset angles have magnitude less than π/2. An Airy sine above one gives `NoValue`.
- Declination and latitude are in [−π/2, π/2]. Hour angle is finite and west-positive. The inverse zenith-distance function accepts zenith in [0, π]; an unreachable distance gives `NoValue`. Undefined parallactic angles at the zenith or celestial pole give `NoValue`.

## Number types

- The plain `name` form takes `f64`; for example, `airmass_plane_parallel(pi / 3)` gives `2.0`. `name_f32` takes `f32`, calculates in `f64` and rounds once; `airmass_plane_parallel_f32(pi / 3)` also gives `2.0`.
- `name_u` takes measured numbers with uncertainty; for example, `airmass_plane_parallel_u(Measured::new(0.0, 0.01)?)` gives a measured value of `1.0`.
- `name_ratio` takes integers and exact ratios. When the formula uses only exact arithmetic, its result is exact; for example, `plate_scale_ratio(2_i64)` gives `1/2`. A 64-bit integer that `f64` cannot hold is an error, never a rounded input.
- The complete function-by-function list is in `docs/number-forms.tsv`.
- Every function accepts `f32` or `f64` through the sealed trait `Float`. You cannot implement `Float` for other types.
- Choose the type with a suffix on an input, such as `1.2_f32`, or with a type parameter, such as `airmass_spherical::<f32>`.
- Angle bounds such as pi/2 use the rounded constant of the type that you choose.
- The crate allocates no memory. It uses `libm` for sin, cos, exp and the other functions of maths.
- Each result has the same bits on every platform.

## Accuracy

We compared each function with an independent calculation at high precision (60 digits). We did this for both `f64` and `f32`.

- [The validation report](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/validation-report.json) lists each function that has reference values. A function with no reference values of its own is not in it.
- `f64`: 1,821 comparison rows. `f32`: 1,812 comparison rows.
- For some functions, we also compared with the `numpy` and `scipy` packages in float64. We also tested inverses, limits and symmetries.
- The report gives the largest error of each function. It counts the error in steps of the spacing of the numbers of the type, scaled by how much the function can magnify an error. It is not a relative error.
- We made no comparison with an independent astronomy package, and we made no speed measurement.

### `dawes_limit`

- **In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).

- **Call:**

```rust
pub fn dawes_limit<T: Float>(aperture: T) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `aperture` (`f32` or `f64`; unit: millimetres): diameter of the telescope opening. Limits: Finite and above 0.

- **Result:** `T`. The resolving limit in radians.
- **Errors:**

- `InvalidInput`: `aperture` is not finite or is 0 or below. To correct it, give the input a value inside its limits.

- **Example:**

```rust
use ricemath_astro_obs::dawes_limit;
let result = dawes_limit(100.0_f64);
println!("{result:?}");
```

It prints:

```text
Ok(5.623838700870617e-6)
```

- **Method:** It returns 116 divided by the aperture in millimetres, in arcseconds, converted to radians (Dawes, 1867).

### `seeing_fwhm_fried`

- **In plain words:** Tells you how wide a star looks in a long exposure through turbulent air, from the air's coherence length (Fried's form).

- **Call:**

```rust
pub fn seeing_fwhm_fried<T: Float>(
    wavelength: T,
    r0: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `wavelength` (`f32` or `f64`; unit: the same unit as `r0`): of the light. Limits: Finite and above 0.
- `r0` (`f32` or `f64`; unit: the same unit as the wavelength): Fried parameter at the wavelength. Limits: Finite and above 0.

- **Result:** `T`. The full width at half maximum of the blur, in radians.
- **Errors:**

- `InvalidInput`: `wavelength` or `r0` is not finite or is 0 or below. To correct it, give each input a value inside its limits.

- **Example:**

```rust
use ricemath_astro_obs::seeing_fwhm_fried;
let result = seeing_fwhm_fried(5.5e-7_f64, 0.1);
println!("{result:?}");
```

It prints:

```text
Ok(5.39e-6)
```

- **Method:** It returns 0.98 times the wavelength divided by r0 (Fried, 1966).

### `seeing_fwhm_power`

- **In plain words:** Tells you how a measured star width at one wavelength changes at another wavelength.

- **Call:**

```rust
pub fn seeing_fwhm_power<T: Float>(
    fwhm_ref: T,
    wavelength: T,
    reference_wavelength: T,
) -> Result<T, Error>
```

`T` is `f32` or `f64`.

- **Inputs:**

- `fwhm_ref` (`f32` or `f64`; unit: radians): seeing width at the reference wavelength. Limits: Finite and above 0.
- `wavelength` (`f32` or `f64`; unit: the same unit as the reference wavelength): of the light. Limits: Finite and above 0.
- `reference_wavelength` (`f32` or `f64`; unit: the same unit as the wavelength): where `fwhm_ref` was measured. Limits: Finite and above 0.

- **Result:** `T`. The seeing width at `wavelength`, in radians.
- **Errors:**

- `InvalidInput`: an input is not finite or is 0 or below. To correct it, give each input a value inside its limits.

- **Example:**

```rust
use ricemath_astro_obs::seeing_fwhm_power;
let result = seeing_fwhm_power(1.0e-5_f64, 5.5e-7, 5.0e-7);
println!("{result:?}");
```

It prints:

```text
Ok(9.811184957262643e-6)
```

- **Method:** It returns `fwhm_ref` times the ratio of the wavelengths to the power -1/5 (Kolmogorov scaling, textbook form).

## Sources

- The formulas are standard relations of spherical astronomy, photometry and geometrical optics: the chord of a spherical shell, an exponential atmosphere, Snell's law, Bouguer's law, the magnitude scale, the AB and ST definitions, the CCD equation, a gnomonic focal plane and the Airy pattern.
- The code is new. No code from another library is copied.
- The packages `mpmath`, `numpy` and `scipy` (BSD-3-Clause) gave reference values for the tests. We did not read their source code.
- Chapman (1931), Oke and Gunn (1983), and Howell (a book on CCDs) are the usual sources of three methods. We did not read them for this library.
- For the full list and the table of what was read, see [PROVENANCE.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/PROVENANCE.md).

Not in this language: dawes_limit, seeing_fwhm_fried, seeing_fwhm_power

## Numbers with an uncertainty

Read this part only if your inputs have a standard deviation. Every call above works without it, and nothing changes for you.

| Plain call | Call with an uncertainty |
|---|---|
| `airmass_spherical(1.2, 758.0)` | `airmass_spherical_u(Measured::new(1.2, 0.01)?, Measured::exact(758.0))` |
| `2.7478` | `2.7478 +/- 0.0700` |

Each input becomes one `Measured` value and its `std_dev`, in the order of the plain function. The value is the same as the plain result. See the [guide](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/numbers-with-an-uncertainty.md).


## Release notes

Newest first. Only what a user of the Rust crate can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/CHANGELOG.md).

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-08)

- A README for users, with install steps and a table of functions.

### 0.1.0 (2026-12-07)

- First release on crates.io, with 39 functions. Each function works with `f32` and `f64`.
- The crate has no `unsafe` code, no memory allocation, and a `no_std` mode. Math goes through `libm`, so results are the same on every platform.
- Each function returns a `Result` with an `Error` that names the input that is wrong.
- `LineFit` holds the result of `langley_fit`.
- A [validation report](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/validation-report.json) lists the worst error of every function for both number types.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-astro-obs/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
