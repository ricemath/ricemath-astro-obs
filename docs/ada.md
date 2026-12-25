# ricemath_astro_obs for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

## In plain words

This library does the sums that an observer of the night sky needs. It tells you how much air a star's light crosses, how much the air dims it, how bright a star looks in magnitudes, where it stands in the sky, how big it looks in a telescope and how long the camera must expose. The Ada package gives you the same functions as the Rust library. It is written in Ada 2022 and needs no other library. A call never raises an exception for a bad input: it returns an error value.

## Install

The crate is not in the Alire index yet. Use a copy of this repository. With Alire, add the crate from the copy. The crate name is the name in `ada/alire.toml`:

```sh
alr with ricemath_astro_obs --use=path/to/ricemath-astro-obs/ada
```

Or use `gprbuild`. Add the project file to your own project file:

```ada
with "path/to/ricemath-astro-obs/ada/ricemath_astro_obs.gpr";
```

Use a compiler with Ada 2022 support (GNAT 13 or newer). To build and run the tests, use `gprbuild -P ada/tests/ricemath_astro_obs_tests.gpr` (the tests need AUnit).

## How to call a function

Each unit is a generic package. You choose the number type when you instantiate it. Use `Float` or `Long_Float`. The call returns a `Result` record. When `Ok` is true, `Value` holds the answer. When `Ok` is false, `Failure` holds the error, and `Message (Failure)` gives its text.

```ada
package Air is new Ricemath_Astro_Obs.Airmass (Long_Float);
R : constant Air.Result := Air.Airmass_Plane_Parallel (0.5);
```

Units: every angle is in radians. Airmass, optical depth, transmission and flux ratios have no unit. Extinction is in magnitudes per airmass. Wavelengths in one call share one unit.

## Errors

`Invalid_Input` means that one input is not allowed. It names the input and the reason. `No_Value` means that the inputs are allowed but the answer is not a finite number. `Message (Failure)` gives the text, for example `invalid input zenith: must be finite, at least 0 and less than pi/2`.

## Example

The program below is `ada/examples/doc_example.adb`. A test keeps this code and its output equal to the files.

<!-- example code of ada/examples/doc_example.adb -->
```ada
with Ada.Long_Float_Text_IO;
with Ricemath_Astro_Obs;
with Ricemath_Astro_Obs.Airmass;
with Ricemath_Astro_Obs.Extinction;
with Ricemath_Astro_Obs.Snr;

package body Doc_Example is
   package Air is new Ricemath_Astro_Obs.Airmass (Long_Float);
   package Ext is new Ricemath_Astro_Obs.Extinction (Long_Float);
   package Noise is new Ricemath_Astro_Obs.Snr (Long_Float);

   function Image (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Value, Aft => 6, Exp => 0);
      for I in Buffer'Range loop
         if Buffer (I) /= ' ' then
            return Buffer (I .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Image;

   procedure Run is
      Pi_Half : constant Long_Float := 1.5707963267948966;
      Zenith  : constant Long_Float := 1.0;
      Air_Res : constant Air.Result := Air.Airmass_Plane_Parallel (Zenith);
      Obs_Res : constant Ext.Result :=
        Ext.Observed_Magnitude (12.0, 0.2, Air_Res.Value);
      Snr_Res : constant Noise.Result :=
        Noise.Signal_To_Noise (1000.0, 50.0, 1.0, 5.0, 10.0, 60.0);
      Bad_Res : constant Air.Result := Air.Airmass_Plane_Parallel (Pi_Half);
   begin
      if Air_Res.Ok then
         Write ("airmass at zenith 1.0 rad: " & Image (Air_Res.Value));
      end if;
      if Obs_Res.Ok then
         Write ("observed magnitude: " & Image (Obs_Res.Value));
      end if;
      if Snr_Res.Ok then
         Write ("signal to noise: " & Image (Snr_Res.Value));
      end if;
      if not Bad_Res.Ok then
         Write ("error: " & Ricemath_Astro_Obs.Message (Bad_Res.Failure));
      end if;
   end Run;
end Doc_Example;
```

Output:

<!-- expected output of ada/examples/example.adb -->
```text
airmass at zenith 1.0 rad: 1.850816
observed magnitude: 12.370163
signal to noise: 199.062193
error: invalid input zenith: must be finite, at least 0 and less than pi/2
```

## Dust and spectrum functions

The package `Ricemath_Astro_Obs.Dust` has `Dust_Extinction_Ratio`, `Dust_Extinction_Coefficient`, `Dust_Extinction_Magnitude`, `Flux_Corrected_For_Extinction`, `Colour_Excess_From_Line_Ratio` and `Stellar_Colour_Excess`. Each of the first three and the last has a form with `_With` that takes a `Settings_Record`. `Curve (Id)` gives a cited curve and `Curve (Settings)` gives the curve of a settings record.

The package `Ricemath_Astro_Obs.Spectrum` has `Air_Refractivity`, `Air_Wavelength_From_Vacuum`, `Vacuum_Wavelength_From_Air`, `Velocity_From_Redshift`, `Redshift_From_Velocity`, `Velocity_From_Wavelength`, `Line_Width_Km_S`, `Line_Width_Intrinsic`, `K_Correction_Power_Law` and `Log10_Nu_L_Nu`. The first three and the two velocity and redshift functions have a form with `_With`. `Air_Set (Id)` gives a cited air set and `Air_Set (Settings)` gives the set of a settings record. Both packages are generic in the float type and give a `Result`: a value, or an error that names the input. There is no form with an uncertainty for these functions yet. The tests are in `ada/tests/spectrum_dust_tests.adb`; the spectrum rows of `tests/data/spectrum.tsv` match within 1e-13.

## Tolerances

The stop rules and the test bounds use `Real'Model_Epsilon`, the machine epsilon of the type, as the
Rust code uses `EPSILON`. The attribute `Real'Epsilon` is not used: it follows the declared digits of
the type, so it is 8 times the machine epsilon for `Float` and 4 times for `Long_Float`. The gate fails
when a file in `ada/` uses `'Epsilon`.

## Functions

### `Refraction_From_Apparent`

**In plain words:** Tells you how much the air lifts a star, when you know where you see it.

**Ada call:** in package `Ricemath_Astro_Obs.Refraction`.

```ada
function Refraction_From_Apparent (Apparent_Zenith : Real; Index : Real) return Result;
```

**Parameters and units:**
- `apparent_zenith`: the seen angle from straight overhead, in radians. From 0 to pi/2.
- `index`: the refractive index of the air at the observer. Finite and at least 1.

**Result:** The refraction, in radians (true zenith distance minus apparent zenith distance). It is 0 at the zenith or with an index of 1.

