# pyrmathastroobs

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-astro-obs/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-astro-obs/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-astro-obs/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-astro-obs/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

This library does the sums that an observer of the night sky needs. It answers questions like these: how much of a star's light does the air take away? How long must the camera expose to get a clean picture? How big is one pixel on the sky? Amateur astronomers, students, and people who write software for telescopes use it. For example, you plan to take a picture of a faint galaxy low in the sky. You give the library the angle of the galaxy and the numbers of your camera. It tells you how much light the air takes away and how long you must expose. You can then plan the night before you go outside. Each function takes plain numbers and gives back one number or an error.

`pyrmathastroobs` is the Python package of this library. It gives you 56 functions in plain Python. You need no knowledge of Rust.

## Install

```sh
pip install pyrmathastroobs
```

- Python: version 3.11 or later.
- Platforms: Linux (x86_64 and aarch64), macOS 11.0 or later (x86_64 and arm64), and Windows (x86_64).
- The package needs no other package.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 or later) | wheels (abi3) | from PyPI, for this version |
| Any other platform that has Rust (for example FreeBSD, riscv64 or ppc64le) | source package | built from the source |
| Free-threaded Python 3.14t | wheels built with the `free-threaded` feature | built by the workflow |

Import the package in your program:

```python
import pyrmathastroobs as astro
```

For more detail, read the [install guide](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/python-wheels.md), the [notes for Python users](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/python-notes.md) and the [Python guide](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/python.md).

## Quick start

This program gets a result. It calculates the airmass and then the observed magnitude:

```python
import pyrmathastroobs as astro

zenith = 1.2  # zenith distance in radians
radius_ratio = 758.0  # planet radius / atmosphere height
airmass = astro.airmass_spherical(zenith, radius_ratio)
observed = astro.observed_magnitude(12.0, 0.2, airmass)  # 0.2 magnitudes per airmass
print(f"airmass: {airmass:.6f}")
print(f"observed magnitude: {observed:.6f}")
```

Output:

```text
airmass: 2.747780
observed magnitude: 12.549556
```

The numbers show how to call the functions. They are not data for a real night.

This program shows an error. A zenith distance of 2.0 radians is below the horizon, so the function refuses it:

```python
import pyrmathastroobs as astro

try:
    astro.airmass_plane_parallel(2.0)  # 2.0 radians is below the horizon
except astro.InvalidInputError as error:
    print("kind:", error.kind_name)
    print("name:", error.name)
    print("reason:", error.reason)
    print("is a ValueError:", isinstance(error, ValueError))
```

Output:

```text
kind: invalid_input
name: zenith
reason: must be finite, at least 0 and less than pi/2
is a ValueError: True
```

### Settings from a file and the environment

The settings of the library are one object. Its numbers have a citation, a unit and a default. The package reads two things when you import it: the file that the variable `RICEMATH_CONFIG` names, and the variables `RICEMATH_ASTROOBS_*`. It never looks for a file in a folder. The order is: defaults, file, environment, program, argument. Later layers win.

```python
import pyrmathastroobs as p

s = p.Settings.from_file("ricemath.yml")  # .yml text, or .env text for a name that ends in .env
s.dawes_coefficient = 117.0  # one attribute for each key
print(p.dawes_limit(100.0, settings=s))  # the argument wins over the module object
print(p.settings.describe()["ab_zero_point"])  # value, unit, citation and where the value came from
```

- `Settings()` holds the defaults. A key `dust_curve.r_v` is the attribute `dust_curve_r_v`; a key with a standard deviation also has an attribute that ends in `_sd`.
- `Settings.from_env()` reads the variables `RICEMATH_ASTROOBS_*`. `load_env_file(path)` applies a `.env` file and does not change `os.environ`.
- `yaml()` gives the settings as `.yml` text. `fingerprint()` gives a 64 bit number of that text. `describe()` gives the value, the standard deviation, the unit, the citation and the source of each key.
- Python only reads files and variables. The C library parses the text. A refused text raises `InvalidInputError` with the attributes `line`, `start` and `end`, and it changes nothing.
- `p.settings` is the module object. A call without `settings=` that takes its curve or constants as arguments is the call as before. The functions `ab_magnitude`, `flux_density_from_ab`, `st_magnitude`, `flux_density_from_st`, `rayleigh_optical_depth`, `dawes_limit`, `seeing_fwhm_fried` and `seeing_fwhm_power` read `p.settings`.
- The functions with a `_with` form in Rust take `settings=`. Then they do not take the curve, set or convention as arguments: write `p.dust_extinction_ratio(0.55, settings=s)`.

## Functions

### `ozone_column_from_dobson`

- **Method:** Multiplies the Dobson column by the reference number of molecules per square centimetre. The single-precision name is `ozone_column_from_dobson_f32`.

- **In plain words:** Changes Dobson units to molecules per square centimetre.

- **Call:** `ozone_column_from_dobson(dobson)`

- **Inputs:** Dobson units, finite and nonnegative.

- **Result:** Molecules per square centimetre.

- **Errors:** `InvalidInputError` for inputs outside the domain; `NoValueError` for a result that is not finite. Table calls do not extrapolate.

- **Example:** `a.ozone_column_from_dobson(1.0)` gives `2.686780111798444e+16`. Use the single-precision form of this function for single precision.

### `ozone_optical_depth`

- **Method:** Multiplies the cross section by the molecular column. The single-precision name is `ozone_optical_depth_f32`.

- **In plain words:** Gives ozone optical depth from your cross section and column.

- **Call:** `ozone_optical_depth(cross_section, dobson)`

- **Inputs:** Cross section in cm² per molecule and column in Dobson units; finite and nonnegative.

- **Result:** Dimensionless optical depth.

- **Errors:** `InvalidInputError` for inputs outside the domain; `NoValueError` for a result that is not finite. Table calls do not extrapolate.

- **Example:** `a.ozone_optical_depth(3e-21, 300.0)` gives `0.024181021006185997`. Use the single-precision form of this function for single precision.

### `ozone_extinction_magnitude`

- **Method:** Multiplies optical depth and airmass by 2.5 times log10(e). The single-precision name is `ozone_extinction_magnitude_f32`.

- **In plain words:** Gives ozone extinction in magnitudes at an airmass.

- **Call:** `ozone_extinction_magnitude(optical_depth, airmass)`

- **Inputs:** Dimensionless optical depth and airmass, finite and nonnegative.

- **Result:** Extinction in magnitudes.

- **Errors:** `InvalidInputError` for inputs outside the domain; `NoValueError` for a result that is not finite. Table calls do not extrapolate.

- **Example:** `a.ozone_extinction_magnitude(0.1, 2.0)` gives `0.21714724095162594`. Use the single-precision form of this function for single precision.

### `ozone_cross_section_interpolated`

- **Method:** Uses linear interpolation between adjacent table entries. The single-precision name is `ozone_cross_section_interpolated_f32`.

- **In plain words:** Gives a cross section at a wavelength inside your table.

- **Call:** `ozone_cross_section_interpolated(wavelengths, cross_sections, wavelength)`

- **Inputs:** Two arrays with at least two entries and equal lengths. Wavelengths are finite, positive and strictly increasing. Cross sections are finite and nonnegative in cm² per molecule. The query uses the same wavelength unit and lies inside the table.

- **Result:** Cross section in cm² per molecule.

- **Errors:** `InvalidInputError` for inputs outside the domain; `NoValueError` for a result that is not finite. Table calls do not extrapolate.

- **Example:** `a.ozone_cross_section_interpolated([500, 600], [2e-21, 4e-21], 550)` gives `2.9999999999999995e-21`. Use the single-precision form of this function for single precision.

### `ozone_optical_depth_from_table`

- **Method:** Interpolates the cross section, then multiplies it by the molecular column. The single-precision name is `ozone_optical_depth_from_table_f32`.

- **In plain words:** Gives ozone optical depth at a wavelength inside your table.

- **Call:** `ozone_optical_depth_from_table(wavelengths, cross_sections, wavelength, dobson)`

- **Inputs:** The same table and query as ozone_cross_section_interpolated, with a finite nonnegative column in Dobson units.

- **Result:** Dimensionless optical depth.

- **Errors:** `InvalidInputError` for inputs outside the domain; `NoValueError` for a result that is not finite. Table calls do not extrapolate.

- **Example:** `a.ozone_optical_depth_from_table([500, 600], [2e-21, 4e-21], 550, 300)` gives `0.024181021006185993`. Use the single-precision form of this function for single precision.



All angles are in radians. Each function has a plain name that calculates in f64, and an `_f32` name that calculates in f32. Each section below names its `_f32` form.

**Words to know**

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

**Index of the functions**