**Errors:** `InvalidInput` names `apparent_zenith` or `index` (first wrong input). `NoValue` when index times sin(z) is above 1 (no ray) or the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Refraction_From_Apparent (Apparent_Zenith => 0.7, Index => 1.000293);
--  R.Value = 2.46816153333283E-04 (Long_Float)
```

### `Refraction_From_True`

**In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

**Ada call:** in package `Ricemath_Astro_Obs.Refraction`.

```ada
function Refraction_From_True (True_Zenith : Real; Index : Real) return Result;
```

**Parameters and units:**
- `true_zenith`: the true angle from straight overhead, in radians. From 0 to pi/2.
- `index`: the refractive index of the air at the observer. Finite and at least 1.

**Result:** The refraction, in radians. It is 0 at the zenith or with an index of 1.

**Errors:** `InvalidInput` names `true_zenith` or `index`. `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Refraction_From_True (True_Zenith => 0.7, Index => 1.000293);
--  R.Value = 2.46692579874991E-04 (Long_Float)
```

### `Differential_Refraction`

**In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

**Ada call:** in package `Ricemath_Astro_Obs.Refraction`.

```ada
function Differential_Refraction (True_Zenith : Real; Index_1 : Real; Index_2 : Real) return Result;
```

**Parameters and units:**
- `true_zenith`: the true angle from straight overhead, in radians. From 0 to pi/2.
- `index_1`, `index_2`: the two refractive indexes. Finite and at least 1.

**Result:** The refraction at `index_2` minus the one at `index_1`, in radians. It is 0 at the zenith or when the indexes are equal.

**Errors:** `InvalidInput` names `true_zenith`, `index_1` or `index_2`, in this order. `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Differential_Refraction (True_Zenith => 0.7, Index_1 => 1.000293, Index_2 => 1.0003);
--  R.Value = 5.89128531701532E-06 (Long_Float)
```

### `Refraction_Tan_Series`

**In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

**Ada call:** in package `Ricemath_Astro_Obs.Refraction`.

```ada
function Refraction_Tan_Series (Apparent_Zenith : Real; A : Real; B : Real) return Result;
```

**Parameters and units:**
- `apparent_zenith`: the seen angle from straight overhead, in radians. At least 0 and less than pi/2.
- `a`, `b`: the two coefficients of the series, in radians. Finite.

**Result:** The refraction t (a + b t^2) with t = tan(z), in radians.

**Errors:** `InvalidInput` names `apparent_zenith`, `a` or `b`. `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Refraction_Tan_Series (Apparent_Zenith => 0.7, A => 0.000291, B => -0.0000003);
--  R.Value = 2.44926650339098E-04 (Long_Float)
```

### `Refraction_Shell_From_Apparent`

**In plain words:** Tells you how much the air bends the light, when the air is a round shell of equal density, from the angle that you see.

**Ada call:** in package `Ricemath_Astro_Obs.Refraction`.

```ada
function Refraction_Shell_From_Apparent (Apparent_Zenith : Real; Index : Real; Radius_Ratio : Real) return Result;
```

**Parameters and units:**
- `apparent_zenith`: the seen angle from straight overhead, in radians. From 0 to pi/2.
- `index`: the refractive index at the observer. Finite and at least 1.
- `radius_ratio`: the radius of the observer over the thickness of the shell. Finite, above 0, at most a quarter of the largest value.

**Result:** The refraction, in radians. It is 0 at the zenith or with an index of 1.

**Errors:** `InvalidInput` names `apparent_zenith`, `index` or `radius_ratio`. `NoValue` when the sine at the shell top is above 1 or the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Refraction_Shell_From_Apparent (Apparent_Zenith => 0.7, Index => 1.000293, Radius_Ratio => 800.0);
--  R.Value = 2.46290001447318E-04 (Long_Float)
```

### `Refraction_Shell_From_True`

**In plain words:** Tells you how much the air bends the light, when the air is a round shell of equal density, from the true angle of the object.

**Ada call:** in package `Ricemath_Astro_Obs.Refraction`.

```ada
function Refraction_Shell_From_True (True_Zenith : Real; Index : Real; Radius_Ratio : Real) return Result;
```

**Parameters and units:**
- `true_zenith`: the true angle from straight overhead, in radians. From 0 to pi/2.
- `index`: the refractive index at the observer. Finite and at least 1.
- `radius_ratio`: the radius of the observer over the thickness of the shell. Finite, above 0, at most a quarter of the largest value.

**Result:** The refraction, in radians, found by at most 200 bisection steps. It is 0 at the zenith or with an index of 1.

**Errors:** `InvalidInput` names `true_zenith`, `index` or `radius_ratio`. `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Refraction_Shell_From_True (True_Zenith => 0.7, Index => 1.000293, Radius_Ratio => 800.0);
--  R.Value = 2.46167171382594E-04 (Long_Float)
```

The `Refraction` package has `Measured` overloads of its functions; see the section on numbers with an uncertainty below.

Not in this language: dawes_limit, seeing_fwhm_fried, seeing_fwhm_power

### `Airmass_Plane_Parallel`

**In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

**Ada call:** in package `Ricemath_Astro_Obs.Airmass`.

```ada
function Airmass_Plane_Parallel (Zenith : Real) return Result;
```

**Parameters and units:**
- `zenith`: angle from straight overhead, in radians. At least 0 and less than pi/2 (about 1.5708).

**Result:** The airmass. It has no unit. It is 1 straight overhead.

**Errors:** Fails with `InvalidInput` when `zenith` is not a finite number, is below 0, or is pi/2 or more. Fails with `NoValue` when the result is too large for the number type.

**Example:**

```ada
R : constant Inst.Result := Inst.Airmass_Plane_Parallel (Zenith => 0.5);
```

### `Airmass_Spherical`

**In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

**Ada call:** in package `Ricemath_Astro_Obs.Airmass`.

```ada
function Airmass_Spherical (Zenith : Real; Radius_Ratio : Real) return Result;
```

**Parameters and units:**
- `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including pi/2.
- `radius_ratio`: planet radius divided by the height of the air shell. It has no unit. It must be above 0 and at most the largest number of the type divided by 4. Use one length unit for both lengths.

**Result:** The airmass. It has no unit.

**Errors:** Fails with `InvalidInput` when `zenith` or `radius_ratio` is outside its range. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Airmass_Spherical (Zenith => 0.5, Radius_Ratio => 800.0);
```

### `Airmass_Young_Irvine`

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

**Ada call:** in package `Ricemath_Astro_Obs.Airmass`.

```ada
function Airmass_Young_Irvine (Zenith : Real) return Result;
```

**Parameters and units:**
- `zenith`: angle from straight overhead, in radians. From 0 to 80 degrees, including both.

**Result:** The airmass. It has no unit.

**Errors:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Airmass_Young_Irvine (Zenith => 0.5);
```

### `Airmass_Hardie`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

**Ada call:** in package `Ricemath_Astro_Obs.Airmass`.

```ada
function Airmass_Hardie (Zenith : Real) return Result;
```

**Parameters and units:**
- `zenith`: angle from straight overhead, in radians. From 0 to 85 degrees, including both.

**Result:** The airmass. It has no unit.

**Errors:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Airmass_Hardie (Zenith => 0.5);
```

### `Airmass_Rozenberg`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

**Ada call:** in package `Ricemath_Astro_Obs.Airmass`.

```ada
function Airmass_Rozenberg (Zenith : Real) return Result;
```

**Parameters and units:**
- `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including both.

**Result:** The airmass. It has no unit.

**Errors:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Airmass_Rozenberg (Zenith => 0.5);
```

### `Airmass_Kasten_Young`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

**Ada call:** in package `Ricemath_Astro_Obs.Airmass`.

```ada
function Airmass_Kasten_Young (Zenith : Real) return Result;
```

**Parameters and units:**
- `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including both.

**Result:** The airmass. It has no unit.

**Errors:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Airmass_Kasten_Young (Zenith => 0.5);
```

### `Airmass_Young`

**In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

**Ada call:** in package `Ricemath_Astro_Obs.Airmass`.

```ada
function Airmass_Young (Zenith : Real) return Result;
```

**Parameters and units:**
- `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including both.

**Result:** The airmass. It has no unit.

**Errors:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Airmass_Young (Zenith => 0.5);
```

### `Airmass_Pickering`

**In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

**Ada call:** in package `Ricemath_Astro_Obs.Airmass`.

```ada
function Airmass_Pickering (Zenith : Real) return Result;
```

**Parameters and units:**
- `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including both.

**Result:** The airmass. It has no unit.

**Errors:** Fails with `InvalidInput` when `zenith` is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Airmass_Pickering (Zenith => 0.5);
```

### `Airmass_Exponential`

**In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

**Ada call:** in package `Ricemath_Astro_Obs.Chapman`.

```ada
function Airmass_Exponential (Zenith : Real; Radius_Ratio : Real) return Result;
```

**Parameters and units:**
- `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including pi/2.
- `radius_ratio`: planet radius divided by the scale height (the height over which the air density falls by a factor of e). It has no unit. It must be above 0 and at most the largest number of the type divided by 4.

**Result:** The airmass. It has no unit. It is exactly 1 straight overhead.

**Errors:** Fails with `InvalidInput` when `zenith` or `radius_ratio` is outside its range. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Airmass_Exponential (Zenith => 0.5, Radius_Ratio => 800.0);
```

### `Observed_Magnitude`

**In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

**Ada call:** in package `Ricemath_Astro_Obs.Extinction`.

```ada
function Observed_Magnitude (Magnitude : Real; Coefficient : Real; Airmass : Real) return Result;
```

**Parameters and units:**
- `magnitude`: brightness above the air, in magnitudes. Any finite number.
- `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.
- `airmass`: no unit. Finite and at least 0.

**Result:** The magnitude seen from the ground, in magnitudes.

**Errors:** Fails with `InvalidInput` when an input is not finite, or `airmass` is below 0. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Observed_Magnitude (Magnitude => 12.0, Coefficient => 0.2, Airmass => 1.5);
```

### `Extra_Atmospheric_Magnitude`

**In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

**Ada call:** in package `Ricemath_Astro_Obs.Extinction`.

```ada
function Extra_Atmospheric_Magnitude (Magnitude : Real; Coefficient : Real; Airmass : Real) return Result;
```

**Parameters and units:**
- `magnitude`: measured brightness, in magnitudes. Any finite number.
- `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.
- `airmass`: no unit. Finite and at least 0.

**Result:** The magnitude above the air, in magnitudes.

**Errors:** Fails with `InvalidInput` when an input is not finite, or `airmass` is below 0. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Extra_Atmospheric_Magnitude (Magnitude => 12.0, Coefficient => 0.2, Airmass => 1.5);
```

### `Transmission`

**In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

**Ada call:** in package `Ricemath_Astro_Obs.Extinction`.

```ada
function Transmission (Optical_Depth : Real; Airmass : Real) return Result;
```

**Parameters and units:**
- `optical_depth`: how opaque the air is. No unit. Finite and at least 0.
- `airmass`: no unit. Finite and at least 0.

**Result:** A number from 0 to 1. It has no unit.

**Errors:** Fails with `InvalidInput` when `optical_depth` or `airmass` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Transmission (Optical_Depth => 0.1, Airmass => 1.5);
```

### `Extinction_From_Optical_Depth`

**In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

**Ada call:** in package `Ricemath_Astro_Obs.Extinction`.

```ada
function Extinction_From_Optical_Depth (Optical_Depth : Real) return Result;
```

**Parameters and units:**
- `optical_depth`: how opaque the air is. No unit. Any finite number, also below 0.

**Result:** The extinction coefficient, in magnitudes for each unit of airmass.

**Errors:** Fails with `InvalidInput` when `optical_depth` is not finite. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Extinction_From_Optical_Depth (Optical_Depth => 0.1);
```

### `Optical_Depth_From_Extinction`

**In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

**Ada call:** in package `Ricemath_Astro_Obs.Extinction`.

```ada
function Optical_Depth_From_Extinction (Coefficient : Real) return Result;
```

**Parameters and units:**
- `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.

**Result:** The optical depth. It has no unit.

**Errors:** Fails with `InvalidInput` when `coefficient` is not finite. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Optical_Depth_From_Extinction (Coefficient => 0.2);
```

### `Langley_Fit`

**In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

**Ada call:** in package `Ricemath_Astro_Obs.Extinction`.

```ada
function Langley_Fit (Airmass : Real_Array; Magnitude : Real_Array) return Fit_Result;
```

**Parameters and units:**
- `airmass`: a list of airmass values. No unit. Finite. At least 2 values. They must not all be equal.
- `magnitude`: a list of measured magnitudes, one for each airmass value. Finite. It must have the same length as `airmass`.

**Result:** A `LineFit` with a `slope` (the extinction, in magnitudes for each unit of airmass) and an `intercept` (the magnitude above the air).

**Errors:** Fails with `InvalidInput` when the lists have different lengths, have fewer than 2 values, or hold a value that is not finite. Fails with `NoValue` when all airmass values are equal or the result is not finite.

**Example:**