- [`airmass_plane_parallel`](#airmass_plane_parallel): Tells you how much air a star's light crosses when you treat the air as a flat sheet.
- [`airmass_spherical`](#airmass_spherical): Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet.
- [`airmass_exponential`](#airmass_exponential): Tells you how much air a star's light crosses when the air gets thinner with height, as real air does.
- [`airmass_young_irvine`](#airmass_young_irvine): Tells you how much air a star's light crosses, with the Young and Irvine formula.
- [`airmass_hardie`](#airmass_hardie): Tells you how much air a star's light crosses, with the Hardie formula.
- [`airmass_rozenberg`](#airmass_rozenberg): Tells you how much air a star's light crosses, with the Rozenberg formula.
- [`airmass_kasten_young`](#airmass_kasten_young): Tells you how much air a star's light crosses, with the Kasten and Young formula.
- [`airmass_young`](#airmass_young): Tells you how much air a star's light crosses, with the Young formula.
- [`airmass_pickering`](#airmass_pickering): Tells you how much air a star's light crosses, with the Pickering formula.
- [`observed_magnitude`](#observed_magnitude): Tells you how faint a star looks from the ground, when you know its brightness above the air.
- [`extra_atmospheric_magnitude`](#extra_atmospheric_magnitude): Tells you how bright a star is above the air, when you measured it from the ground.
- [`transmission`](#transmission): Tells you what part of the light gets through the air.
- [`extinction_from_optical_depth`](#extinction_from_optical_depth): Changes the opaqueness of the air into the extinction in magnitudes.
- [`optical_depth_from_extinction`](#optical_depth_from_extinction): Changes the extinction in magnitudes into the opaqueness of the air.
- [`langley_fit`](#langley_fit): Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky.
- [`optical_depth_power_law`](#optical_depth_power_law): Tells you how opaque the air is at one wavelength, when you know it at another wavelength and know how the opacity changes with wavelength.
- [`angstrom_exponent`](#angstrom_exponent): Finds the Angstrom exponent: the number that says how fast the opacity of the air falls when the wavelength grows.
- [`rayleigh_optical_depth`](#rayleigh_optical_depth): Tells you how much the gas molecules of the air scatter light at one wavelength and one air pressure.
- [`ab_magnitude`](#ab_magnitude): Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency.
- [`flux_density_from_ab`](#flux_density_from_ab): Gives the flux density in jansky of a source, when you know its AB magnitude.
- [`st_magnitude`](#st_magnitude): Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength.
- [`flux_density_from_st`](#flux_density_from_st): Gives the flux density per angstrom of a source, when you know its ST magnitude.
- [`flux_nu_from_lambda`](#flux_nu_from_lambda): Changes a flux density for each unit of wavelength into a flux density for each unit of frequency.
- [`flux_lambda_from_nu`](#flux_lambda_from_nu): Changes a flux density for each unit of frequency into a flux density for each unit of wavelength.
- [`zenith_distance`](#zenith_distance): Tells you how far an object is from straight overhead.
- [`parallactic_angle`](#parallactic_angle): Tells you how the up direction of the sky tilts at an object.
- [`hour_angle_at_zenith_distance`](#hour_angle_at_zenith_distance): Tells you when an object reaches a zenith distance that you choose.
- [`zenith_distance_rate`](#zenith_distance_rate): Tells you how fast the zenith distance of an object changes as the Earth turns.
- [`parallactic_angle_rate`](#parallactic_angle_rate): Tells you how fast the parallactic angle of an object changes as the Earth turns.
- [`magnitude_from_flux_ratio`](#magnitude_from_flux_ratio): Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.
- [`flux_ratio_from_magnitude`](#flux_ratio_from_magnitude): Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.
- [`magnitude_sum`](#magnitude_sum): Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.
- [`distance_modulus`](#distance_modulus): Tells you the difference between the apparent and the true brightness of a star, when you know its distance.
- [`distance_from_modulus`](#distance_from_modulus): Tells you how far away a star is, when you know its distance modulus.
- [`absolute_magnitude`](#absolute_magnitude): Tells you how bright a star would look from 10 parsec away.
- [`magnitude_per_pixel`](#magnitude_per_pixel): Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.
- [`count_rate`](#count_rate): Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.
- [`magnitude_total`](#magnitude_total): Adds the light of any number of sources and gives the magnitude of the total.
- [`surface_brightness`](#surface_brightness): Tells you how bright one unit of area of an extended object is, when you know the magnitude that falls in one pixel.
- [`apparent_magnitude`](#apparent_magnitude): Tells you how bright a star looks from Earth, when you know its true brightness and its distance.
- [`magnitude_error_from_snr`](#magnitude_error_from_snr): Tells you how wrong a magnitude can be, when you know the signal-to-noise ratio of the measurement.
- [`plate_scale`](#plate_scale): Tells you how many radians of sky fit in one unit of length on the camera sensor.
- [`angular_size`](#angular_size): Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.
- [`size_from_angle`](#size_from_angle): Tells you how long a patch of sky is on the sensor, when you know the angle.
- [`focal_plane_angle`](#focal_plane_angle): Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.
- [`focal_plane_offset`](#focal_plane_offset): Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.
- [`diffraction_limit`](#diffraction_limit): Tells you the smallest detail that a telescope can show, set by the wave nature of light.
- [`refraction_from_apparent`](#refraction_from_apparent): Tells you how much the air lifts a star, when you know where you see it.
- [`refraction_from_true`](#refraction_from_true): Tells you how much the air lifts a star, when you know where the star truly is.
- [`differential_refraction`](#differential_refraction): Tells you how far apart the air puts two colours of one star.
- [`refraction_tan_series`](#refraction_tan_series): Gives the bend of the air from a short formula with your own two coefficients.
- [`refraction_shell_from_apparent`](#refraction_shell_from_apparent): Tells you how much the air bends the light of a star, when the air is a round shell around the planet.
- [`refraction_shell_from_true`](#refraction_shell_from_true): Tells you how much the air bends the light of a star, when the air is a round shell around the planet.
- [`signal_to_noise`](#signal_to_noise): Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.
- [`exposure_time`](#exposure_time): Tells you how long to expose to reach the signal-to-noise ratio that you want.
- [`limiting_source_rate`](#limiting_source_rate): Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.
- [`signal_to_noise_ccd`](#signal_to_noise_ccd): Tells you the signal-to-noise ratio of a camera measurement.
- [`exposure_time_ccd`](#exposure_time_ccd): Tells you how long the camera must expose to reach a signal-to-noise ratio that you want.
- [`limiting_source_rate_ccd`](#limiting_source_rate_ccd): Tells you the faintest object that you can measure with a signal-to-noise ratio that you want, in a given exposure.

### `airmass_plane_parallel`

- **In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

- **Call:** `airmass_plane_parallel(zenith: float) -> float`. The form `airmass_plane_parallel_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `float` | radians | Angle from straight overhead, in radians. | At least 0 and less than pi/2 (about 1.5708). |

- **Result:** `float`. The airmass. It has no unit. It is 1 straight overhead.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `zenith` is not a finite number, is below 0, or is pi/2 or more. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is too large for the number type. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.airmass_plane_parallel(1.0)
print(result)
```

Output:

```text
1.8508157176809255
```

- **Method:** It returns 1 divided by the cosine of the zenith angle.

### `airmass_spherical`

- **In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

- **Call:** `airmass_spherical(zenith: float, radius_ratio: float) -> float`. The form `airmass_spherical_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `float` | radians | Angle from straight overhead, in radians. | From 0 to pi/2, including pi/2. |
| `radius_ratio` | `float` | none | Planet radius divided by the height of the air shell. | It has no unit. It must be above 0 and at most the largest number of the type divided by 4. Use one length unit for both lengths. |

- **Result:** `float`. The airmass. It has no unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `zenith` or `radius_ratio` is outside its range. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.airmass_spherical(1.2, 758.0)
print(result)
```

Output:

```text
2.747779547479689
```

- **Method:** It finds the length of a straight line through a round shell of air and divides it by the shell height.

### `airmass_exponential`

- **In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

- **Call:** `airmass_exponential(zenith: float, radius_ratio: float) -> float`. The form `airmass_exponential_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `float` | radians | Angle from straight overhead, in radians. | From 0 to pi/2, including pi/2. |
| `radius_ratio` | `float` | none | Planet radius divided by the scale height (the height over which the air density falls by a factor of e). | It has no unit. It must be above 0 and at most the largest number of the type divided by 4. |

- **Result:** `float`. The airmass. It has no unit. It is exactly 1 straight overhead.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `zenith` or `radius_ratio` is outside its range. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.airmass_exponential(1.2, 758.0)
print(result)
```

Output:

```text
2.7363091559317616
```

- **Method:** It adds up the air density along the ray with a numerical integral.

### `airmass_young_irvine`

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

- **Call:** `airmass_young_irvine(zenith: float) -> float`. The form `airmass_young_irvine_f32` has the same argument. It rounds the input to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `float` | radians | Angle from straight overhead, in radians (true angle). | From 0 to 80 degrees. |

- **Result:** `float`. The airmass. It has no unit. It is about 1 straight overhead (about 5.54 at 80 degrees).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `zenith` is not finite or is outside its range. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the input so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.airmass_young_irvine(1.0)
print(result)
```

Output:

```text
1.8454286916524116
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `airmass_hardie`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

- **Call:** `airmass_hardie(zenith: float) -> float`. The form `airmass_hardie_f32` has the same argument. It rounds the input to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `float` | radians | Angle from straight overhead, in radians (apparent angle). | From 0 to 85 degrees. |

- **Result:** `float`. The airmass. It has no unit. It is about 1 straight overhead (about 10.2 at 85 degrees).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `zenith` is not finite or is outside its range. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the input so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.airmass_hardie(1.0)
print(result)
```

Output:

```text
1.8466910367945852
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `airmass_rozenberg`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

- **Call:** `airmass_rozenberg(zenith: float) -> float`. The form `airmass_rozenberg_f32` has the same argument. It rounds the input to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `float` | radians | Angle from straight overhead, in radians (apparent angle). | From 0 to 90 degrees. |

- **Result:** `float`. The airmass. It has no unit. It is about 1 straight overhead (40 at 90 degrees).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `zenith` is not finite or is outside its range. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the input so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.airmass_rozenberg(1.0)
print(result)
```

Output:

```text
1.850591091566424
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `airmass_kasten_young`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

- **Call:** `airmass_kasten_young(zenith: float) -> float`. The form `airmass_kasten_young_f32` has the same argument. It rounds the input to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `float` | radians | Angle from straight overhead, in radians (apparent angle). | From 0 to 90 degrees. |

- **Result:** `float`. The airmass. It has no unit. It is about 1 straight overhead (about 37.9 at 90 degrees).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `zenith` is not finite or is outside its range. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the input so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.airmass_kasten_young(1.0)
print(result)
```

Output:

```text
1.8464711995823424
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `airmass_young`

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

- **Call:** `airmass_young(zenith: float) -> float`. The form `airmass_young_f32` has the same argument. It rounds the input to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `float` | radians | Angle from straight overhead, in radians (true angle). | From 0 to 90 degrees. |

- **Result:** `float`. The airmass. It has no unit. It is about 1 straight overhead (about 31.7 at 90 degrees).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `zenith` is not finite or is outside its range. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the input so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.airmass_young(1.0)
print(result)
```

Output:

```text
1.844542073621988
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `airmass_pickering`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

- **Call:** `airmass_pickering(zenith: float) -> float`. The form `airmass_pickering_f32` has the same argument. It rounds the input to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `float` | radians | Angle from straight overhead, in radians (apparent angle). | From 0 to 90 degrees. |

- **Result:** `float`. The airmass. It has no unit. It is about 1 straight overhead (about 38.7 at 90 degrees).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `zenith` is not finite or is outside its range. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the input so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.airmass_pickering(1.0)
print(result)
```

Output:

```text
1.8455955643769868
```

- **Method:** It evaluates a published fit of the airmass for the zenith angle.

### `observed_magnitude`

- **In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

- **Call:** `observed_magnitude(magnitude: float, coefficient: float, airmass: float) -> float`. The form `observed_magnitude_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `float` | magnitude | Brightness above the air, in magnitudes. | Any finite number. |
| `coefficient` | `float` | magnitude per airmass | Extinction in magnitudes for each unit of airmass. | Any finite number. |
| `airmass` | `float` | none | No unit. | Finite and at least 0. |

- **Result:** `float`. The magnitude seen from the ground, in magnitudes.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is not finite, or `airmass` is below 0. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.observed_magnitude(12.0, 0.2, 1.5)
print(result)
```

Output:

```text
12.3
```

- **Method:** It adds the coefficient times the airmass to the magnitude.

### `extra_atmospheric_magnitude`

- **In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

- **Call:** `extra_atmospheric_magnitude(magnitude: float, coefficient: float, airmass: float) -> float`. The form `extra_atmospheric_magnitude_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `float` | magnitude | Measured brightness, in magnitudes. | Any finite number. |
| `coefficient` | `float` | magnitude per airmass | Extinction in magnitudes for each unit of airmass. | Any finite number. |
| `airmass` | `float` | none | No unit. | Finite and at least 0. |

- **Result:** `float`. The magnitude above the air, in magnitudes.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is not finite, or `airmass` is below 0. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.extra_atmospheric_magnitude(12.3, 0.2, 1.5)
print(result)
```

Output:

```text
12.0
```

- **Method:** It subtracts the coefficient times the airmass from the magnitude.

### `transmission`

- **In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

- **Call:** `transmission(optical_depth: float, airmass: float) -> float`. The form `transmission_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `optical_depth` | `float` | none | How opaque the air is. | No unit. Finite and at least 0. |
| `airmass` | `float` | none | No unit. | Finite and at least 0. |

- **Result:** `float`. A number from 0 to 1. It has no unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `optical_depth` or `airmass` is not finite or is below 0. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.transmission(0.2, 1.5)
print(result)
```

Output:

```text
0.7408182206817178
```

- **Method:** It returns e raised to minus the optical depth times the airmass.

### `extinction_from_optical_depth`

- **In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

- **Call:** `extinction_from_optical_depth(optical_depth: float) -> float`. The form `extinction_from_optical_depth_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `optical_depth` | `float` | none | How opaque the air is. | No unit. Any finite number, also below 0. |

- **Result:** `float`. The extinction coefficient, in magnitudes for each unit of airmass.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `optical_depth` is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.extinction_from_optical_depth(0.18)
print(result)
```

Output:

```text
0.19543251685646332
```

- **Method:** It multiplies the optical depth by 2.5 times the base-10 logarithm of e.

### `optical_depth_from_extinction`

- **In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

- **Call:** `optical_depth_from_extinction(coefficient: float) -> float`. The form `optical_depth_from_extinction_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coefficient` | `float` | magnitude per airmass | Extinction in magnitudes for each unit of airmass. | Any finite number. |

- **Result:** `float`. The optical depth. It has no unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `coefficient` is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.optical_depth_from_extinction(0.2)
print(result)
```

Output:

```text
0.1842068074395237
```

- **Method:** It multiplies the coefficient by 0.4 times the natural logarithm of 10.

### `langley_fit`

- **In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

- **Call:** `langley_fit(airmass: Sequence[float], magnitude: Sequence[float]) -> LineFit`. The form `langley_fit_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `airmass` | `Sequence[float]` | none | A list of airmass values. | No unit. Finite. At least 2 values. They must not all be equal. |
| `magnitude` | `Sequence[float]` | magnitude | A list of measured magnitudes, one for each airmass value. | Finite. It must have the same length as `airmass`. |

- **Result:** A `LineFit` with a `slope` (the extinction, in magnitudes for each unit of airmass) and an `intercept` (the magnitude above the air).

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when the lists have different lengths, have fewer than 2 values, or hold a value that is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when all airmass values are equal or the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.langley_fit([1.0, 1.5, 2.0, 2.5], [12.2, 12.5, 12.8, 13.1])
print(f"slope: {result.slope:.6f}, intercept: {result.intercept:.6f}")
```

Output:

```text
slope: 0.600000, intercept: 11.600000
```

- **Method:** It fits a straight line to the points with least squares.

### `optical_depth_power_law`

- **In plain words:** Tells you how opaque the air is at one wavelength, when you know it at another wavelength and know how the opacity changes with wavelength.

- **Call:** `optical_depth_power_law(tau_ref: float, wavelength: float, wavelength_ref: float, exponent: float) -> float`. The form `optical_depth_power_law_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau_ref` | `float` | none | Optical depth at the reference wavelength. | Finite. At least 0. |
| `wavelength` | `float` | one length unit, the same for all wavelengths | Wavelength where you want the optical depth. | Finite. Above 0. |
| `wavelength_ref` | `float` | one length unit, the same for all wavelengths | Reference wavelength. | Finite. Above 0. Same unit as `wavelength`. |
| `exponent` | `float` | none | Angstrom exponent: how fast the optical depth falls when the wavelength grows. | Finite. |

- **Result:** `float`. The optical depth at `wavelength`. It has no unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is outside its limits in the Inputs table, or is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.optical_depth_power_law(0.2, 700.0, 500.0, 1.3)
print(result)
```

Output:

```text
0.12914082284940132
```

- **Method:** It scales the optical depth with the wavelength ratio to the power of minus the exponent.

### `angstrom_exponent`

- **In plain words:** Finds the Angstrom exponent: the number that says how fast the opacity of the air falls when the wavelength grows. You give the optical depth at two wavelengths.

- **Call:** `angstrom_exponent(tau_1: float, wavelength_1: float, tau_2: float, wavelength_2: float) -> float`. The form `angstrom_exponent_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau_1` | `float` | none | Optical depth at the first wavelength. | Finite. Above 0. |
| `wavelength_1` | `float` | one length unit, the same for all wavelengths | First wavelength. | Finite. Above 0. |
| `tau_2` | `float` | none | Optical depth at the second wavelength. | Finite. Above 0. |
| `wavelength_2` | `float` | one length unit, the same for all wavelengths | Second wavelength. | Finite. Above 0. Same unit as `wavelength_1`. |

- **Result:** `float`. The Angstrom exponent. It has no unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is outside its limits in the Inputs table, or is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the two wavelengths are equal, or the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.angstrom_exponent(0.2, 500.0, 0.12, 700.0)
print(result)
```

Output:

```text
1.5181806050198967
```

- **Method:** It divides the natural logarithm of the ratio of the two optical depths by the natural logarithm of the inverse ratio of the wavelengths.

### `rayleigh_optical_depth`

- **In plain words:** Tells you how much the gas molecules of the air scatter light at one wavelength and one air pressure. Short wavelengths scatter much more than long ones.

- **Call:** `rayleigh_optical_depth(tau_ref: float, wavelength: float, wavelength_ref: float, pressure: float, pressure_ref: float) -> float`. The form `rayleigh_optical_depth_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau_ref` | `float` | none | Rayleigh optical depth at the reference wavelength and the reference pressure. | Finite. At least 0. |
| `wavelength` | `float` | one length unit, the same for all wavelengths | Wavelength where you want the optical depth. | Finite. Above 0. |
| `wavelength_ref` | `float` | one length unit, the same for all wavelengths | Reference wavelength. | Finite. Above 0. Same unit as `wavelength`. |
| `pressure` | `float` | one pressure unit | Air pressure at your site. | Finite. At least 0. |
| `pressure_ref` | `float` | same as pressure | Reference air pressure. | Finite. Above 0. Same unit as `pressure`. |

- **Result:** `float`. The Rayleigh optical depth at your wavelength and pressure. It has no unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is outside its limits in the Inputs table, or is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.rayleigh_optical_depth(0.1, 400.0, 550.0, 950.0, 1013.0)
print(result)
```

Output:

```text
0.33521616447124875
```

- **Method:** It scales the optical depth with the pressure ratio and with the wavelength ratio to the power of minus 4.

### `ab_magnitude`

- **In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

- **Call:** `ab_magnitude(flux_density: float) -> float`. The form `ab_magnitude_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flux_density` | `float` | jansky | Flux density per unit of frequency, in jansky. | Finite and above 0. |

- **Result:** `float`. The AB magnitude, in magnitudes.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `flux_density` is not finite or is 0 or below. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.ab_magnitude(100.0)
print(result)
```

Output:

```text
3.9000000000000004
```

- **Method:** It subtracts 2.5 times the base-10 logarithm of the flux density from 8.90.

### `flux_density_from_ab`

- **In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

- **Call:** `flux_density_from_ab(magnitude: float) -> float`. The form `flux_density_from_ab_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `float` | magnitude | AB magnitude. | Any finite number. |

- **Result:** `float`. The flux density per unit of frequency, in jansky.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `magnitude` is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is too large or not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.flux_density_from_ab(15.0)
print(result)
```

Output:

```text
0.003630780547701011
```

- **Method:** It raises 10 to the power of 0.4 times (8.90 minus the magnitude).

### `st_magnitude`

- **In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

- **Call:** `st_magnitude(flux_density: float) -> float`. The form `st_magnitude_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flux_density` | `float` | erg s^-1 cm^-2 Å^-1 | Flux density per unit of wavelength, in erg per second per square centimetre per angstrom. | Finite and above 0. |

- **Result:** `float`. The ST magnitude, in magnitudes.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `flux_density` is not finite or is 0 or below. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.st_magnitude(1e-15)
print(result)
```

Output:

```text
16.4
```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the flux density, minus 21.10.

### `flux_density_from_st`

- **In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

- **Call:** `flux_density_from_st(magnitude: float) -> float`. The form `flux_density_from_st_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `float` | magnitude | ST magnitude. | Any finite number. |

- **Result:** `float`. The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `magnitude` is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is too large or not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.flux_density_from_st(20.0)
print(result)
```

Output:

```text
3.630780547701016e-17
```

- **Method:** It raises 10 to the power of minus 0.4 times (magnitude plus 21.10).

### `flux_nu_from_lambda`

- **In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

- **Call:** `flux_nu_from_lambda(flux_density: float, wavelength: float) -> float`. The form `flux_nu_from_lambda_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flux_density` | `float` | jansky | Per unit of wavelength, in erg per second per square centimetre per angstrom. | Any finite number, also below 0. |
| `wavelength` | `float` | angstrom | In angstrom. | Finite and above 0. |

- **Result:** `float`. The flux density per unit of frequency, in jansky.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.flux_nu_from_lambda(1e-15, 5500.0)
print(result)
```

Output:

```text
0.00100903138797441
```

- **Method:** It multiplies by the wavelength squared and a fixed unit factor.

### `flux_lambda_from_nu`

- **In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

- **Call:** `flux_lambda_from_nu(flux_density: float, wavelength: float) -> float`. The form `flux_lambda_from_nu_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `flux_density` | `float` | erg s^-1 cm^-2 Å^-1 | Per unit of frequency, in jansky. | Any finite number, also below 0. |
| `wavelength` | `float` | angstrom | In angstrom. | Finite and above 0. |

- **Result:** `float`. The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.flux_lambda_from_nu(0.001, 5500.0)
print(result)
```

Output:

```text
9.910494479338842e-16
```

- **Method:** It divides by the wavelength squared and a fixed unit factor.

### `zenith_distance`

- **In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

- **Call:** `zenith_distance(hour_angle: float, declination: float, latitude: float) -> float`. The form `zenith_distance_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hour_angle` | `float` | radians | How far the object is west of the north-south line in the sky, in radians. | Finite. West is positive. |
| `declination` | `float` | radians | The angle of the object north of the sky equator, in radians. | From minus pi/2 to pi/2. |
| `latitude` | `float` | radians | The angle of the observer north of the Earth equator, in radians. | From minus pi/2 to pi/2. |

- **Result:** `float`. The zenith distance, in radians, from 0 to pi.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is not finite or is outside its range. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.zenith_distance(0.5, 0.3, 0.7)
print(result)
```

Output:

```text
0.5887908087423126
```

- **Method:** It uses the spherical law of cosines on the triangle of the pole, the zenith and the object.

### `parallactic_angle`

- **In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

- **Call:** `parallactic_angle(hour_angle: float, declination: float, latitude: float) -> float`. The form `parallactic_angle_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hour_angle` | `float` | radians | How far the object is west of the north-south line in the sky, in radians. | Finite. West is positive. |
| `declination` | `float` | radians | The angle of the object north of the sky equator, in radians. | From minus pi/2 to pi/2. |
| `latitude` | `float` | radians | The angle of the observer north of the Earth equator, in radians. | From minus pi/2 to pi/2. |

- **Result:** `float`. The parallactic angle, in radians, from minus pi to pi.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is not finite or is outside its range. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the object is at the zenith, where the angle has no value, or when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.parallactic_angle(0.5, 0.3, 0.7)
print(result)
```

Output:

```text
0.7211783798756318
```

- **Method:** It takes the arctangent of two parts of the direction of the zenith.

### `hour_angle_at_zenith_distance`

- **In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

- **Call:** `hour_angle_at_zenith_distance(zenith: float, declination: float, latitude: float) -> float`. The form `hour_angle_at_zenith_distance_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zenith` | `float` | radians | Wanted zenith distance, in radians. | From 0 to pi. |
| `declination` | `float` | radians | The angle of the object north of the sky equator, in radians. | From minus pi/2 to pi/2. |
| `latitude` | `float` | radians | The angle of the observer north of the Earth equator, in radians. | From minus pi/2 to pi/2. |

- **Result:** `float`. The hour angle, in radians, from 0 to pi. The object also reaches that distance at the same angle on the other side, with a minus sign.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is not finite or is outside its range. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the object never reaches that zenith distance at this latitude. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.hour_angle_at_zenith_distance(1.0, 0.3, 0.7)
print(result)
```

Output:

```text
1.071395825816918
```

- **Method:** It solves the spherical law of cosines for the hour angle.

### `zenith_distance_rate`

- **In plain words:** Tells you how fast the zenith distance of an object changes as the Earth turns. Use it to see how quickly an object climbs or sinks.

- **Call:** `zenith_distance_rate(hour_angle: float, declination: float, latitude: float) -> float`. The form `zenith_distance_rate_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hour_angle` | `float` | radians | How far west of the north-south line the object is. | Finite. |
| `declination` | `float` | radians | How far north of the sky equator the object is. | From -pi/2 to pi/2. |
| `latitude` | `float` | radians | How far north of the Earth equator you are. | From -pi/2 to pi/2. |

- **Result:** `float`. The rate of change of the zenith distance, in radians for each radian of hour angle.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is outside its limits in the Inputs table, or is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the object is at the zenith, or the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.zenith_distance_rate(0.5, 0.3, 0.7)
print(result)
```

Output:

```text
0.6307801447201156
```

- **Method:** It uses the chain rule on the haversine formula of the zenith distance.

### `parallactic_angle_rate`

- **In plain words:** Tells you how fast the parallactic angle of an object changes as the Earth turns. The parallactic angle is the tilt of the up direction of the sky at the object.

- **Call:** `parallactic_angle_rate(hour_angle: float, declination: float, latitude: float) -> float`. The form `parallactic_angle_rate_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hour_angle` | `float` | radians | How far west of the north-south line the object is. | Finite. |
| `declination` | `float` | radians | How far north of the sky equator the object is. | From -pi/2 to pi/2. |
| `latitude` | `float` | radians | How far north of the Earth equator you are. | From -pi/2 to pi/2. |

- **Result:** `float`. The rate of change of the parallactic angle, in radians for each radian of hour angle.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is outside its limits in the Inputs table, or is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the direction is undefined, or the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.parallactic_angle_rate(0.5, 0.3, 0.7)
print(result)
```

Output:

```text
0.7788709749692965
```

- **Method:** It uses the chain rule on the direction components of the parallactic angle.

### `magnitude_from_flux_ratio`

- **In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

- **Call:** `magnitude_from_flux_ratio(ratio: float) -> float`. The form `magnitude_from_flux_ratio_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ratio` | `float` | none | Flux of the first source divided by flux of the second. | No unit. Finite and above 0. |

- **Result:** `float`. The magnitude of the first source minus the magnitude of the second, in magnitudes.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `ratio` is not finite or is 0 or below. Give a value that is inside the limits of the Inputs table.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.magnitude_from_flux_ratio(100.0)
print(result)
```

Output:

```text
-5.0
```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the ratio.

### `flux_ratio_from_magnitude`

- **In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

- **Call:** `flux_ratio_from_magnitude(magnitude_difference: float) -> float`. The form `flux_ratio_from_magnitude_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude_difference` | `float` | magnitude | Magnitude of the first source minus magnitude of the second, in magnitudes. | Any finite number. |

- **Result:** `float`. The flux of the first source divided by the flux of the second. No unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `magnitude_difference` is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is too large or not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.flux_ratio_from_magnitude(5.0)
print(result)
```

Output:

```text
0.009999999999999995
```

- **Method:** It raises 10 to the power of minus 0.4 times the difference.

### `magnitude_sum`

- **In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

- **Call:** `magnitude_sum(magnitude_1: float, magnitude_2: float) -> float`. The form `magnitude_sum_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude_1` | `float` | magnitude | In magnitudes. | Finite. |
| `magnitude_2` | `float` | magnitude | In magnitudes, in the same system. | Finite. |

- **Result:** `float`. The magnitude of both sources together, in magnitudes.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.magnitude_sum(12.0, 12.5)
print(result)
```

Output:

```text
11.46889349301415
```

- **Method:** It adds the two fluxes and changes the sum back into a magnitude.

### `distance_modulus`

- **In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

- **Call:** `distance_modulus(distance_pc: float) -> float`. The form `distance_modulus_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance_pc` | `float` | parsec | Distance in parsec (1 parsec is about 3.26 light years). | Finite and above 0. |

- **Result:** `float`. The distance modulus, in magnitudes.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `distance_pc` is not finite or is 0 or below. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.distance_modulus(100.0)
print(result)
```

Output:

```text
5.0
```

- **Method:** It returns 5 times the base-10 logarithm of the distance, minus 5.

### `distance_from_modulus`

- **In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

- **Call:** `distance_from_modulus(modulus: float) -> float`. The form `distance_from_modulus_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `modulus` | `float` | magnitude | Apparent magnitude minus absolute magnitude, in magnitudes. | Finite. |

- **Result:** `float`. The distance, in parsec.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `modulus` is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is too large or not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.distance_from_modulus(5.0)
print(result)
```

Output:

```text
100.00000000000001
```

- **Method:** It returns 10 raised to the power of (modulus plus 5) divided by 5.

### `absolute_magnitude`

- **In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

- **Call:** `absolute_magnitude(magnitude: float, distance_pc: float) -> float`. The form `absolute_magnitude_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `float` | magnitude | Apparent magnitude, in magnitudes. | Finite. |
| `distance_pc` | `float` | parsec | Distance in parsec. | Finite and above 0. |

- **Result:** `float`. The absolute magnitude, in magnitudes.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `magnitude` is not finite, or `distance_pc` is not finite or is 0 or below. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.absolute_magnitude(10.0, 100.0)
print(result)
```

Output:

```text
5.0
```

- **Method:** It subtracts the distance modulus from the apparent magnitude.

### `magnitude_per_pixel`

- **In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

- **Call:** `magnitude_per_pixel(surface_brightness: float, pixel_area: float) -> float`. The form `magnitude_per_pixel_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `surface_brightness` | `float` | magnitude per square arcsecond | Magnitudes for each square arcsecond. | Finite. |
| `pixel_area` | `float` | square arcseconds | Area of one pixel, in square arcseconds. | Finite and above 0. |

- **Result:** `float`. The magnitude of one pixel, in magnitudes.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `surface_brightness` is not finite, or `pixel_area` is not finite or is 0 or below. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.magnitude_per_pixel(21.0, 0.25)
print(result)
```

Output:

```text
22.505149978319906
```

- **Method:** It adds 2.5 times the base-10 logarithm of the pixel area.

### `count_rate`

- **In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

- **Call:** `count_rate(magnitude: float, zero_point: float) -> float`. The form `count_rate_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `float` | magnitude | Of the source, in magnitudes. | Finite. |
| `zero_point` | `float` | magnitude | The magnitude that gives 1 count in one time unit. | Finite. |

- **Result:** `float`. The count rate, in counts for each time unit of the zero point.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is too large or not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.count_rate(15.0, 25.0)
print(result)
```

Output:

```text
10000.00000000001
```

- **Method:** It raises 10 to the power of 0.4 times (zero point minus magnitude).

### `magnitude_total`

- **In plain words:** Adds the light of any number of sources and gives the magnitude of the total.

- **Call:** `magnitude_total(magnitudes: Sequence[float]) -> float`. The form `magnitude_total_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitudes` | `Sequence[float]` | magnitude | Magnitudes of the sources. | A sequence of floats. At least 1 value. Each finite. |

- **Result:** `float`. The total magnitude.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is outside its limits in the Inputs table, or is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.magnitude_total([12.0, 12.5, 13.0])
print(result)
```

Output:

```text
11.231760360388916
```

- **Method:** It converts each magnitude to a flux, adds the fluxes and converts the sum back with minus 2.5 times the base-10 logarithm.

### `surface_brightness`

- **In plain words:** Tells you how bright one unit of area of an extended object is, when you know the magnitude that falls in one pixel.

- **Call:** `surface_brightness(magnitude: float, pixel_area: float) -> float`. The form `surface_brightness_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `magnitude` | `float` | magnitude | Magnitude in one pixel. | Finite. |
| `pixel_area` | `float` | square arcseconds | Area of the pixel on the sky. | Finite. Above 0. |

- **Result:** `float`. The surface brightness, in magnitudes for each unit of area.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is outside its limits in the Inputs table, or is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.surface_brightness(15.0, 0.25)
print(result)
```

Output:

```text
13.494850021680094
```

- **Method:** It adds 2.5 times the base-10 logarithm of the pixel area to the magnitude.

### `apparent_magnitude`

- **In plain words:** Tells you how bright a star looks from Earth, when you know its true brightness and its distance.

- **Call:** `apparent_magnitude(absolute: float, distance_pc: float) -> float`. The form `apparent_magnitude_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `absolute` | `float` | magnitude | Absolute magnitude: how bright the star looks from 10 parsec. | Finite. |
| `distance_pc` | `float` | parsec | Distance to the star. | Finite. Above 0. |

- **Result:** `float`. The apparent magnitude.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is outside its limits in the Inputs table, or is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.apparent_magnitude(4.8, 10.0)
print(result)
```

Output:

```text
4.8
```

- **Method:** It adds the distance modulus, 5 times the base-10 logarithm of the distance in parsec, minus 5.

### `magnitude_error_from_snr`

- **In plain words:** Tells you how wrong a magnitude can be, when you know the signal-to-noise ratio of the measurement.

- **Call:** `magnitude_error_from_snr(snr: float) -> float`. The form `magnitude_error_from_snr_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `snr` | `float` | none | Signal-to-noise ratio of the measurement. | Finite. Above 0. |

- **Result:** `float`. The magnitude error, in magnitudes.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is outside its limits in the Inputs table, or is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.magnitude_error_from_snr(50.0)
print(result)
```

Output:

```text
0.02171472409516259
```

- **Method:** It divides 2.5 times the base-10 logarithm of e by the signal-to-noise ratio (first-order error propagation).

### `plate_scale`

- **In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

- **Call:** `plate_scale(focal_length: float) -> float`. The form `plate_scale_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | `float` | one length unit | Length of the telescope focus. | Finite and above 0. The result uses the same unit. |

- **Result:** `float`. Radians for each unit of length.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `focal_length` is not finite or is 0 or below. Give a value that is inside the limits of the Inputs table.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.plate_scale(2000.0)
print(result)
```

Output:

```text
0.0005
```

- **Method:** It returns 1 divided by the focal length.

### `angular_size`

- **In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

- **Call:** `angular_size(size: float, focal_length: float) -> float`. The form `angular_size_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `size` | `float` | same length unit as focal_length | Length of the pixel or sensor, centred on the axis. | Finite and at least 0. |
| `focal_length` | `float` | one length unit | In the same unit as `size`. | Finite and above 0. |

- **Result:** `float`. The angle, in radians.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `size` is not finite or is below 0, or `focal_length` is not finite or is 0 or below. Give a value that is inside the limits of the Inputs table.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.angular_size(0.01, 2000.0)
print(result)
```

Output:

```text
4.999999999989584e-06
```

- **Method:** It returns 2 times the arctangent of the size divided by twice the focal length.

### `size_from_angle`

- **In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

- **Call:** `size_from_angle(angle: float, focal_length: float) -> float`. The form `size_from_angle_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `float` | radians | In radians, at least 0 and less than pi. |  |
| `focal_length` | `float` | one length unit | Above 0. | The result uses its unit. |

- **Result:** `float`. The length on the sensor, in the unit of `focal_length`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `angle` is not finite or is outside 0 to pi, or `focal_length` is not finite or is 0 or below. Give a value that is inside the limits of the Inputs table.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.size_from_angle(1e-5, 2000.0)
print(result)
```

Output:

```text
0.020000000000166666
```

- **Method:** It returns 2 times the focal length times the tangent of half the angle.

### `focal_plane_angle`

- **In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

- **Call:** `focal_plane_angle(offset: float, focal_length: float) -> float`. The form `focal_plane_angle_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `offset` | `float` | same length unit as focal_length | Signed distance from the centre of the sensor. | Any finite number. |
| `focal_length` | `float` | one length unit | In the same unit. | Finite and above 0. |

- **Result:** `float`. The angle from the axis, in radians.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `offset` is not finite, or `focal_length` is not finite or is 0 or below. Give a value that is inside the limits of the Inputs table.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.focal_plane_angle(5.0, 2000.0)
print(result)
```

Output:

```text
0.0024999947916861977
```

- **Method:** It returns the arctangent of the offset divided by the focal length.

### `focal_plane_offset`

- **In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

- **Call:** `focal_plane_offset(angle: float, focal_length: float) -> float`. The form `focal_plane_offset_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `angle` | `float` | radians | In radians, between minus pi/2 and pi/2, not including the ends. |  |
| `focal_length` | `float` | one length unit | Above 0. | The result uses its unit. |

- **Result:** `float`. The signed distance from the centre, in the unit of `focal_length`.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `angle` is not finite or is outside the range, or `focal_length` is not finite or is 0 or below. Give a value that is inside the limits of the Inputs table.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.focal_plane_offset(1e-3, 2000.0)
print(result)
```

Output:

```text
2.0000006666669337
```

- **Method:** It returns the focal length times the tangent of the angle.

### `diffraction_limit`

- **In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

- **Call:** `diffraction_limit(wavelength: float, aperture: float) -> float`. The form `diffraction_limit_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `wavelength` | `float` | one length unit | Of the light. | Finite and above 0. |
| `aperture` | `float` | same length unit as wavelength | Diameter of the telescope opening, in the same unit as the wavelength. | Finite and above 0. |

- **Result:** `float`. The radius of the first dark ring of the blur of a point, in radians.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `wavelength` or `aperture` is not finite or is 0 or below. Give a value that is inside the limits of the Inputs table.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.diffraction_limit(5.5e-7, 0.2)
print(result)
```

Output:

```text
3.354092200989176e-06
```

- **Method:** It returns 1.22 times the wavelength divided by the aperture.

### `refraction_from_apparent`

- **In plain words:** Tells you how much the air lifts a star, when you know where you see it.

- **Call:** `refraction_from_apparent(apparent_zenith: float, index: float) -> float`. The form `refraction_from_apparent_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `apparent_zenith` | `float` | radians | Seen zenith distance, in radians, from 0 to pi/2. |  |
| `index` | `float` | none | Refractive index of the air at the ground. | No unit. At least 1 (air is about 1.0003). |

- **Result:** `float`. The size of the bend, in radians.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `apparent_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite. Give a value that is inside the limits of the Inputs table.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.refraction_from_apparent(1.0, 1.000277)
print(result)
```

Output:

```text
0.0004315469733149886
```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `refraction_from_true`

- **In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

- **Call:** `refraction_from_true(true_zenith: float, index: float) -> float`. The form `refraction_from_true_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_zenith` | `float` | radians | True zenith distance, in radians, from 0 to pi/2. |  |
| `index` | `float` | none | Refractive index of the air at the ground. | At least 1. |

- **Result:** `float`. The size of the bend, in radians.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `true_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite. Give a value that is inside the limits of the Inputs table.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.refraction_from_true(1.0, 1.000277)
print(result)
```

Output:

```text
0.00043113774256133913
```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `differential_refraction`

- **In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

- **Call:** `differential_refraction(true_zenith: float, index_1: float, index_2: float) -> float`. The form `differential_refraction_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_zenith` | `float` | radians | In radians, from 0 to pi/2. |  |
| `index_1` | `float` | none | Refractive index for the first colour. | At least 1. |
| `index_2` | `float` | none | Refractive index for the second colour. | At least 1. |

- **Result:** `float`. The difference between the two bends, in radians. It changes sign when you swap the colours.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `true_zenith` is outside its range, or an index is below 1 or not finite. Give a value that is inside the limits of the Inputs table.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.differential_refraction(1.0, 1.000277, 1.00029)
print(result)
```

Output:

```text
2.022093172553647e-05
```

- **Method:** It subtracts the two refraction values.

### `refraction_tan_series`

- **In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

- **Call:** `refraction_tan_series(apparent_zenith: float, a: float, b: float) -> float`. The form `refraction_tan_series_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `apparent_zenith` | `float` | radians | In radians, at least 0 and less than pi/2. |  |
| `a` | `float` | none | First coefficient, in radians. | Finite. |
| `b` | `float` | none | Second coefficient, in radians. | Finite. |

- **Result:** `float`. The size of the bend, in radians.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when `apparent_zenith` is outside its range, or `a` or `b` is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.refraction_tan_series(1.0, 2.9e-4, -3e-7)
print(result)
```

Output:

```text
0.00045051498362557184
```

- **Method:** It returns a times the tangent of the zenith angle plus b times its cube.

### `refraction_shell_from_apparent`

- **In plain words:** Tells you how much the air bends the light of a star, when the air is a round shell around the planet. You give the zenith angle that you see.

- **Call:** `refraction_shell_from_apparent(apparent_zenith: float, index: float, radius_ratio: float) -> float`. The form `refraction_shell_from_apparent_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `apparent_zenith` | `float` | radians | Zenith angle that you see, from straight overhead. | From 0 to pi/2, including pi/2. |
| `index` | `float` | none | Refractive index of the air shell at its base. | Finite. At least 1. |
| `radius_ratio` | `float` | none | Planet radius divided by the height of the air shell. | Above 0. Use one length unit for both lengths. |

- **Result:** `float`. The refraction: the angle between the true and the seen direction of the star, in radians.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is outside its limits in the Inputs table, or is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the ray does not leave the shell. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.refraction_shell_from_apparent(1.0, 1.000277, 758.0)
print(result)
```

Output:

```text
0.0004296073031412928
```

- **Method:** It follows the ray through a round shell with the sine rule and Snell's law.

### `refraction_shell_from_true`

- **In plain words:** Tells you how much the air bends the light of a star, when the air is a round shell around the planet. You give the true zenith angle of the star.

- **Call:** `refraction_shell_from_true(true_zenith: float, index: float, radius_ratio: float) -> float`. The form `refraction_shell_from_true_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `true_zenith` | `float` | radians | True zenith angle of the star, from straight overhead. | From 0 to pi/2, including pi/2. |
| `index` | `float` | none | Refractive index of the air shell at its base. | Finite. At least 1. |
| `radius_ratio` | `float` | none | Planet radius divided by the height of the air shell. | Above 0. Use one length unit for both lengths. |

- **Result:** `float`. The refraction: the angle between the true and the seen direction of the star, in radians.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is outside its limits in the Inputs table, or is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the ray does not leave the shell. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.refraction_shell_from_true(1.0, 1.000277, 758.0)
print(result)
```

Output:

```text
0.0004292043102455123
```

- **Method:** It solves the apparent-angle formula for the seen angle, with at most 200 halvings of an interval.

### `signal_to_noise`

- **In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

- **Call:** `signal_to_noise(source_rate: float, sky_rate: float, dark_rate: float, read_noise: float, pixels: float, exposure: float) -> float`. The form `signal_to_noise_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `source_rate` | `float` | electrons per time unit | Electrons for each time unit from the whole source. | Finite and at least 0. |
| `sky_rate` | `float` | electrons per time unit per pixel | Electrons for each pixel for each time unit from the sky. | Finite and at least 0. |
| `dark_rate` | `float` | electrons per time unit per pixel | Electrons for each pixel for each time unit from the camera heat. | Finite and at least 0. |
| `read_noise` | `float` | electrons | Electrons (rms) for each pixel from the camera read-out. | Finite and at least 0. |
| `pixels` | `float` | pixels | Number of pixels in the aperture. | A part of a pixel is allowed. Finite and above 0. |
| `exposure` | `float` | time unit of the rates | Time, in the time unit of the rates. | Finite and above 0. |

- **Result:** `float`. The signal-to-noise ratio. It has no unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is not finite or is outside its range. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when all noise and the source are 0, or the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.signal_to_noise(50.0, 10.0, 0.1, 5.0, 25.0, 60.0)
print(result)
```

Output:

```text
21.894310955064803
```

- **Method:** It divides the source count by the square root of the total variance of the counts.

### `exposure_time`

- **In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

- **Call:** `exposure_time(snr: float, source_rate: float, sky_rate: float, dark_rate: float, read_noise: float, pixels: float) -> float`. The form `exposure_time_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `snr` | `float` | none | Wanted ratio. | Finite and above 0. |
| `source_rate` | `float` | electrons per time unit | Electrons for each time unit. | Finite and above 0. |
| `sky_rate` | `float` | electrons per time unit per pixel | Electrons for each pixel for each time unit from the sky. | Finite and at least 0. |
| `dark_rate` | `float` | electrons per time unit per pixel | Electrons for each pixel for each time unit from the camera heat. | Finite and at least 0. |
| `read_noise` | `float` | electrons | Electrons (rms) for each pixel from the camera read-out. | Finite and at least 0. |
| `pixels` | `float` | pixels | Number of pixels in the aperture. | A part of a pixel is allowed. Finite and above 0. |

- **Result:** `float`. The exposure time, in the time unit of the rates.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is not finite or is outside its range. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.exposure_time(100.0, 50.0, 10.0, 0.1, 5.0, 25.0)
print(result)
```

Output:

```text
1212.0625997374573
```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the time.

### `limiting_source_rate`

- **In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

- **Call:** `limiting_source_rate(snr: float, exposure: float, sky_rate: float, dark_rate: float, read_noise: float, pixels: float) -> float`. The form `limiting_source_rate_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `snr` | `float` | none | Wanted ratio. | Finite and above 0. |
| `exposure` | `float` | time unit of the rates | Time, in the time unit of the rates. | Finite and above 0. |
| `sky_rate` | `float` | electrons per time unit per pixel | Electrons for each pixel for each time unit from the sky. | Finite and at least 0. |
| `dark_rate` | `float` | electrons per time unit per pixel | Electrons for each pixel for each time unit from the camera heat. | Finite and at least 0. |
| `read_noise` | `float` | electrons | Electrons (rms) for each pixel from the camera read-out. | Finite and at least 0. |
| `pixels` | `float` | pixels | Number of pixels in the aperture. | A part of a pixel is allowed. Finite and above 0. |

- **Result:** `float`. The source rate, in electrons for each time unit from the whole source.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is not finite or is outside its range. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.limiting_source_rate(100.0, 60.0, 10.0, 0.1, 5.0, 25.0)
print(result)
```

Output:

```text
308.6417639099296
```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the source rate.

### `signal_to_noise_ccd`

- **In plain words:** Tells you the signal-to-noise ratio of a camera measurement. It also counts the noise from the sky estimate and from the digitization of the camera.

- **Call:** `signal_to_noise_ccd(source_rate: float, sky_rate: float, dark_rate: float, read_noise: float, digitization_noise: float, pixels: float, sky_pixels: float, exposure: float) -> float`. The form `signal_to_noise_ccd_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `source_rate` | `float` | electrons per time unit | Electrons per time unit from the object. | Finite. At least 0. |
| `sky_rate` | `float` | electrons per time unit per pixel | Electrons per time unit in one pixel from the sky. | Finite. At least 0. |
| `dark_rate` | `float` | electrons per time unit per pixel | Electrons per time unit in one pixel from the camera heat. | Finite. At least 0. |
| `read_noise` | `float` | electrons | Read noise for each pixel. | Finite. At least 0. |
| `digitization_noise` | `float` | electrons | Noise from the conversion of electrons to counts, for each pixel. | Finite. At least 0. |
| `pixels` | `float` | pixels | Number of pixels that hold the object. | Finite. Above 0. |
| `sky_pixels` | `float` | pixels | Number of pixels that you use to measure the sky. | Finite. Above 0. |
| `exposure` | `float` | time unit of the rates | Exposure time. | Finite. Above 0. Same time unit as the rates. |

- **Result:** `float`. The signal-to-noise ratio. It has no unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is outside its limits in the Inputs table, or is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the noise is zero, or the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.signal_to_noise_ccd(50.0, 10.0, 0.1, 5.0, 0.3, 25.0, 200.0, 60.0)
print(result)
```

Output:

```text
20.826602008112765
```

- **Method:** It uses the CCD equation with a sky-estimate factor and the digitization noise added to the read noise.

### `exposure_time_ccd`

- **In plain words:** Tells you how long the camera must expose to reach a signal-to-noise ratio that you want. It also counts the noise from the sky estimate and from the digitization.

- **Call:** `exposure_time_ccd(snr: float, source_rate: float, sky_rate: float, dark_rate: float, read_noise: float, digitization_noise: float, pixels: float, sky_pixels: float) -> float`. The form `exposure_time_ccd_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `snr` | `float` | none | Signal-to-noise ratio that you want. | Finite. Above 0. |
| `source_rate` | `float` | electrons per time unit | Electrons per time unit from the object. | Finite. Above 0. |
| `sky_rate` | `float` | electrons per time unit per pixel | Electrons per time unit in one pixel from the sky. | Finite. At least 0. |
| `dark_rate` | `float` | electrons per time unit per pixel | Electrons per time unit in one pixel from the camera heat. | Finite. At least 0. |
| `read_noise` | `float` | electrons | Read noise for each pixel. | Finite. At least 0. |
| `digitization_noise` | `float` | electrons | Noise from the conversion of electrons to counts, for each pixel. | Finite. At least 0. |
| `pixels` | `float` | pixels | Number of pixels that hold the object. | Finite. Above 0. |
| `sky_pixels` | `float` | pixels | Number of pixels that you use to measure the sky. | Finite. Above 0. |

- **Result:** `float`. The exposure time, in the time unit of the rates.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is outside its limits in the Inputs table, or is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.exposure_time_ccd(100.0, 50.0, 10.0, 0.1, 5.0, 0.3, 25.0, 200.0)
print(result)
```

Output:

```text
1338.3590192984834
```

- **Method:** It solves the CCD equation for the exposure time with the positive root of a quadratic equation.

### `limiting_source_rate_ccd`

- **In plain words:** Tells you the faintest object that you can measure with a signal-to-noise ratio that you want, in a given exposure. It also counts the noise from the sky estimate and from the digitization.

- **Call:** `limiting_source_rate_ccd(snr: float, exposure: float, sky_rate: float, dark_rate: float, read_noise: float, digitization_noise: float, pixels: float, sky_pixels: float) -> float`. The form `limiting_source_rate_ccd_f32` has the same arguments. It rounds the inputs to f32 and calculates in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `snr` | `float` | none | Signal-to-noise ratio that you want. | Finite. Above 0. |
| `exposure` | `float` | time unit of the rates | Exposure time. | Finite. Above 0. Same time unit as the rates. |
| `sky_rate` | `float` | electrons per time unit per pixel | Electrons per time unit in one pixel from the sky. | Finite. At least 0. |
| `dark_rate` | `float` | electrons per time unit per pixel | Electrons per time unit in one pixel from the camera heat. | Finite. At least 0. |
| `read_noise` | `float` | electrons | Read noise for each pixel. | Finite. At least 0. |
| `digitization_noise` | `float` | electrons | Noise from the conversion of electrons to counts, for each pixel. | Finite. At least 0. |
| `pixels` | `float` | pixels | Number of pixels that hold the object. | Finite. Above 0. |
| `sky_pixels` | `float` | pixels | Number of pixels that you use to measure the sky. | Finite. Above 0. |

- **Result:** `float`. The faintest source rate, in electrons for each time unit.

- **Errors:**

  - `InvalidInputError` (also a `ValueError`): it happens when an input is outside its limits in the Inputs table, or is not finite. Give a value that is inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): it happens when the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```python
import pyrmathastroobs as astro

result = astro.limiting_source_rate_ccd(100.0, 60.0, 10.0, 0.1, 5.0, 0.3, 25.0, 200.0)
print(result)
```

Output:

```text
320.5006807790651
```

- **Method:** It solves the CCD equation for the source rate with the positive root of a quadratic equation.

### `dawes_limit`

- **In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).

- **Call:** `astro.dawes_limit(aperture)` or `astro.dawes_limit_f32(aperture)`.
- **F32 name:** `dawes_limit_f32`.
- **Inputs:** Aperture diameter in millimetres, finite and above 0.
- **Result:** Dawes limit in radians: 116 divided by aperture in millimetres, in arcseconds.
- **Errors:** `InvalidInputError` for non-finite or non-positive aperture.
- **Example:** `astro.dawes_limit(100.0)`.
- **Method:** Dawes' empirical relation.

### `dawes_limit`

- **In plain words:** Tells you the smallest pair of stars a telescope can just split, from the size of its opening (Dawes' empirical rule).

- **Inputs:**
  - `aperture`: diameter of the telescope opening, in millimetres. Finite and above 0.

- **Result:** The Dawes limit, the smallest angle between two stars that can just be told apart, in radians. It is 116 divided by the aperture in millimetres, in arcseconds.

- **It fails when:** Fails with `InvalidInput` when `aperture` is not finite or is 0 or below.

### `seeing_fwhm_fried`

- **In plain words:** Tells you how wide a star looks in a long exposure through turbulent air, from the air's coherence length (Fried's form).

- **Call:** `astro.seeing_fwhm_fried(wavelength, r0)` or its `_f32` form.
- **F32 name:** `seeing_fwhm_fried_f32`.

- **Inputs:**
  - `wavelength`: of the light. Finite and above 0. Same length unit as `r0`.
  - `r0`: the Fried coherence length of the air at the wavelength. Finite and above 0.

- **Result:** The full width at half maximum of the star image, in radians. It is 0.98 times `wavelength` divided by `r0`.
- **Errors:** `InvalidInputError` when either input is non-finite or non-positive.
- **Example:** `astro.seeing_fwhm_fried(5e-7, 0.1)`.
- **Method:** Fried's long-exposure seeing relation.

- **It fails when:** Fails with `InvalidInput` when `wavelength` or `r0` is not finite or is 0 or below.

### `seeing_fwhm_power`

- **In plain words:** Tells you how a measured star width at one wavelength changes at another wavelength.

- **Call:** `astro.seeing_fwhm_power(fwhm_ref, wavelength, reference_wavelength)` or its `_f32` form.
- **F32 name:** `seeing_fwhm_power_f32`.

- **Inputs:**
  - `fwhm_ref`: star width measured at the reference wavelength, in radians. Finite and above 0.
  - `wavelength`: the wavelength you want. Finite and above 0. Same unit as `reference_wavelength`.
  - `reference_wavelength`: the wavelength of the measurement. Finite and above 0.

- **Result:** The star width at `wavelength`, in radians. It scales as the wavelength to the power minus one fifth.
- **Errors:** `InvalidInputError` when any input is non-finite or non-positive.
- **Example:** `astro.seeing_fwhm_power(1e-6, 5e-7, 6e-7)`.
- **Method:** Kolmogorov wavelength scaling.

- **It fails when:** Fails with `InvalidInput` when any input is not finite or is 0 or below.

### `dust_extinction_ratio`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Gives the ratio A(lambda)/A(V) of a dust curve at one wavelength.
- **Call:** `dust_extinction_ratio(curve, wavelength_um, r_v)`
- **Inputs:** Curve number (0 CCM 1989, 1 CCM with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar of Gordon 2003), wavelength in micrometre, and R_V (total to selective extinction).
- **Result:** Dimensionless ratio of the extinction at the wavelength to the extinction in V.
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.dust_extinction_ratio(0, 0.55, 3.1)` gives `0.9988500031135108`.

### `dust_extinction_coefficient`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Gives the extinction A(lambda)/E(B-V) of a dust curve at one wavelength.
- **Call:** `dust_extinction_coefficient(curve, wavelength_um, r_v)`
- **Inputs:** Same as `dust_extinction_ratio`.
- **Result:** Dimensionless: magnitudes of extinction for each magnitude of E(B-V).
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.dust_extinction_coefficient(0, 0.55, 3.1)` gives `3.0964350096518833`.

### `dust_extinction_magnitude`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Gives the extinction in magnitudes at one wavelength for a colour excess.
- **Call:** `dust_extinction_magnitude(curve, wavelength_um, r_v, colour_excess)`
- **Inputs:** Same as `dust_extinction_ratio`, then the colour excess E(B-V) in magnitudes.
- **Result:** Extinction in magnitudes.
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.dust_extinction_magnitude(0, 0.55, 3.1, 0.3)` gives `0.928930502895565`.

### `flux_corrected_for_extinction`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Gives the flux that a source would have without the dust extinction.
- **Call:** `flux_corrected_for_extinction(flux, extinction_magnitude)`
- **Inputs:** A flux in any unit and an extinction in magnitudes.
- **Result:** The corrected flux, in the unit of the input.
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.flux_corrected_for_extinction(10.0, 0.5)` gives `15.848931924611136`.

### `colour_excess_from_line_ratio`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Gives E(B-V) from an observed line ratio, for example the Balmer decrement.
- **Call:** `colour_excess_from_line_ratio(observed_ratio, intrinsic_ratio, k_numerator, k_denominator)`
- **Inputs:** Observed ratio, intrinsic ratio, and the curve values k at the two lines.
- **Result:** Colour excess E(B-V) in magnitudes.
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.colour_excess_from_line_ratio(3.5, 2.86, 3.33, 2.53)` gives `-0.27406878506635185`.

### `stellar_colour_excess`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Gives the stellar colour excess from the nebular one.
- **Call:** `stellar_colour_excess(nebular_colour_excess, stellar_to_nebular)`
- **Inputs:** The nebular E(B-V) in magnitudes and the stellar to nebular ratio.
- **Result:** Stellar E(B-V) in magnitudes.
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.stellar_colour_excess(0.4, 0.44)` gives `0.17600000000000002`.

### `air_refractivity`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Gives n - 1 of air for a vacuum wavelength.
- **Call:** `air_refractivity(air_set, vacuum_wavelength)`
- **Inputs:** Air set (0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999) and the vacuum wavelength in angstrom.
- **Result:** Dimensionless n - 1.
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.air_refractivity(0, 5500.0)` gives `0.00027783763542930603`.

### `air_wavelength_from_vacuum`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Changes a vacuum wavelength into the wavelength in air.
- **Call:** `air_wavelength_from_vacuum(air_set, vacuum_wavelength)`
- **Inputs:** Air set as above, vacuum wavelength in angstrom.
- **Result:** Wavelength in air, in angstrom.
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.air_wavelength_from_vacuum(0, 5500.0)` gives `5498.472317452845`.

### `vacuum_wavelength_from_air`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Changes a wavelength in air into the vacuum wavelength.
- **Call:** `vacuum_wavelength_from_air(air_set, air_wavelength)`
- **Inputs:** Air set as above, air wavelength in angstrom.
- **Result:** Vacuum wavelength in angstrom.
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.vacuum_wavelength_from_air(0, 5500.0)` gives `5501.528090573992`.

### `velocity_from_redshift`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Gives a velocity from a redshift in one of three conventions.
- **Call:** `velocity_from_redshift(convention, redshift)`
- **Inputs:** Convention (0 radio, 1 optical, 2 relativistic) and the redshift.
- **Result:** Velocity in km/s.
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.velocity_from_redshift(2, 0.1)` gives `28487.066144796383`.

### `redshift_from_velocity`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Gives a redshift from a velocity in one of three conventions.
- **Call:** `redshift_from_velocity(convention, velocity_km_s)`
- **Inputs:** Convention as above and the velocity in km/s.
- **Result:** Dimensionless redshift.
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.redshift_from_velocity(2, 1000.0)` gives `0.003341222805847168`.

### `velocity_from_wavelength`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Gives a velocity from an observed and a rest wavelength.
- **Call:** `velocity_from_wavelength(convention, wavelength, rest_wavelength)`
- **Inputs:** Convention as above, observed and rest wavelength in angstrom.
- **Result:** Velocity in km/s.
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.velocity_from_wavelength(1, 6570.0, 6562.8)` gives `328.90011848600375`.

### `line_width_km_s`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Changes a line width into km/s.
- **Call:** `line_width_km_s(width, wavelength)`
- **Inputs:** Width and wavelength in one unit.
- **Result:** Width in km/s.
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.line_width_km_s(2.0, 6562.8)` gives `91.36114402389224`.

### `line_width_intrinsic`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Removes the instrument width from an observed line width.
- **Call:** `line_width_intrinsic(observed_width, instrumental_width)`
- **Inputs:** Both widths in one unit; the observed width is not smaller than the instrument width.
- **Result:** Intrinsic width in the unit of the inputs.
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.line_width_intrinsic(5.0, 3.0)` gives `4.0`.

### `k_correction_power_law`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Gives the K-correction of a power-law spectrum.
- **Call:** `k_correction_power_law(redshift, spectral_index)`
- **Inputs:** Redshift and the spectral index.
- **Result:** K-correction in magnitudes.
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.k_correction_power_law(0.5, -0.7)` gives `-0.13206844429176096`.

### `log10_nu_l_nu`

- **Method:** Calls the Rust function of the same name for dust curves and spectrum conventions. There is no single-precision form.
- **In plain words:** Gives the log10 of nu L_nu in erg/s from a flux density.
- **Call:** `log10_nu_l_nu(flux_density_jy, wavelength, luminosity_distance_pc)`
- **Inputs:** Flux density in Jy, wavelength in angstrom, luminosity distance in parsec.
- **Result:** log10 of nu L_nu in erg/s.
- **Errors:** `InvalidInputError` for inputs outside the domain or an unknown number for the curve, set or convention; `NoValueError` for a result that is not finite.
- **Example:** `a.log10_nu_l_nu(0.001, 5500.0, 100000000.0)` gives `42.81436896790005`.

### Dust and spectrum functions

These 16 functions take `float` numbers and have no single-precision form. A first argument named `curve`, `air_set` or `convention` is a whole number. The block below calls each one and shows its output:

```python
import pyrmathastroobs as astro

print(astro.dust_extinction_ratio(0, 0.55, 3.1))
print(astro.dust_extinction_coefficient(0, 0.55, 3.1))
print(astro.dust_extinction_magnitude(0, 0.55, 3.1, 0.3))
print(astro.flux_corrected_for_extinction(10.0, 0.5))
print(astro.colour_excess_from_line_ratio(3.5, 2.86, 3.33, 2.53))
print(astro.stellar_colour_excess(0.4, 0.44))
print(astro.air_refractivity(0, 5500.0))
print(astro.air_wavelength_from_vacuum(0, 5500.0))
print(astro.vacuum_wavelength_from_air(0, 5500.0))
print(astro.velocity_from_redshift(2, 0.1))
print(astro.redshift_from_velocity(2, 1000.0))
print(astro.velocity_from_wavelength(1, 6570.0, 6562.8))
print(astro.line_width_km_s(2.0, 6562.8))
print(astro.line_width_intrinsic(5.0, 3.0))
print(astro.k_correction_power_law(0.5, -0.7))
print(astro.log10_nu_l_nu(0.001, 5500.0, 100000000.0))
```

Output:

```text
0.9988500031135108
3.0964350096518833
0.928930502895565
15.848931924611136
-0.27406878506635185
0.17600000000000002
0.00027783763542930603
5498.472317452845
5501.528090573992
28487.066144796383
0.003341222805847168
328.90011848600375
91.36114402389224
4.0
-0.13206844429176096
42.81436896790005
```

## Same names with measured values

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/numbers-with-an-uncertainty.md): when to use it, warnings, and unavailable outputs.

Each function that takes real numbers also takes a measured value in place of a number. Use the same name and the same order of arguments. A measured value is an object with a number `nominal` and a number `std_dev` (the standard deviation), and with `-`, `+` and `*` that work with plain numbers. This program uses a small class for one measured value. In your own program you can use the type of your uncertainty package.

```python
import pyrmathastroobs as astro


class Measured:
    def __init__(self, nominal, std_dev):
        self.nominal = nominal
        self.std_dev = std_dev

    def __sub__(self, number):
        return Measured(self.nominal - number, self.std_dev)

    def __radd__(self, number):
        return Measured(number + self.nominal, self.std_dev)

    def __rmul__(self, number):
        return Measured(number * self.nominal, abs(number) * self.std_dev)


plain = astro.airmass_spherical(1.2, 758.0)
measured = astro.airmass_spherical(Measured(1.2, 0.001), 758.0)
print(f"plain:    {plain:.6f}")
print(f"measured: {measured.nominal:.6f} +/- {measured.std_dev:.6f}")
```

Output:

```text
plain:    2.747780
measured: 2.747780 +/- 0.006998
```

Plain calls do not change. A call with plain numbers gives the same `float` with the same bits as before, and the package does not look at `nominal` or `std_dev` for it. The `nominal` of a measured result has the same bits as the plain call.

- If you use one measured value in two calls and subtract the results, the `std_dev` of the difference follows the shared input and not two independent values. For this, the type of the measured value must give `covariance(other)`.
- An input that is not valid raises the same error class as a plain call, for example `InvalidInputError`, and it names the input. A `std_dev` that is negative, infinite or not a number is also an error.
- An input within two standard deviations of a limit or of a corner gives the result and a `NearLimitWarning` that names the input.
- Where the result has a jump close to the input, a function with one result raises `NoValueError` and gives a reason.
- `langley_fit`, `magnitude_total`, `ozone_cross_section_interpolated` and `ozone_optical_depth_from_table` take sequences. They do not take measured values.

## Errors

A function raises an exception when it cannot give a result. Catch the exception that you can handle:

```python
import pyrmathastroobs as astro

try:
    astro.langley_fit([1.0, 1.0], [12.0, 12.1])
except astro.InvalidInputError as error:
    print("bad input:", error.name, error.position)
except astro.NoValueError as error:
    print("no value:", error.reason)
except astro.AstroObsError as error:
    print("other library error:", error.kind_name)
```

Output:

```text
no value: airmass must have nonzero centered variance
```

These classes exist:

- `AstroObsError`: the base class of all errors of a calculation (built-in base: `Exception`).
- `InvalidInputError`: an input is outside its limits. It is also a `ValueError`.
- `NoValueError`: the inputs are valid, but no finite result exists. It is also an `ArithmeticError`.
- `NullPointerError`: the library got a missing value. Report this error as a fault.
- `PanicError`: the library stopped on an internal fault. Report this error as a fault.
- `UnknownError`: the error has a kind that the package does not know.
- `LibraryNotFoundError`: the package cannot find its compiled library. It is an `OSError`, not an `AstroObsError`. Install a wheel for your platform.

An `AstroObsError` has these attributes:

- `status`, `kind` and `kind_name`: the code of the error and its name.
- `name`: the name of the input that is wrong.
- `reason`: the cause, in words.
- `position`, `expected`, `found`, `index`, `expected_value` and `found_value`: more detail. Each can be `None`.

A call with a missing argument raises `TypeError`.

## Number types

The same name chooses the form from its real inputs. Plain `float` inputs keep the
same double precision calculation. Integer inputs and `fractions.Fraction` inputs
use the ratio form. Exact methods return a `Fraction`; other methods return a float.
If a float is mixed with integers or fractions, the call uses double precision.
An integer must fit exactly in a float in that case, or the call raises an error.
Booleans are refused. C ratios use signed 64-bit numerators and denominators;
values or exact results outside that range raise an error. A zero denominator is an error.

```python
from fractions import Fraction
import pyrmathastroobs as astro

print(astro.plate_scale(2.0))  # float
print(astro.plate_scale(2))  # integer
print(astro.plate_scale(Fraction(3, 2)))  # ratio
```

Output:

```text
0.5
1/2
2/3
```

When all real inputs are `numpy.float32`, the call uses the f32 form and returns
its result widened to a Python float. The package does not import numpy for you.
The existing names that end in `_f32` still work without numpy.

```python
import numpy as np
import pyrmathastroobs as astro

print(astro.plate_scale(np.float32(2)))
```

Output:

```text
0.5
```

List inputs keep their float and f32 forms. `langley_fit`, `magnitude_total`,
`ozone_cross_section_interpolated` and `ozone_optical_depth_from_table` have no
ratio or integer array ABI. Integers in their lists are checked before float
conversion. Settings forms use the existing `settings=` argument.
The [form omissions](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/python-number-form-omissions.md)
name each catalogue entry that the present binding cannot carry and explain why.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/validation-report.json) lists the test results of the functions that have reference values. The tests compare each result with a reference value that mpmath calculates with 60 digits. Many cases also compare with numpy or scipy. About a quarter of the cases are bad inputs that must give an error.

The report gives one number for each function and each number type: the largest error. The error is the distance between the result and the reference, divided by the machine epsilon (the smallest step of the number type) and by a scale for how much the function can amplify a small input error. A value of 1 means one step of the number type. The largest value in the report is 10.460, for `st_magnitude` in f64.

The report does not cover a function that has no reference values of its own.

## Release notes

The newest release is first. The list shows what a user of Python can see.

- **0.1.2 (2026-12-14)**:
  - New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
  - No change to the functions or their results.
- **First release on PyPI**. Its install line is in the Install section.
  - Results have the same bits as the Rust library.
  - It is safe to use from many threads.
  - It has type hints and a guide with a checked example.

The full list of changes is in the [CHANGELOG](https://github.com/ricemath/ricemath-astro-obs/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-astro-obs/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