```ada
R : constant Inst.Fit_Result := Inst.Langley_Fit (Airmass => (1.0, 1.5, 2.0), Magnitude => (1.0, 1.5, 2.0));
```

### `Optical_Depth_Power_Law`

**In plain words:** Formula: tau_ref exp (-(a ln (w / w_ref))).

**Ada call:** in package `Ricemath_Astro_Obs.Extinction`.

```ada
function Optical_Depth_Power_Law (Tau_Ref : Real; Wavelength : Real; Wavelength_Ref : Real; Exponent : Real) return Result;
```

**Parameters and units:** all parameters have type `Real`, the number type of the instance unless noted. Units: Formula: tau_ref exp (-(a ln (w / w_ref))). Errors, in order: "tau_ref" not finite or below 0; "wavelength", "wavelength_ref" not finite or not above 0; "exponent" not finite; No_Value.

**Result:** a `Result` record with the value when `Ok` is true.

**Errors:** `Invalid_Input` names the first input that is not allowed. `No_Value` means that the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Optical_Depth_Power_Law (Tau_Ref => 1.0, Wavelength => 5500.0, Wavelength_Ref => 5500.0, Exponent => 1.0);
```

### `Angstrom_Exponent`

**In plain words:** Formula: ln (tau_1 / tau_2) / ln (w_2 / w_1).

**Ada call:** in package `Ricemath_Astro_Obs.Extinction`.

```ada
function Angstrom_Exponent (Tau_1 : Real; Wavelength_1 : Real; Tau_2 : Real; Wavelength_2 : Real) return Result;
```

**Parameters and units:** all parameters have type `Real`, the number type of the instance unless noted. Units: Formula: ln (tau_1 / tau_2) / ln (w_2 / w_1). Errors, in order: "tau_1", "wavelength_1", "tau_2", "wavelength_2" when not finite or not above 0; No_Value when the result is not finite.

**Result:** a `Result` record with the value when `Ok` is true.

**Errors:** `Invalid_Input` names the first input that is not allowed. `No_Value` means that the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Angstrom_Exponent (Tau_1 => 1.0, Wavelength_1 => 1.0, Tau_2 => 1.0, Wavelength_2 => 1.0);
```

### `Rayleigh_Optical_Depth`

**In plain words:** Formula: tau_ref (p / p_ref) (w_ref / w)^4.

**Ada call:** in package `Ricemath_Astro_Obs.Extinction`.

```ada
function Rayleigh_Optical_Depth (Tau_Ref : Real; Wavelength : Real; Wavelength_Ref : Real; Pressure : Real; Pressure_Ref : Real) return Result;
```

**Parameters and units:** all parameters have type `Real`, the number type of the instance unless noted. Units: Formula: tau_ref (p / p_ref) (w_ref / w)^4. Errors, in order: "tau_ref" not finite or below 0; "wavelength", "wavelength_ref" not above 0; "pressure" not finite or below 0; "pressure_ref" not above 0; No_Value when the result is not finite.

**Result:** a `Result` record with the value when `Ok` is true.

**Errors:** `Invalid_Input` names the first input that is not allowed. `No_Value` means that the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Rayleigh_Optical_Depth (Tau_Ref => 1.0, Wavelength => 5500.0, Wavelength_Ref => 5500.0, Pressure => 1.0, Pressure_Ref => 1.0);
```

### `AB_Magnitude`

**In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

**Ada call:** in package `Ricemath_Astro_Obs.Flux_Density`.

```ada
function AB_Magnitude (Flux_Density : Real) return Result;
```

**Parameters and units:**
- `flux_density`: flux density per unit of frequency, in jansky. Finite and above 0.

**Result:** The AB magnitude, in magnitudes.

**Errors:** Fails with `InvalidInput` when `flux_density` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.AB_Magnitude (Flux_Density => 1.0);
```

### `Flux_Density_From_AB`

**In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

**Ada call:** in package `Ricemath_Astro_Obs.Flux_Density`.

```ada
function Flux_Density_From_AB (Magnitude : Real) return Result;
```

**Parameters and units:**
- `magnitude`: AB magnitude. Any finite number.

**Result:** The flux density per unit of frequency, in jansky.

**Errors:** Fails with `InvalidInput` when `magnitude` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Flux_Density_From_AB (Magnitude => 12.0);
```

### `ST_Magnitude`

**In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

**Ada call:** in package `Ricemath_Astro_Obs.Flux_Density`.

```ada
function ST_Magnitude (Flux_Density : Real) return Result;
```

**Parameters and units:**
- `flux_density`: flux density per unit of wavelength, in erg per second per square centimetre per angstrom. Finite and above 0.

**Result:** The ST magnitude, in magnitudes.

**Errors:** Fails with `InvalidInput` when `flux_density` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.ST_Magnitude (Flux_Density => 1.0);
```

### `Flux_Density_From_ST`

**In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

**Ada call:** in package `Ricemath_Astro_Obs.Flux_Density`.

```ada
function Flux_Density_From_ST (Magnitude : Real) return Result;
```

**Parameters and units:**
- `magnitude`: ST magnitude. Any finite number.

**Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

**Errors:** Fails with `InvalidInput` when `magnitude` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Flux_Density_From_ST (Magnitude => 12.0);
```

### `Flux_Nu_From_Lambda`

**In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

**Ada call:** in package `Ricemath_Astro_Obs.Flux_Density`.

```ada
function Flux_Nu_From_Lambda (Flux_Density : Real; Wavelength : Real) return Result;
```

**Parameters and units:**
- `flux_density`: per unit of wavelength, in erg per second per square centimetre per angstrom. Any finite number, also below 0.
- `wavelength`: in angstrom. Finite and above 0.

**Result:** The flux density per unit of frequency, in jansky.

**Errors:** Fails with `InvalidInput` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Flux_Nu_From_Lambda (Flux_Density => 1.0, Wavelength => 5500.0);
```

### `Flux_Lambda_From_Nu`

**In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

**Ada call:** in package `Ricemath_Astro_Obs.Flux_Density`.

```ada
function Flux_Lambda_From_Nu (Flux_Density : Real; Wavelength : Real) return Result;
```

**Parameters and units:**
- `flux_density`: per unit of frequency, in jansky. Any finite number, also below 0.
- `wavelength`: in angstrom. Finite and above 0.

**Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

**Errors:** Fails with `InvalidInput` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Flux_Lambda_From_Nu (Flux_Density => 1.0, Wavelength => 5500.0);
```

### `Zenith_Distance`

**In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

**Ada call:** in package `Ricemath_Astro_Obs.Horizon`.

```ada
function Zenith_Distance (Hour_Angle : Real; Declination : Real; Latitude : Real) return Result;
```

**Parameters and units:**
- `hour_angle`: how far the object is west of the north-south line in the sky, in radians. Finite. West is positive.
- `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
- `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.

**Result:** The zenith distance, in radians, from 0 to pi.

**Errors:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Zenith_Distance (Hour_Angle => 0.4, Declination => 0.3, Latitude => 0.7);
```

### `Parallactic_Angle`

**In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

**Ada call:** in package `Ricemath_Astro_Obs.Horizon`.

```ada
function Parallactic_Angle (Hour_Angle : Real; Declination : Real; Latitude : Real) return Result;
```

**Parameters and units:**
- `hour_angle`: how far the object is west of the north-south line in the sky, in radians. Finite. West is positive.
- `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
- `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.

**Result:** The parallactic angle, in radians, from minus pi to pi.

**Errors:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the object is at the zenith, where the angle has no value, or when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Parallactic_Angle (Hour_Angle => 0.4, Declination => 0.3, Latitude => 0.7);
```

### `Hour_Angle_At_Zenith_Distance`

**In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

**Ada call:** in package `Ricemath_Astro_Obs.Horizon`.

```ada
function Hour_Angle_At_Zenith_Distance (Zenith : Real; Declination : Real; Latitude : Real) return Result;
```

**Parameters and units:**
- `zenith`: wanted zenith distance, in radians. From 0 to pi.
- `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
- `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.

**Result:** The hour angle, in radians, from 0 to pi. The object also reaches that distance at the same angle on the other side, with a minus sign.

**Errors:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the object never reaches that zenith distance at this latitude.

**Example:**

```ada
R : constant Inst.Result := Inst.Hour_Angle_At_Zenith_Distance (Zenith => 0.5, Declination => 0.3, Latitude => 0.7);
```

### `Zenith_Distance_Rate`

**In plain words:** dz/dH = cos p cos d sin (H/2) cos (H/2) / sqrt (hav z (1 - hav z)).

**Ada call:** in package `Ricemath_Astro_Obs.Horizon`.

```ada
function Zenith_Distance_Rate (Hour_Angle : Real; Declination : Real; Latitude : Real) return Result;
```

**Parameters and units:** all parameters have type `Real`, the number type of the instance unless noted. Units: dz/dH = cos p cos d sin (H/2) cos (H/2) / sqrt (hav z (1 - hav z)). Units: radians per radian. Errors: the input errors above; No_Value at the zenith (hav z = 0).

**Result:** a `Result` record with the value when `Ok` is true.

**Errors:** `Invalid_Input` names the first input that is not allowed. `No_Value` means that the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Zenith_Distance_Rate (Hour_Angle => 0.4, Declination => 0.3, Latitude => 0.7);
```

### `Parallactic_Angle_Rate`

**In plain words:** dq/dH = (x dy - y dx) / (x^2 + y^2), with x and y the arguments of the atan2 of Parallactic_Angle.

**Ada call:** in package `Ricemath_Astro_Obs.Horizon`.

```ada
function Parallactic_Angle_Rate (Hour_Angle : Real; Declination : Real; Latitude : Real) return Result;
```

**Parameters and units:** all parameters have type `Real`, the number type of the instance unless noted. Units: dq/dH = (x dy - y dx) / (x^2 + y^2), with x and y the arguments of the atan2 of Parallactic_Angle. Units: radians per radian. Errors: the input errors above; No_Value when x and y are 0.

**Result:** a `Result` record with the value when `Ok` is true.

**Errors:** `Invalid_Input` names the first input that is not allowed. `No_Value` means that the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Parallactic_Angle_Rate (Hour_Angle => 0.4, Declination => 0.3, Latitude => 0.7);
```

### `Magnitude_From_Flux_Ratio`

**In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

**Ada call:** in package `Ricemath_Astro_Obs.Magnitude`.

```ada
function Magnitude_From_Flux_Ratio (Ratio : Real) return Result;
```

**Parameters and units:**
- `ratio`: flux of the first source divided by flux of the second. No unit. Finite and above 0.

**Result:** The magnitude of the first source minus the magnitude of the second, in magnitudes.

**Errors:** Fails with `InvalidInput` when `ratio` is not finite or is 0 or below.

**Example:**

```ada
R : constant Inst.Result := Inst.Magnitude_From_Flux_Ratio (Ratio => 2.0);
```

### `Flux_Ratio_From_Magnitude`

**In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

**Ada call:** in package `Ricemath_Astro_Obs.Magnitude`.

```ada
function Flux_Ratio_From_Magnitude (Magnitude_Difference : Real) return Result;
```

**Parameters and units:**
- `magnitude_difference`: magnitude of the first source minus magnitude of the second, in magnitudes. Any finite number.

**Result:** The flux of the first source divided by the flux of the second. No unit.

**Errors:** Fails with `InvalidInput` when `magnitude_difference` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Flux_Ratio_From_Magnitude (Magnitude_Difference => 1.0);
```

### `Magnitude_Sum`

**In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

**Ada call:** in package `Ricemath_Astro_Obs.Magnitude`.

```ada
function Magnitude_Sum (Magnitude_1 : Real; Magnitude_2 : Real) return Result;
```

**Parameters and units:**
- `magnitude_1`: in magnitudes. Finite.
- `magnitude_2`: in magnitudes, in the same system. Finite.

**Result:** The magnitude of both sources together, in magnitudes.

**Errors:** Fails with `InvalidInput` when an input is not finite. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Magnitude_Sum (Magnitude_1 => 1.0, Magnitude_2 => 1.0);
```

### `Distance_Modulus`

**In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

**Ada call:** in package `Ricemath_Astro_Obs.Magnitude`.

```ada
function Distance_Modulus (Distance_Pc : Real) return Result;
```

**Parameters and units:**
- `distance_pc`: distance in parsec (1 parsec is about 3.26 light years). Finite and above 0.

**Result:** The distance modulus, in magnitudes.

**Errors:** Fails with `InvalidInput` when `distance_pc` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Distance_Modulus (Distance_Pc => 1.0);
```

### `Distance_From_Modulus`

**In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

**Ada call:** in package `Ricemath_Astro_Obs.Magnitude`.

```ada
function Distance_From_Modulus (Modulus : Real) return Result;
```

**Parameters and units:**
- `modulus`: apparent magnitude minus absolute magnitude, in magnitudes. Finite.

**Result:** The distance, in parsec.

**Errors:** Fails with `InvalidInput` when `modulus` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Distance_From_Modulus (Modulus => 1.0);
```

### `Absolute_Magnitude`

**In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

**Ada call:** in package `Ricemath_Astro_Obs.Magnitude`.

```ada
function Absolute_Magnitude (Magnitude : Real; Distance_Pc : Real) return Result;
```

**Parameters and units:**
- `magnitude`: apparent magnitude, in magnitudes. Finite.
- `distance_pc`: distance in parsec. Finite and above 0.

**Result:** The absolute magnitude, in magnitudes.

**Errors:** Fails with `InvalidInput` when `magnitude` is not finite, or `distance_pc` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Absolute_Magnitude (Magnitude => 12.0, Distance_Pc => 1.0);
```

### `Magnitude_Per_Pixel`

**In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

**Ada call:** in package `Ricemath_Astro_Obs.Magnitude`.

```ada
function Magnitude_Per_Pixel (Surface_Brightness : Real; Pixel_Area : Real) return Result;
```

**Parameters and units:**
- `surface_brightness`: magnitudes for each square arcsecond. Finite.
- `pixel_area`: area of one pixel, in square arcseconds. Finite and above 0.

**Result:** The magnitude of one pixel, in magnitudes.

**Errors:** Fails with `InvalidInput` when `surface_brightness` is not finite, or `pixel_area` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Magnitude_Per_Pixel (Surface_Brightness => 1.0, Pixel_Area => 1.0);
```

### `Count_Rate`

**In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

**Ada call:** in package `Ricemath_Astro_Obs.Magnitude`.

```ada
function Count_Rate (Magnitude : Real; Zero_Point : Real) return Result;
```

**Parameters and units:**
- `magnitude`: of the source, in magnitudes. Finite.
- `zero_point`: the magnitude that gives 1 count in one time unit. Finite.

**Result:** The count rate, in counts for each time unit of the zero point.

**Errors:** Fails with `InvalidInput` when an input is not finite. Fails with `NoValue` when the result is too large or not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Count_Rate (Magnitude => 12.0, Zero_Point => 1.0);
```

### `Surface_Brightness`

**In plain words:** m + 2.5 log10(area).

**Ada call:** in package `Ricemath_Astro_Obs.Magnitude`.

```ada
function Surface_Brightness (Magnitude : Real; Pixel_Area : Real) return Result;
```

**Parameters and units:** all parameters have type `Real`, the number type of the instance unless noted. Units: m + 2.5 log10(area). Magnitudes and arcsec^2 in, mag/arcsec^2 out.

**Result:** a `Result` record with the value when `Ok` is true.

**Errors:** `Invalid_Input` names the first input that is not allowed. `No_Value` means that the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Surface_Brightness (Magnitude => 12.0, Pixel_Area => 1.0);
```

### `Apparent_Magnitude`

**In plain words:** M + (5 log10(d) - 5).

**Ada call:** in package `Ricemath_Astro_Obs.Magnitude`.

```ada
function Apparent_Magnitude (Absolute : Real; Distance_Pc : Real) return Result;
```

**Parameters and units:** all parameters have type `Real`, the number type of the instance unless noted. Units: M + (5 log10(d) - 5). Magnitudes and parsecs in, magnitudes out.

**Result:** a `Result` record with the value when `Ok` is true.

**Errors:** `Invalid_Input` names the first input that is not allowed. `No_Value` means that the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Apparent_Magnitude (Absolute => 1.0, Distance_Pc => 1.0);
```

### `Magnitude_Error_From_Snr`

**In plain words:** 2.5 log10(e)/snr mag.

**Ada call:** in package `Ricemath_Astro_Obs.Magnitude`.

```ada
function Magnitude_Error_From_Snr (Snr : Real) return Result;
```

**Parameters and units:** all parameters have type `Real`, the number type of the instance unless noted. Units: 2.5 log10(e)/snr mag. Unitless snr; errors as above.

**Result:** a `Result` record with the value when `Ok` is true.

**Errors:** `Invalid_Input` names the first input that is not allowed. `No_Value` means that the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Magnitude_Error_From_Snr (Snr => 50.0);
```

### `Magnitude_Total`

**In plain words:** lo - g log10(e) ln(1+s), s sums exp(-c (m-lo)), skipping one lo.

**Ada call:** in package `Ricemath_Astro_Obs.Magnitude`.

```ada
function Magnitude_Total (Magnitudes : Real_Array) return Result;
```

**Parameters and units:** all parameters have type `Real`, the number type of the instance unless noted. Units: lo - g log10(e) ln(1+s), s sums exp(-c (m-lo)), skipping one lo. Inputs and result are magnitudes in the same system.

**Result:** a `Result` record with the value when `Ok` is true.

**Errors:** `Invalid_Input` names the first input that is not allowed. `No_Value` means that the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Magnitude_Total (Magnitudes => (1.0, 1.5, 2.0));
```

### `Plate_Scale`

**In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

**Ada call:** in package `Ricemath_Astro_Obs.Platescale`.

```ada
function Plate_Scale (Focal_Length : Real) return Result;
```

**Parameters and units:**
- `focal_length`: length of the telescope focus. Finite and above 0. The result uses the same unit.

**Result:** Radians for each unit of length.

**Errors:** Fails with `InvalidInput` when `focal_length` is not finite or is 0 or below.

**Example:**

```ada
R : constant Inst.Result := Inst.Plate_Scale (Focal_Length => 2000.0);
```

### `Angular_Size`

**In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

**Ada call:** in package `Ricemath_Astro_Obs.Platescale`.

```ada
function Angular_Size (Size : Real; Focal_Length : Real) return Result;
```

**Parameters and units:**
- `size`: length of the pixel or sensor, centred on the axis. Finite and at least 0.
- `focal_length`: in the same unit as `size`. Finite and above 0.

**Result:** The angle, in radians.

**Errors:** Fails with `InvalidInput` when `size` is not finite or is below 0, or `focal_length` is not finite or is 0 or below.

**Example:**

```ada
R : constant Inst.Result := Inst.Angular_Size (Size => 1.0, Focal_Length => 2000.0);
```

### `Size_From_Angle`

**In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

**Ada call:** in package `Ricemath_Astro_Obs.Platescale`.

```ada
function Size_From_Angle (Angle : Real; Focal_Length : Real) return Result;
```

**Parameters and units:**
- `angle`: in radians, at least 0 and less than pi.
- `focal_length`: above 0. The result uses its unit.

**Result:** The length on the sensor, in the unit of `focal_length`.

**Errors:** Fails with `InvalidInput` when `angle` is not finite or is outside 0 to pi, or `focal_length` is not finite or is 0 or below.

**Example:**

```ada
R : constant Inst.Result := Inst.Size_From_Angle (Angle => 1.0, Focal_Length => 2000.0);
```

### `Focal_Plane_Angle`

**In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

**Ada call:** in package `Ricemath_Astro_Obs.Platescale`.

```ada
function Focal_Plane_Angle (Offset : Real; Focal_Length : Real) return Result;
```

**Parameters and units:**
- `offset`: signed distance from the centre of the sensor. Any finite number.
- `focal_length`: in the same unit. Finite and above 0.

**Result:** The angle from the axis, in radians.

**Errors:** Fails with `InvalidInput` when `offset` is not finite, or `focal_length` is not finite or is 0 or below.

**Example:**

```ada
R : constant Inst.Result := Inst.Focal_Plane_Angle (Offset => 1.0, Focal_Length => 2000.0);
```

### `Focal_Plane_Offset`

**In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

**Ada call:** in package `Ricemath_Astro_Obs.Platescale`.

```ada
function Focal_Plane_Offset (Angle : Real; Focal_Length : Real) return Result;
```

**Parameters and units:**
- `angle`: in radians, between minus pi/2 and pi/2, not including the ends.
- `focal_length`: above 0. The result uses its unit.

**Result:** The signed distance from the centre, in the unit of `focal_length`.

**Errors:** Fails with `InvalidInput` when `angle` is not finite or is outside the range, or `focal_length` is not finite or is 0 or below.

**Example:**

```ada
R : constant Inst.Result := Inst.Focal_Plane_Offset (Angle => 1.0, Focal_Length => 2000.0);
```

### `Diffraction_Limit`

**In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

**Ada call:** in package `Ricemath_Astro_Obs.Platescale`.

```ada
function Diffraction_Limit (Wavelength : Real; Aperture : Real) return Result;
```

**Parameters and units:**
- `wavelength`: of the light. Finite and above 0.
- `aperture`: diameter of the telescope opening, in the same unit as the wavelength. Finite and above 0.

**Result:** The radius of the first dark ring of the blur of a point, in radians.

**Errors:** Fails with `InvalidInput` when `wavelength` or `aperture` is not finite or is 0 or below.

**Example:**

```ada
R : constant Inst.Result := Inst.Diffraction_Limit (Wavelength => 5500.0, Aperture => 1.0);
```

### `Signal_To_Noise`

**In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

**Ada call:** in package `Ricemath_Astro_Obs.Snr`.

```ada
function Signal_To_Noise (Source_Rate : Real; Sky_Rate : Real; Dark_Rate : Real; Read_Noise : Real; Pixels : Real; Exposure : Real) return Result;
```

**Parameters and units:**
- `source_rate`: electrons for each time unit from the whole source. Finite and at least 0.
- `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
- `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
- `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
- `pixels`: number of pixels in the aperture. A part of a pixel is allowed. Finite and above 0.
- `exposure`: time, in the time unit of the rates. Finite and above 0.

**Result:** The signal-to-noise ratio. It has no unit.

**Errors:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when all noise and the source are 0, or the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Signal_To_Noise (Source_Rate => 1000.0, Sky_Rate => 50.0, Dark_Rate => 1.0, Read_Noise => 5.0, Pixels => 10.0, Exposure => 60.0);
```

### `Exposure_Time`

**In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

**Ada call:** in package `Ricemath_Astro_Obs.Snr`.

```ada
function Exposure_Time (Snr : Real; Source_Rate : Real; Sky_Rate : Real; Dark_Rate : Real; Read_Noise : Real; Pixels : Real) return Result;
```

**Parameters and units:**
- `snr`: wanted ratio. Finite and above 0.
- `source_rate`: electrons for each time unit. Finite and above 0.
- `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
- `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
- `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
- `pixels`: number of pixels in the aperture. A part of a pixel is allowed. Finite and above 0.

**Result:** The exposure time, in the time unit of the rates.

**Errors:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Exposure_Time (Snr => 50.0, Source_Rate => 1000.0, Sky_Rate => 50.0, Dark_Rate => 1.0, Read_Noise => 5.0, Pixels => 10.0);
```

### `Limiting_Source_Rate`

**In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

**Ada call:** in package `Ricemath_Astro_Obs.Snr`.

```ada
function Limiting_Source_Rate (Snr : Real; Exposure : Real; Sky_Rate : Real; Dark_Rate : Real; Read_Noise : Real; Pixels : Real) return Result;
```

**Parameters and units:**
- `snr`: wanted ratio. Finite and above 0.
- `exposure`: time, in the time unit of the rates. Finite and above 0.
- `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
- `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
- `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
- `pixels`: number of pixels in the aperture. A part of a pixel is allowed. Finite and above 0.

**Result:** The source rate, in electrons for each time unit from the whole source.

**Errors:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Limiting_Source_Rate (Snr => 50.0, Exposure => 60.0, Sky_Rate => 50.0, Dark_Rate => 1.0, Read_Noise => 5.0, Pixels => 10.0);
```

### `Signal_To_Noise_Ccd`

**In plain words:** Forward ratio with n*(1+n/nB), hypot(R,G); dimensionless; errors above.

**Ada call:** in package `Ricemath_Astro_Obs.Snr`.

```ada
function Signal_To_Noise_Ccd (Source_Rate : Real; Sky_Rate : Real; Dark_Rate : Real; Read_Noise : Real; Digitization_Noise : Real; Pixels : Real; Sky_Pixels : Real; Exposure : Real) return Result;
```

**Parameters and units:** all parameters have type `Real`, the number type of the instance unless noted. Units: Forward ratio with n*(1+n/nB), hypot(R,G); dimensionless; errors above.

**Result:** a `Result` record with the value when `Ok` is true.

**Errors:** `Invalid_Input` names the first input that is not allowed. `No_Value` means that the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Signal_To_Noise_Ccd (Source_Rate => 1000.0, Sky_Rate => 50.0, Dark_Rate => 1.0, Read_Noise => 5.0, Digitization_Noise => 0.3, Pixels => 10.0, Sky_Pixels => 1000.0, Exposure => 60.0);
```

### `Exposure_Time_Ccd`

**In plain words:** Exposure inverse with n*(1+n/nB), hypot(R,G); time units; errors above.

**Ada call:** in package `Ricemath_Astro_Obs.Snr`.

```ada
function Exposure_Time_Ccd (Snr : Real; Source_Rate : Real; Sky_Rate : Real; Dark_Rate : Real; Read_Noise : Real; Digitization_Noise : Real; Pixels : Real; Sky_Pixels : Real) return Result;
```

**Parameters and units:** all parameters have type `Real`, the number type of the instance unless noted. Units: Exposure inverse with n*(1+n/nB), hypot(R,G); time units; errors above.

**Result:** a `Result` record with the value when `Ok` is true.

**Errors:** `Invalid_Input` names the first input that is not allowed. `No_Value` means that the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Exposure_Time_Ccd (Snr => 50.0, Source_Rate => 1000.0, Sky_Rate => 50.0, Dark_Rate => 1.0, Read_Noise => 5.0, Digitization_Noise => 0.3, Pixels => 10.0, Sky_Pixels => 1000.0);
```

### `Limiting_Source_Rate_Ccd`

**In plain words:** Rate inverse with n*(1+n/nB), hypot(R,G); electrons/time; errors above.

**Ada call:** in package `Ricemath_Astro_Obs.Snr`.

```ada
function Limiting_Source_Rate_Ccd (Snr : Real; Exposure : Real; Sky_Rate : Real; Dark_Rate : Real; Read_Noise : Real; Digitization_Noise : Real; Pixels : Real; Sky_Pixels : Real) return Result;
```

**Parameters and units:** all parameters have type `Real`, the number type of the instance unless noted. Units: Rate inverse with n*(1+n/nB), hypot(R,G); electrons/time; errors above.

**Result:** a `Result` record with the value when `Ok` is true.

**Errors:** `Invalid_Input` names the first input that is not allowed. `No_Value` means that the result is not finite.

**Example:**

```ada
R : constant Inst.Result := Inst.Limiting_Source_Rate_Ccd (Snr => 50.0, Exposure => 60.0, Sky_Rate => 50.0, Dark_Rate => 1.0, Read_Noise => 5.0, Digitization_Noise => 0.3, Pixels => 10.0, Sky_Pixels => 1000.0);
```

## Numbers with an uncertainty

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/numbers-with-an-uncertainty.md): when to use it, warnings, and unavailable outputs.

Plain calls come first and do not change: `Dawes_Limit (100.0)` returns the same `Result` as before.

The same names also take `Measured` inputs (a `Value` and a `Std_Dev`) from the package `Unc` of the instance, in the plain argument order. The deviation has the unit of its input. The result is a `Propagated` record with `Value`, `Std_Dev`, the `Gradient` and a note. Inputs are uncorrelated unless you pass a `Correlation` matrix.

Every function that has a `_u` or `_propagate` form in the C header has a `Measured` overload in `ada/`. The gate runs `python3 -I tests/test_bdd_ada_uncertain_coverage.py` and fails with the name of each function that has none. The functions are: `AB_Magnitude`, `Absolute_Magnitude`, `Airmass_Exponential`, `Airmass_Plane_Parallel`, `Airmass_Spherical`, `Angstrom_Exponent`, `Angular_Size`, `Apparent_Magnitude`, `Count_Rate`, `Dawes_Limit`, `Differential_Refraction`, `Diffraction_Limit`, `Distance_From_Modulus`, `Distance_Modulus`, `Exposure_Time`, `Exposure_Time_Ccd`, `Extinction_From_Optical_Depth`, `Extra_Atmospheric_Magnitude`, `Flux_Density_From_AB`, `Flux_Density_From_ST`, `Flux_Lambda_From_Nu`, `Flux_Nu_From_Lambda`, `Flux_Ratio_From_Magnitude`, `Focal_Plane_Angle`, `Focal_Plane_Offset`, `Hour_Angle_At_Zenith_Distance`, `Limiting_Source_Rate`, `Limiting_Source_Rate_Ccd`, `Magnitude_Error_From_Snr`, `Magnitude_From_Flux_Ratio`, `Magnitude_Per_Pixel`, `Magnitude_Sum`, `Observed_Magnitude`, `Optical_Depth_From_Extinction`, `Optical_Depth_Power_Law`, `Ozone_Column_From_Dobson`, `Ozone_Extinction_Magnitude`, `Ozone_Optical_Depth`, `Parallactic_Angle`, `Parallactic_Angle_Rate`, `Plate_Scale`, `Rayleigh_Optical_Depth`, `Refraction_From_Apparent`, `Refraction_From_True`, `Refraction_Shell_From_Apparent`, `Refraction_Shell_From_True`, `Refraction_Tan_Series`, `ST_Magnitude`, `Seeing_Fwhm_Fried`, `Seeing_Fwhm_Power`, `Signal_To_Noise`, `Signal_To_Noise_Ccd`, `Size_From_Angle`, `Surface_Brightness`, `Transmission`, `Zenith_Distance`, `Zenith_Distance_Rate`.

The program below is `ada/examples/doc_uncertain.adb`. It has one plain call and one call with an uncertainty. The result shows the value, the standard deviation, the gradient and the note (empty here, because no input is near a limit). A test builds and runs it and compares its output with this page.

<!-- example code of ada/examples/doc_uncertain.adb -->
```ada
--  The uncertainty example of docs/ada.md: a plain call and a Measured call.
with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Doc_Uncertain_Pkg;

procedure Doc_Uncertain is
   package Air renames Doc_Uncertain_Pkg.Air;
   package Unc renames Air.Unc;

   function Image (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Value, Aft => 6, Exp => 0);
      for I in Buffer'Range loop
         if Buffer (I) /= ' ' then
            return Buffer (I .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Image;

   Plain : constant Air.Result := Air.Airmass_Plane_Parallel (1.0);
   P     : constant Unc.Propagated :=
     Air.Airmass_Plane_Parallel (Unc.Make (1.0, 0.01));
begin
   Ada.Text_IO.Put_Line ("plain airmass: " & Image (Plain.Value));
   Ada.Text_IO.Put_Line ("value: " & Image (P.Value));
   Ada.Text_IO.Put_Line ("std dev: " & Image (P.Std_Dev));
   Ada.Text_IO.Put_Line ("gradient: " & Image (P.Gradient (1)));
   Ada.Text_IO.Put_Line ("note: [" & Unc.Note (P) & "]");
end Doc_Uncertain;
```

Output:

<!-- expected output of ada/examples/doc_uncertain.adb -->
```text
plain airmass: 1.850816
value: 1.850816
std dev: 0.028825
gradient: 2.882475
note: []
```

```ada
R : constant Result := Dawes_Limit (100.0);
P : constant Unc.Propagated := Dawes_Limit (Unc.Make (100.0, 1.0));
--  P.Value = R.Value; P.Std_Dev is about 5.6e-8 radian.
```

`Image (P)` and `Note (P)` give an empty string, or `near_limit: aperture` when the input is within two deviations of its limit. `Unc.Make` raises `Bad_Std_Dev` for a negative, infinite or NaN deviation; a plain failure raises `Plain_Error` with the plain message.

## Release notes

- 0.1.1: the Ada package has all functions of the Rust library, the checked example and the Alire entry.

## Licence

MIT or Apache Licence 2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
