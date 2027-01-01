# astroobs, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-astro-obs/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-astro-obs/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-astro-obs/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-astro-obs/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-astro-obs/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-astro-obs/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-astro-obs/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-astro-obs/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-astro-obs/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-astro-obs/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-astro-obs/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-astro-obs/blob/main/cobol/README.md)

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/astro-obs.svg)](https://pkg.go.dev/ricemath.com/astro-obs)

This library does the sums that an observer of the night sky needs. It answers questions like these: how much of a star's light does the air take away? How long must the camera expose to get a clean picture? How big is one pixel on the sky? Amateur astronomers, students, and people who write software for telescopes use it. For example, you plan to take a picture of a faint galaxy low in the sky. You give the library the angle of the galaxy and the numbers of your camera. It tells you how much light the air takes away and how long you must expose. You can then plan the night before you go outside. Each function takes plain numbers and gives back one number or an error.

`astroobs` is the Go package of this library. It has 53 functions. Each function works with `float32` and `float64`. It is a port of the Rust crate `ricemath-astro-obs`.

## Install

Install it with `go get ricemath.com/astro-obs@v0.1.2`. To build it from a checkout instead:

```sh
git clone https://github.com/ricemath/ricemath-astro-obs
cd ricemath-astro-obs/go
go build ./...
go test ./...
```

To use the package in your own module, point your module at the checkout. Run this in the folder of your module:

```sh
go mod edit -require=ricemath.com/astro-obs@v0.0.0 -replace=ricemath.com/astro-obs=/path/to/ricemath-astro-obs/go
```

- **Go version:** Go 1.24 or later (the `go` line of [go.mod](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/go.mod)).
- **Platforms:** the package is pure Go. It needs no cgo, no C compiler, no Rust and no other module. It compiles for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- **Import line:**

```go
import astroobs "ricemath.com/astro-obs"
```

## Quick start

This program gets a result:

```go
package main

import (
	"fmt"

	astroobs "ricemath.com/astro-obs"
)

func main() {
	airmass, err := astroobs.AirmassSpherical(1.0, 800.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("airmass: %.6g\n", airmass)
}
```

```text
airmass: 1.84802
```

This program shows an error. A zenith distance below 0 is not valid. It tests the error with `errors.Is` and reads its fields with `errors.As`:

```go
package main

import (
	"errors"
	"fmt"

	astroobs "ricemath.com/astro-obs"
)

func main() {
	_, err := astroobs.AirmassPlaneParallel(-0.1)
	fmt.Printf("invalid input: %t\n", errors.Is(err, astroobs.ErrInvalidInput))
	var detail *astroobs.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("field: %s\nreason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
}
```

```text
invalid input: true
field: zenith
reason: must be finite, at least 0 and less than pi/2
error: invalid input zenith: must be finite, at least 0 and less than pi/2
```

## Functions

Each name links to its section. Every function takes `float32` or `float64` values and returns the result and an error. `LangleyFit` returns a `LineFit[T]` and an error.

| Function | Use |
|---|---|
| [`AirmassPlaneParallel`](#airmassplaneparallel), [`AirmassSpherical`](#airmassspherical), [`AirmassExponential`](#airmassexponential), [`AirmassYoungIrvine`](#airmassyoungirvine), [`AirmassHardie`](#airmasshardie), [`AirmassRozenberg`](#airmassrozenberg), [`AirmassKastenYoung`](#airmasskastenyoung), [`AirmassYoung`](#airmassyoung), [`AirmassPickering`](#airmasspickering) | Airmass for a zenith distance |
| [`ObservedMagnitude`](#observedmagnitude), [`ExtraAtmosphericMagnitude`](#extraatmosphericmagnitude), [`Transmission`](#transmission) | Magnitude and transmission through the air |
| [`ExtinctionFromOpticalDepth`](#extinctionfromopticaldepth), [`OpticalDepthFromExtinction`](#opticaldepthfromextinction) | Convert between extinction and optical depth |
| [`LangleyFit`](#langleyfit) | Fit a line to magnitudes against airmass |
| [`OpticalDepthPowerLaw`](#opticaldepthpowerlaw), [`AngstromExponent`](#angstromexponent), [`RayleighOpticalDepth`](#rayleighopticaldepth) | Optical depth by wavelength |
| [`AbMagnitude`](#abmagnitude), [`FluxDensityFromAb`](#fluxdensityfromab), [`StMagnitude`](#stmagnitude), [`FluxDensityFromSt`](#fluxdensityfromst) | AB and ST magnitudes and flux densities |
| [`FluxNuFromLambda`](#fluxnufromlambda), [`FluxLambdaFromNu`](#fluxlambdafromnu) | Convert flux density per frequency and per wavelength |
| [`ZenithDistance`](#zenithdistance), [`ParallacticAngle`](#parallacticangle), [`HourAngleAtZenithDistance`](#hourangleatzenithdistance) | Horizon geometry |
| [`ZenithDistanceRate`](#zenithdistancerate), [`ParallacticAngleRate`](#parallacticanglerate) | Rates with respect to hour angle |
| [`MagnitudeFromFluxRatio`](#magnitudefromfluxratio), [`FluxRatioFromMagnitude`](#fluxratiofrommagnitude), [`MagnitudeSum`](#magnitudesum), [`MagnitudeTotal`](#magnitudetotal) | Magnitude and flux ratio arithmetic |
| [`DistanceModulus`](#distancemodulus), [`DistanceFromModulus`](#distancefrommodulus), [`AbsoluteMagnitude`](#absolutemagnitude), [`ApparentMagnitude`](#apparentmagnitude) | Distance and absolute magnitude |
| [`MagnitudePerPixel`](#magnitudeperpixel), [`SurfaceBrightness`](#surfacebrightness), [`CountRate`](#countrate), [`MagnitudeErrorFromSnr`](#magnitudeerrorfromsnr) | Detector magnitudes and counts |
| [`PlateScale`](#platescale), [`AngularSize`](#angularsize), [`SizeFromAngle`](#sizefromangle), [`FocalPlaneAngle`](#focalplaneangle), [`FocalPlaneOffset`](#focalplaneoffset), [`DiffractionLimit`](#diffractionlimit) | Focal plane geometry |
| [`RefractionFromApparent`](#refractionfromapparent), [`RefractionFromTrue`](#refractionfromtrue), [`DifferentialRefraction`](#differentialrefraction), [`RefractionTanSeries`](#refractiontanseries) | Atmospheric refraction |
| [`RefractionShellFromApparent`](#refractionshellfromapparent), [`RefractionShellFromTrue`](#refractionshellfromtrue) | Spherical-shell refraction |
| [`SignalToNoise`](#signaltonoise), [`ExposureTime`](#exposuretime), [`LimitingSourceRate`](#limitingsourcerate) | Signal-to-noise ratio and its inverses |
| [`SignalToNoiseCcd`](#signaltonoiseccd), [`ExposureTimeCcd`](#exposuretimeccd), [`LimitingSourceRateCcd`](#limitingsourcerateccd) | CCD signal-to-noise ratio and its inverses |

The type `LineFit[T]` holds the result of `LangleyFit`. The constraint `Float` is `~float32 | ~float64`.

### `AirmassPlaneParallel`

- **In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

- **Call:** `func AirmassPlaneParallel[T Float](zenith T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | float32 or float64 | radian | angle from straight overhead, in radians. | At least 0 and less than pi/2 (about 1.5708). |

- **Result:** type `T`. The airmass. It has no unit. It is 1 straight overhead.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `zenith` is not a finite number, is below 0, or is pi/2 or more. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is too large for the number type. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.AirmassPlaneParallel(1.0))
  ```

  ```text
  1.8508157176809255 <nil>
  ```

- **Method:** It returns 1 divided by the cosine of the zenith angle.

### `AirmassSpherical`

- **In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

- **Call:** `func AirmassSpherical[T Float](zenith T, radiusRatio T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | float32 or float64 | radian | angle from straight overhead, in radians. | From 0 to pi/2, including pi/2. |
  | `radiusRatio` | float32 or float64 | none | planet radius divided by the height of the air shell. | It must be above 0 and at most the largest number of the type divided by 4. Use one length unit for both lengths. |

- **Result:** type `T`. The airmass. It has no unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `zenith` or `radiusRatio` is outside its range. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.AirmassSpherical(1.0, 800.0))
  ```

  ```text
  1.8480219286500665 <nil>
  ```

- **Method:** It finds the length of a straight line through a round shell of air and divides it by the shell height.

### `AirmassExponential`

- **In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

- **Call:** `func AirmassExponential[T Float](zenith T, radiusRatio T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | float32 or float64 | radian | angle from straight overhead, in radians. | From 0 to pi/2, including pi/2. |
  | `radiusRatio` | float32 or float64 | none | planet radius divided by the scale height (the height over which the air density falls by a factor of e). | It must be above 0 and at most the largest number of the type divided by 4. |

- **Result:** type `T`. The airmass. It has no unit. It is exactly 1 straight overhead.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `zenith` or `radiusRatio` is outside its range. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.AirmassExponential(1.0, 1150.0))
  ```

  ```text
  1.8469464791514272 <nil>
  ```

- **Method:** It adds up the air density along the ray with a numerical integral.

### `AirmassYoungIrvine`

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young and Irvine fit. Use it up to 80 degrees from the zenith.

- **Call:** `func AirmassYoungIrvine[T Float](zenith T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | float32 or float64 | radian | angle from straight overhead, in radians. | From 0 to 80 degrees, including both ends. |

- **Result:** type `T`. The airmass. It has no unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `zenith` is not finite or is outside its range. Give an angle inside the limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. Change the input.

- **Example:**

  ```go
  fmt.Println(astroobs.AirmassYoungIrvine(1.0))
  ```

  ```text
  1.8454286916524116 <nil>
  ```

- **Method:** It evaluates the published interpolation formula of Young and Irvine for the zenith distance.

### `AirmassHardie`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Hardie fit. Use it up to 85 degrees from the zenith.

- **Call:** `func AirmassHardie[T Float](zenith T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | float32 or float64 | radian | angle from straight overhead, in radians. | From 0 to 85 degrees, including both ends. |

- **Result:** type `T`. The airmass. It has no unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `zenith` is not finite or is outside its range. Give an angle inside the limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. Change the input.

- **Example:**

  ```go
  fmt.Println(astroobs.AirmassHardie(1.0))
  ```

  ```text
  1.8466910367945852 <nil>
  ```

- **Method:** It evaluates the published interpolation formula of Hardie for the zenith distance.

### `AirmassRozenberg`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Rozenberg fit. Use it from the zenith to the horizon; it gives 40 at the horizon.

- **Call:** `func AirmassRozenberg[T Float](zenith T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | float32 or float64 | radian | angle from straight overhead, in radians. | From 0 to pi/2, including both ends. |

- **Result:** type `T`. The airmass. It has no unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `zenith` is not finite or is outside its range. Give an angle inside the limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. Change the input.

- **Example:**

  ```go
  fmt.Println(astroobs.AirmassRozenberg(1.0))
  ```

  ```text
  1.850591091566424 <nil>
  ```

- **Method:** It evaluates the published interpolation formula of Rozenberg for the zenith distance.

### `AirmassKastenYoung`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Kasten and Young fit. Use it from the zenith to the horizon; it gives about 38 at the horizon.

- **Call:** `func AirmassKastenYoung[T Float](zenith T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | float32 or float64 | radian | angle from straight overhead, in radians. | From 0 to pi/2, including both ends. |

- **Result:** type `T`. The airmass. It has no unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `zenith` is not finite or is outside its range. Give an angle inside the limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. Change the input.

- **Example:**

  ```go
  fmt.Println(astroobs.AirmassKastenYoung(1.0))
  ```

  ```text
  1.8464711995823424 <nil>
  ```

- **Method:** It evaluates the published interpolation formula of Kasten and Young for the zenith distance.

### `AirmassYoung`

- **In plain words:** Gives how much air a star's light crosses, for a true zenith angle, by the Young fit of 1994. Use it from the zenith to the horizon.

- **Call:** `func AirmassYoung[T Float](zenith T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | float32 or float64 | radian | angle from straight overhead, in radians. | From 0 to pi/2, including both ends. |

- **Result:** type `T`. The airmass. It has no unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `zenith` is not finite or is outside its range. Give an angle inside the limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. Change the input.

- **Example:**

  ```go
  fmt.Println(astroobs.AirmassYoung(1.0))
  ```

  ```text
  1.844542073621988 <nil>
  ```

- **Method:** It evaluates the published interpolation formula of Young for the zenith distance.

### `AirmassPickering`

- **In plain words:** Gives how much air a star's light crosses, for an apparent zenith angle, by the Pickering fit. Use it from the zenith to the horizon; it gives about 38.8 at the horizon.

- **Call:** `func AirmassPickering[T Float](zenith T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | float32 or float64 | radian | angle from straight overhead, in radians. | From 0 to pi/2, including both ends. |

- **Result:** type `T`. The airmass. It has no unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `zenith` is not finite or is outside its range. Give an angle inside the limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. Change the input.

- **Example:**

  ```go
  fmt.Println(astroobs.AirmassPickering(1.0))
  ```

  ```text
  1.8455955643769868 <nil>
  ```

- **Method:** It evaluates the published interpolation formula of Pickering for the zenith distance.

### `ObservedMagnitude`

- **In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

- **Call:** `func ObservedMagnitude[T Float](magnitude T, coefficient T, airmass T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | float32 or float64 | mag | brightness above the air, in magnitudes. | Any finite number. |
  | `coefficient` | float32 or float64 | mag | extinction in magnitudes for each unit of airmass. | Any finite number. |
  | `airmass` | float32 or float64 | none | no unit. | Finite and at least 0. |

- **Result:** type `T`. The magnitude seen from the ground, in magnitudes.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that an input is not finite, or `airmass` is below 0. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.ObservedMagnitude(12.0, 0.2, 1.5))
  ```

  ```text
  12.3 <nil>
  ```

- **Method:** It adds the coefficient times the airmass to the magnitude.

### `ExtraAtmosphericMagnitude`

- **In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

- **Call:** `func ExtraAtmosphericMagnitude[T Float](magnitude T, coefficient T, airmass T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | float32 or float64 | mag | measured brightness, in magnitudes. | Any finite number. |
  | `coefficient` | float32 or float64 | mag | extinction in magnitudes for each unit of airmass. | Any finite number. |
  | `airmass` | float32 or float64 | none | no unit. | Finite and at least 0. |

- **Result:** type `T`. The magnitude above the air, in magnitudes.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that an input is not finite, or `airmass` is below 0. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.ExtraAtmosphericMagnitude(12.3, 0.2, 1.5))
  ```

  ```text
  12 <nil>
  ```

- **Method:** It subtracts the coefficient times the airmass from the magnitude.

### `Transmission`

- **In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

- **Call:** `func Transmission[T Float](opticalDepth T, airmass T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `opticalDepth` | float32 or float64 | none | how opaque the air is. | Finite and at least 0. |
  | `airmass` | float32 or float64 | none | no unit. | Finite and at least 0. |

- **Result:** type `T`. A number from 0 to 1. It has no unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `opticalDepth` or `airmass` is not finite or is below 0. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.Transmission(0.2, 1.5))
  ```

  ```text
  0.7408182206817178 <nil>
  ```

- **Method:** It returns e raised to minus the optical depth times the airmass.

### `ExtinctionFromOpticalDepth`

- **In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

- **Call:** `func ExtinctionFromOpticalDepth[T Float](opticalDepth T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `opticalDepth` | float32 or float64 | none | how opaque the air is. | Any finite number, also below 0. |

- **Result:** type `T`. The extinction coefficient, in magnitudes for each unit of airmass.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `opticalDepth` is not finite. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.ExtinctionFromOpticalDepth(0.2))
  ```

  ```text
  0.21714724095162594 <nil>
  ```

- **Method:** It multiplies the optical depth by 2.5 times the base-10 logarithm of e.

### `OpticalDepthFromExtinction`

- **In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

- **Call:** `func OpticalDepthFromExtinction[T Float](coefficient T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coefficient` | float32 or float64 | mag | extinction in magnitudes for each unit of airmass. | Any finite number. |

- **Result:** type `T`. The optical depth. It has no unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `coefficient` is not finite. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.OpticalDepthFromExtinction(0.2))
  ```

  ```text
  0.1842068074395237 <nil>
  ```

- **Method:** It multiplies the coefficient by 0.4 times the natural logarithm of 10.

### `LangleyFit`

- **In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

- **Call:** `func LangleyFit[T Float](airmass []T, magnitude []T) (LineFit[T], error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `airmass` | slice of float32 or float64 | none | a list of airmass values. | Finite. At least 2 values. They must not all be equal. |
  | `magnitude` | slice of float32 or float64 | mag | a list of measured magnitudes, one for each airmass value. | Finite. It must have the same length as `airmass`. |

- **Result:** type `LineFit[T]`. A `LineFit[T]` struct with two fields. `Slope` is the extinction coefficient, in magnitudes for each unit of airmass. `Intercept` is the magnitude above the air, in magnitudes.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that the lists have different lengths, have fewer than 2 values, or hold a value that is not finite. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that all airmass values are equal or the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.LangleyFit([]float64{1.0, 1.5, 2.0, 2.5}, []float64{12.2, 12.3, 12.4, 12.5}))
  ```

  ```text
  {0.20000000000000034 11.999999999999998} <nil>
  ```

- **Method:** It fits a straight line to the points with least squares.

### `OpticalDepthPowerLaw`

- **In plain words:** Tells you the optical depth of the air at one wavelength, when you know it at another wavelength and the power law exponent. Use it to move an optical depth from one colour to another.

- **Call:** `func OpticalDepthPowerLaw[T Float](tauRef T, wavelength T, wavelengthRef T, exponent T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tauRef` | float32 or float64 | none | Optical depth at the reference wavelength.. | Finite and at least 0. |
  | `wavelength` | float32 or float64 | any one unit, same as wavelengthRef | Wavelength where you want the optical depth.. | Finite and above 0. |
  | `wavelengthRef` | float32 or float64 | same as wavelength | Reference wavelength.. | Finite and above 0. |
  | `exponent` | float32 or float64 | none | Power law exponent. Larger values make blue light more opaque.. | Any finite number. |

- **Result:** type `T`. The optical depth at `wavelength`. It has no unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is a `tauRef` that is below 0, a wavelength that is not above 0, or a number that is not finite. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is too large for the number type. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.OpticalDepthPowerLaw(0.2, 400.0, 550.0, 1.3))
  ```

  ```text
  0.3025683544298919 <nil>
  ```

- **Method:** It multiplies `tauRef` by the ratio of the wavelengths raised to minus the exponent.

### `AngstromExponent`

- **In plain words:** Tells you the power law exponent that links the optical depth at two wavelengths. Use it to describe how the air changes with colour.

- **Call:** `func AngstromExponent[T Float](tau1 T, wavelength1 T, tau2 T, wavelength2 T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tau1` | float32 or float64 | none | Optical depth at the first wavelength.. | Finite and above 0. |
  | `wavelength1` | float32 or float64 | any one unit, same for both | First wavelength.. | Finite and above 0. |
  | `tau2` | float32 or float64 | none | Optical depth at the second wavelength.. | Finite and above 0. |
  | `wavelength2` | float32 or float64 | same as wavelength1 | Second wavelength.. | Finite and above 0. |

- **Result:** type `T`. The exponent. It has no unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is an input that is not finite or not above 0. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the two wavelengths are equal, or the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.AngstromExponent(0.3, 400.0, 0.2, 550.0))
  ```

  ```text
  1.2732308291192302 <nil>
  ```

- **Method:** It divides the logarithm of the optical depth ratio by the logarithm of the wavelength ratio.

### `RayleighOpticalDepth`

- **In plain words:** Tells you the optical depth that the gas molecules of the air cause at one wavelength. Use it to scale a known value to another wavelength and another air pressure.

- **Call:** `func RayleighOpticalDepth[T Float](tauRef T, wavelength T, wavelengthRef T, pressure T, pressureRef T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tauRef` | float32 or float64 | none | Optical depth at the reference wavelength and pressure.. | Finite and at least 0. |
  | `wavelength` | float32 or float64 | any one unit, same as wavelengthRef | Wavelength where you want the optical depth.. | Finite and above 0. |
  | `wavelengthRef` | float32 or float64 | same as wavelength | Reference wavelength.. | Finite and above 0. |
  | `pressure` | float32 or float64 | any one unit, same as pressureRef | Air pressure at the observer.. | Finite and at least 0. |
  | `pressureRef` | float32 or float64 | same as pressure | Reference air pressure.. | Finite and above 0. |

- **Result:** type `T`. The optical depth. It has no unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is an input that is not finite or is outside its limits. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.RayleighOpticalDepth(0.1, 450.0, 550.0, 900.0, 1013.0))
  ```

  ```text
  0.1982593906106758 <nil>
  ```

- **Method:** It scales `tauRef` by the pressure ratio and by the fourth power of the inverse wavelength ratio.

### `AbMagnitude`

- **In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

- **Call:** `func AbMagnitude[T Float](fluxDensity T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fluxDensity` | float32 or float64 | jansky | flux density per unit of frequency, in jansky. | Finite and above 0. |

- **Result:** type `T`. The AB magnitude, in magnitudes.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `fluxDensity` is not finite or is 0 or below. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.AbMagnitude(3631.0))
  ```

  ```text
  -6.562228223039313e-05 <nil>
  ```

- **Method:** It subtracts 2.5 times the base-10 logarithm of the flux density from 8.90.

### `FluxDensityFromAb`

- **In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

- **Call:** `func FluxDensityFromAb[T Float](magnitude T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | float32 or float64 | see meaning | AB magnitude. | Any finite number. |

- **Result:** type `T`. The flux density per unit of frequency, in jansky.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `magnitude` is not finite. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is too large or not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.FluxDensityFromAb(20.0))
  ```

  ```text
  3.6307805477010065e-05 <nil>
  ```

- **Method:** It raises 10 to the power of 0.4 times (8.90 minus the magnitude).

### `StMagnitude`

- **In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

- **Call:** `func StMagnitude[T Float](fluxDensity T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fluxDensity` | float32 or float64 | angstrom | flux density per unit of wavelength, in erg per second per square centimetre per angstrom. | Finite and above 0. |

- **Result:** type `T`. The ST magnitude, in magnitudes.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `fluxDensity` is not finite or is 0 or below. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.StMagnitude(3.63e-9))
  ```

  ```text
  0.00023343740971526472 <nil>
  ```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the flux density, minus 21.10.

### `FluxDensityFromSt`

- **In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

- **Call:** `func FluxDensityFromSt[T Float](magnitude T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | float32 or float64 | see meaning | ST magnitude. | Any finite number. |

- **Result:** type `T`. The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `magnitude` is not finite. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is too large or not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.FluxDensityFromSt(20.0))
  ```

  ```text
  3.630780547701016e-17 <nil>
  ```

- **Method:** It raises 10 to the power of minus 0.4 times (magnitude plus 21.10).

### `FluxNuFromLambda`

- **In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

- **Call:** `func FluxNuFromLambda[T Float](fluxDensity T, wavelength T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fluxDensity` | float32 or float64 | angstrom | per unit of wavelength, in erg per second per square centimetre per angstrom. | Any finite number, also below 0. |
  | `wavelength` | float32 or float64 | angstrom | in angstrom. | Finite and above 0. |

- **Result:** type `T`. The flux density per unit of frequency, in jansky.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `fluxDensity` is not finite, or `wavelength` is not finite or is 0 or below. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.FluxNuFromLambda(1e-16, 5500.0))
  ```

  ```text
  0.000100903138797441 <nil>
  ```

- **Method:** It multiplies by the wavelength squared and a fixed unit factor.

### `FluxLambdaFromNu`

- **In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

- **Call:** `func FluxLambdaFromNu[T Float](fluxDensity T, wavelength T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `fluxDensity` | float32 or float64 | jansky | per unit of frequency, in jansky. | Any finite number, also below 0. |
  | `wavelength` | float32 or float64 | angstrom | in angstrom. | Finite and above 0. |

- **Result:** type `T`. The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `fluxDensity` is not finite, or `wavelength` is not finite or is 0 or below. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.FluxLambdaFromNu(1e-3, 5500.0))
  ```

  ```text
  9.910494479338842e-16 <nil>
  ```

- **Method:** It divides by the wavelength squared and a fixed unit factor.

### `ZenithDistance`

- **In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

- **Call:** `func ZenithDistance[T Float](hourAngle T, declination T, latitude T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hourAngle` | float32 or float64 | radian | how far the object is west of the north-south line in the sky, in radians. | Finite. West is positive. |
  | `declination` | float32 or float64 | radian | the angle of the object north of the sky equator, in radians. | From minus pi/2 to pi/2. |
  | `latitude` | float32 or float64 | radian | the angle of the observer north of the Earth equator, in radians. | From minus pi/2 to pi/2. |

- **Result:** type `T`. The zenith distance, in radians, from 0 to pi.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that an input is not finite or is outside its range. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.ZenithDistance(0.5, 0.3, 0.6))
  ```

  ```text
  0.5378470213430937 <nil>
  ```

- **Method:** It uses the spherical law of cosines on the triangle of the pole, the zenith and the object.

### `ParallacticAngle`

- **In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

- **Call:** `func ParallacticAngle[T Float](hourAngle T, declination T, latitude T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hourAngle` | float32 or float64 | radian | how far the object is west of the north-south line in the sky, in radians. | Finite. West is positive. |
  | `declination` | float32 or float64 | radian | the angle of the object north of the sky equator, in radians. | From minus pi/2 to pi/2. |
  | `latitude` | float32 or float64 | radian | the angle of the observer north of the Earth equator, in radians. | From minus pi/2 to pi/2. |

- **Result:** type `T`. The parallactic angle, in radians, from minus pi to pi.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that an input is not finite or is outside its range. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the object is at the zenith, where the angle has no value, or when the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.ParallacticAngle(0.5, 0.3, 0.6))
  ```

  ```text
  0.8825976707096239 <nil>
  ```

- **Method:** It takes the arctangent of two parts of the direction of the zenith.

### `HourAngleAtZenithDistance`

- **In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

- **Call:** `func HourAngleAtZenithDistance[T Float](zenith T, declination T, latitude T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `zenith` | float32 or float64 | radian | wanted zenith distance, in radians. | From 0 to pi. |
  | `declination` | float32 or float64 | radian | the angle of the object north of the sky equator, in radians. | From minus pi/2 to pi/2. |
  | `latitude` | float32 or float64 | radian | the angle of the observer north of the Earth equator, in radians. | From minus pi/2 to pi/2. |

- **Result:** type `T`. The hour angle, in radians, from 0 to pi. The object also reaches that distance at the same angle on the other side, with a minus sign.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that an input is not finite or is outside its range. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the object never reaches that zenith distance at this latitude. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.HourAngleAtZenithDistance(1.0, 0.3, 0.6))
  ```

  ```text
  1.0773964486057865 <nil>
  ```

- **Method:** It solves the spherical law of cosines for the hour angle.

### `ZenithDistanceRate`

- **In plain words:** Tells you how fast the zenith distance of an object changes as the hour angle grows. Use it to see how quickly an object climbs or sinks.

- **Call:** `func ZenithDistanceRate[T Float](hourAngle T, declination T, latitude T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hourAngle` | float32 or float64 | radian | How far the object is west of the north-south line in the sky.. | Finite. West is positive. |
  | `declination` | float32 or float64 | radian | Angle of the object north of the sky equator.. | From minus pi/2 to pi/2. |
  | `latitude` | float32 or float64 | radian | Angle of the observer north of the Earth equator.. | From minus pi/2 to pi/2. |

- **Result:** type `T`. The change of zenith distance for each radian of hour angle. Unit: radian per radian.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is an input that is not finite or is outside its range. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the rate has no finite value, for example at the zenith. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.ZenithDistanceRate(0.5, 0.3, 0.6))
  ```

  ```text
  0.7378936744277943 <nil>
  ```

- **Method:** It differentiates the spherical law of cosines for the zenith distance with respect to the hour angle.

### `ParallacticAngleRate`

- **In plain words:** Tells you how fast the parallactic angle of an object changes as the hour angle grows. Use it to plan how fast a picture turns.

- **Call:** `func ParallacticAngleRate[T Float](hourAngle T, declination T, latitude T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hourAngle` | float32 or float64 | radian | How far the object is west of the north-south line in the sky.. | Finite. West is positive. |
  | `declination` | float32 or float64 | radian | Angle of the object north of the sky equator.. | From minus pi/2 to pi/2. |
  | `latitude` | float32 or float64 | radian | Angle of the observer north of the Earth equator.. | From minus pi/2 to pi/2. |

- **Result:** type `T`. The change of parallactic angle for each radian of hour angle. Unit: radian per radian.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is an input that is not finite or is outside its range. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the object is at the zenith, where the angle has no direction, or the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.ParallacticAngleRate(0.5, 0.3, 0.6))
  ```

  ```text
  0.7217003328015766 <nil>
  ```

- **Method:** It differentiates the arctangent form of the parallactic angle with respect to the hour angle.

### `MagnitudeFromFluxRatio`

- **In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

- **Call:** `func MagnitudeFromFluxRatio[T Float](ratio T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ratio` | float32 or float64 | none | flux of the first source divided by flux of the second. | Finite and above 0. |

- **Result:** type `T`. The magnitude of the first source minus the magnitude of the second, in magnitudes.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `ratio` is not finite or is 0 or below. Correct the input that `Name` names, so that it is inside its limits.

- **Example:**

  ```go
  fmt.Println(astroobs.MagnitudeFromFluxRatio(2.0))
  ```

  ```text
  -0.752574989159953 <nil>
  ```

- **Method:** It returns minus 2.5 times the base-10 logarithm of the ratio.

### `FluxRatioFromMagnitude`

- **In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

- **Call:** `func FluxRatioFromMagnitude[T Float](magnitudeDifference T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitudeDifference` | float32 or float64 | mag | magnitude of the first source minus magnitude of the second, in magnitudes. | Any finite number. |

- **Result:** type `T`. The flux of the first source divided by the flux of the second. No unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `magnitudeDifference` is not finite. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is too large or not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.FluxRatioFromMagnitude(1.0))
  ```

  ```text
  0.3981071705534972 <nil>
  ```

- **Method:** It raises 10 to the power of minus 0.4 times the difference.

### `MagnitudeSum`

- **In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

- **Call:** `func MagnitudeSum[T Float](magnitude1 T, magnitude2 T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude1` | float32 or float64 | mag | in magnitudes. | Finite. |
  | `magnitude2` | float32 or float64 | mag | in magnitudes, in the same system. | Finite. |

- **Result:** type `T`. The magnitude of both sources together, in magnitudes.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that an input is not finite. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.MagnitudeSum(10.0, 10.5))
  ```

  ```text
  9.46889349301415 <nil>
  ```

- **Method:** It adds the two fluxes and changes the sum back into a magnitude.

### `MagnitudeTotal`

- **In plain words:** Tells you the magnitude of many sources seen together. Use it to add the light of a group of stars.

- **Call:** `func MagnitudeTotal[T Float](magnitudes []T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitudes` | slice of float32 or float64 | mag | A slice of magnitudes, one for each source, in the same system.. | At least one value. Each value finite. |

- **Result:** type `T`. The combined magnitude, in magnitudes.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is an empty slice, or a value that is not finite. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.MagnitudeTotal([]float64{10.0, 10.5, 11.0}))
  ```

  ```text
  9.231760360388916 <nil>
  ```

- **Method:** It adds the fluxes of all sources, scaled to the brightest one, and turns the sum back into a magnitude.

### `DistanceModulus`

- **In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

- **Call:** `func DistanceModulus[T Float](distancePc T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `distancePc` | float32 or float64 | parsec | distance in parsec (1 parsec is about 3.26 light years). | Finite and above 0. |

- **Result:** type `T`. The distance modulus, in magnitudes.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `distancePc` is not finite or is 0 or below. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.DistanceModulus(100.0))
  ```

  ```text
  5 <nil>
  ```

- **Method:** It returns 5 times the base-10 logarithm of the distance, minus 5.

### `DistanceFromModulus`

- **In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

- **Call:** `func DistanceFromModulus[T Float](modulus T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `modulus` | float32 or float64 | mag | apparent magnitude minus absolute magnitude, in magnitudes. | Finite. |

- **Result:** type `T`. The distance, in parsec.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `modulus` is not finite. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is too large or not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.DistanceFromModulus(5.0))
  ```

  ```text
  100.00000000000001 <nil>
  ```

- **Method:** It returns 10 raised to the power of (modulus plus 5) divided by 5.

### `AbsoluteMagnitude`

- **In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

- **Call:** `func AbsoluteMagnitude[T Float](magnitude T, distancePc T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | float32 or float64 | mag | apparent magnitude, in magnitudes. | Finite. |
  | `distancePc` | float32 or float64 | parsec | distance in parsec. | Finite and above 0. |

- **Result:** type `T`. The absolute magnitude, in magnitudes.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `magnitude` is not finite, or `distancePc` is not finite or is 0 or below. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.AbsoluteMagnitude(12.0, 100.0))
  ```

  ```text
  7 <nil>
  ```

- **Method:** It subtracts the distance modulus from the apparent magnitude.

### `ApparentMagnitude`

- **In plain words:** Tells you how bright an object looks, when you know its absolute magnitude and its distance. Use it to predict the magnitude of a star at a known distance.

- **Call:** `func ApparentMagnitude[T Float](absolute T, distancePc T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `absolute` | float32 or float64 | mag | Absolute magnitude: the magnitude at a distance of 10 parsec.. | Finite. |
  | `distancePc` | float32 or float64 | parsec | Distance to the object.. | Finite and above 0. |

- **Result:** type `T`. The apparent magnitude, in magnitudes.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is `absolute` is not finite, or `distancePc` is not finite and above 0. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.ApparentMagnitude(7.0, 100.0))
  ```

  ```text
  12 <nil>
  ```

- **Method:** It adds 5 times the base 10 logarithm of the distance in parsec, minus 5, to the absolute magnitude.

### `MagnitudePerPixel`

- **In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

- **Call:** `func MagnitudePerPixel[T Float](surfaceBrightness T, pixelArea T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `surfaceBrightness` | float32 or float64 | mag | magnitudes for each square arcsecond. | Finite. |
  | `pixelArea` | float32 or float64 | arcsec^2 | area of one pixel, in square arcseconds. | Finite and above 0. |

- **Result:** type `T`. The magnitude of one pixel, in magnitudes.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `surfaceBrightness` is not finite, or `pixelArea` is not finite or is 0 or below. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.MagnitudePerPixel(21.0, 0.25))
  ```

  ```text
  22.505149978319906 <nil>
  ```

- **Method:** It adds 2.5 times the base-10 logarithm of the pixel area.

### `SurfaceBrightness`

- **In plain words:** Tells you the brightness of the sky for each unit of solid angle, when you know the magnitude seen in one pixel. Use it to describe an extended object or the sky.

- **Call:** `func SurfaceBrightness[T Float](magnitude T, pixelArea T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | float32 or float64 | mag | Magnitude of the light in one pixel.. | Finite. |
  | `pixelArea` | float32 or float64 | a solid-angle unit, for example arcsec^2 | Area of one pixel.. | Finite and above 0. |

- **Result:** type `T`. The surface brightness, in magnitudes for each unit of solid angle of `pixelArea`.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is `magnitude` is not finite, or `pixelArea` is not finite and above 0. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.SurfaceBrightness(22.0, 0.25))
  ```

  ```text
  20.494850021680094 <nil>
  ```

- **Method:** It adds 2.5 times the base 10 logarithm of the pixel area to the magnitude.

### `CountRate`

- **In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

- **Call:** `func CountRate[T Float](magnitude T, zeroPoint T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `magnitude` | float32 or float64 | mag | of the source, in magnitudes. | Finite. |
  | `zeroPoint` | float32 or float64 | time unit of the rates | the magnitude that gives 1 count in one time unit. | Finite. |

- **Result:** type `T`. The count rate, in counts for each time unit of the zero point.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that an input is not finite. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is too large or not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.CountRate(15.0, 25.0))
  ```

  ```text
  10000.00000000001 <nil>
  ```

- **Method:** It raises 10 to the power of 0.4 times (zero point minus magnitude).

### `MagnitudeErrorFromSnr`

- **In plain words:** Tells you the error of a magnitude, when you know the signal-to-noise ratio. Use it to put an error bar on a measured magnitude.

- **Call:** `func MagnitudeErrorFromSnr[T Float](snr T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | float32 or float64 | none | Signal-to-noise ratio of the measurement.. | Finite and above 0. |

- **Result:** type `T`. The magnitude error, in magnitudes. It is a first-order value: it is best for a high ratio.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is `snr` is not finite or is not above 0. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is too large for the number type. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.MagnitudeErrorFromSnr(20.0))
  ```

  ```text
  0.05428681023790648 <nil>
  ```

- **Method:** It divides 2.5 times the base 10 logarithm of e by the signal-to-noise ratio.

### `PlateScale`

- **In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

- **Call:** `func PlateScale[T Float](focalLength T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focalLength` | float32 or float64 | any one unit, same as the other length | length of the telescope focus. | Finite and above 0. The result uses the same unit. |

- **Result:** type `T`. Radians for each unit of length.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `focalLength` is not finite or is 0 or below. Correct the input that `Name` names, so that it is inside its limits.

- **Example:**

  ```go
  fmt.Println(astroobs.PlateScale(2000.0))
  ```

  ```text
  0.0005 <nil>
  ```

- **Method:** It returns 1 divided by the focal length.

### `AngularSize`

- **In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

- **Call:** `func AngularSize[T Float](size T, focalLength T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `size` | float32 or float64 | see meaning | length of the pixel or sensor, centred on the axis. | Finite and at least 0. |
  | `focalLength` | float32 or float64 | any one unit, same as the other length | in the same unit as `size`. | Finite and above 0. |

- **Result:** type `T`. The angle, in radians.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `size` is not finite or is below 0, or `focalLength` is not finite or is 0 or below. Correct the input that `Name` names, so that it is inside its limits.

- **Example:**

  ```go
  fmt.Println(astroobs.AngularSize(0.009, 2000.0))
  ```

  ```text
  4.499999999992406e-06 <nil>
  ```

- **Method:** It returns 2 times the arctangent of the size divided by twice the focal length.

### `SizeFromAngle`

- **In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

- **Call:** `func SizeFromAngle[T Float](angle T, focalLength T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angle` | float32 or float64 | radian | in radians, at least 0 and less than pi. | See meaning. |
  | `focalLength` | float32 or float64 | see meaning | above 0. | The result uses its unit. |

- **Result:** type `T`. The length on the sensor, in the unit of `focal_length`.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `angle` is not finite or is outside 0 to pi, or `focalLength` is not finite or is 0 or below. Correct the input that `Name` names, so that it is inside its limits.

- **Example:**

  ```go
  fmt.Println(astroobs.SizeFromAngle(0.001, 2000.0))
  ```

  ```text
  2.0000001666666836 <nil>
  ```

- **Method:** It returns 2 times the focal length times the tangent of half the angle.

### `FocalPlaneAngle`

- **In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

- **Call:** `func FocalPlaneAngle[T Float](offset T, focalLength T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `offset` | float32 or float64 | see meaning | signed distance from the centre of the sensor. | Any finite number. |
  | `focalLength` | float32 or float64 | any one unit, same as the other length | in the same unit. | Finite and above 0. |

- **Result:** type `T`. The angle from the axis, in radians.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `offset` is not finite, or `focalLength` is not finite or is 0 or below. Correct the input that `Name` names, so that it is inside its limits.

- **Example:**

  ```go
  fmt.Println(astroobs.FocalPlaneAngle(3.0, 2000.0))
  ```

  ```text
  0.0014999988750015187 <nil>
  ```

- **Method:** It returns the arctangent of the offset divided by the focal length.

### `FocalPlaneOffset`

- **In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

- **Call:** `func FocalPlaneOffset[T Float](angle T, focalLength T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `angle` | float32 or float64 | radian | in radians, between minus pi/2 and pi/2, not including the ends. | See meaning. |
  | `focalLength` | float32 or float64 | see meaning | above 0. | The result uses its unit. |

- **Result:** type `T`. The signed distance from the centre, in the unit of `focal_length`.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `angle` is not finite or is outside the range, or `focalLength` is not finite or is 0 or below. Correct the input that `Name` names, so that it is inside its limits.

- **Example:**

  ```go
  fmt.Println(astroobs.FocalPlaneOffset(0.001, 2000.0))
  ```

  ```text
  2.0000006666669337 <nil>
  ```

- **Method:** It returns the focal length times the tangent of the angle.

### `DiffractionLimit`

- **In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

- **Call:** `func DiffractionLimit[T Float](wavelength T, aperture T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `wavelength` | float32 or float64 | see meaning | of the light. | Finite and above 0. |
  | `aperture` | float32 or float64 | any one unit, same as the other length | diameter of the telescope opening, in the same unit as the wavelength. | Finite and above 0. |

- **Result:** type `T`. The radius of the first dark ring of the blur of a point, in radians.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `wavelength` or `aperture` is not finite or is 0 or below. Correct the input that `Name` names, so that it is inside its limits.

- **Example:**

  ```go
  fmt.Println(astroobs.DiffractionLimit(5.5e-7, 0.2))
  ```

  ```text
  3.354092200989176e-06 <nil>
  ```

- **Method:** It returns 1.22 times the wavelength divided by the aperture.

### `RefractionFromApparent`

- **In plain words:** Tells you how much the air lifts a star, when you know where you see it.

- **Call:** `func RefractionFromApparent[T Float](apparentZenith T, index T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `apparentZenith` | float32 or float64 | radian | seen zenith distance, in radians. | from 0 to pi/2. |
  | `index` | float32 or float64 | none | refractive index of the air at the ground. | At least 1 (air is about 1.0003). |

- **Result:** type `T`. The size of the bend, in radians.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `apparentZenith` is outside 0 to pi/2, or `index` is below 1 or not finite. Correct the input that `Name` names, so that it is inside its limits.

- **Example:**

  ```go
  fmt.Println(astroobs.RefractionFromApparent(1.0, 1.0003))
  ```

  ```text
  0.00046739244670749127 <nil>
  ```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `RefractionFromTrue`

- **In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

- **Call:** `func RefractionFromTrue[T Float](trueZenith T, index T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `trueZenith` | float32 or float64 | radian | true zenith distance, in radians. | from 0 to pi/2. |
  | `index` | float32 or float64 | see meaning | refractive index of the air at the ground. | At least 1. |

- **Result:** type `T`. The size of the bend, in radians.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `trueZenith` is outside 0 to pi/2, or `index` is below 1 or not finite. Correct the input that `Name` names, so that it is inside its limits.

- **Example:**

  ```go
  fmt.Println(astroobs.RefractionFromTrue(1.0, 1.0003))
  ```

  ```text
  0.0004669124466325174 <nil>
  ```

- **Method:** It follows a ray through a flat layer of air with Snell's law.

### `DifferentialRefraction`

- **In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

- **Call:** `func DifferentialRefraction[T Float](trueZenith T, index1 T, index2 T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `trueZenith` | float32 or float64 | radian | in radians, from 0 to pi/2. | See meaning. |
  | `index1` | float32 or float64 | see meaning | refractive index for the first colour. | At least 1. |
  | `index2` | float32 or float64 | see meaning | refractive index for the second colour. | At least 1. |

- **Result:** type `T`. The difference between the two bends, in radians. It changes sign when you swap the colours.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `trueZenith` is outside its range, or an index is below 1 or not finite. Correct the input that `Name` names, so that it is inside its limits.

- **Example:**

  ```go
  fmt.Println(astroobs.DifferentialRefraction(1.0, 1.00029, 1.00031))
  ```

  ```text
  3.110685735146638e-05 <nil>
  ```

- **Method:** It subtracts the two refraction values.

### `RefractionTanSeries`

- **In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

- **Call:** `func RefractionTanSeries[T Float](apparentZenith T, a T, b T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `apparentZenith` | float32 or float64 | radian | in radians, at least 0 and less than pi/2. | See meaning. |
  | `a` | float32 or float64 | radian | first coefficient, in radians. | Finite. |
  | `b` | float32 or float64 | radian | second coefficient, in radians. | Finite. |

- **Result:** type `T`. The size of the bend, in radians.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that `apparentZenith` is outside its range, or `a` or `b` is not finite. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.RefractionTanSeries(1.0, 0.00028, -0.0000003))
  ```

  ```text
  0.0004349409063790227 <nil>
  ```

- **Method:** It returns a times the tangent of the zenith angle plus b times its cube.

### `RefractionShellFromApparent`

- **In plain words:** Tells you how much the air bends the light of a star, when you know the seen zenith distance. This version treats the air as one round shell of equal density, so it stays good near the horizon.

- **Call:** `func RefractionShellFromApparent[T Float](apparentZenith T, index T, radiusRatio T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `apparentZenith` | float32 or float64 | radian | Seen zenith distance.. | From 0 to pi/2, including pi/2. |
  | `index` | float32 or float64 | none | Refractive index of the air at the ground.. | Finite and at least 1 (air is about 1.0003). |
  | `radiusRatio` | float32 or float64 | none | Planet radius divided by the height of the air shell.. | Above 0 and at most the largest number of the type divided by 4. |

- **Result:** type `T`. The refraction, in radians. It is the true zenith distance minus the seen zenith distance.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is an input that is outside its range. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that no ray leaves the shell at this angle, or the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.RefractionShellFromApparent(1.0, 1.0003, 800.0))
  ```

  ```text
  0.0004654012075558377 <nil>
  ```

- **Method:** It uses Snell's law at the ground and the sine rule in a shell of equal density.

### `RefractionShellFromTrue`

- **In plain words:** Tells you how much the air bends the light of a star, when you know the true zenith distance. This version treats the air as one round shell of equal density.

- **Call:** `func RefractionShellFromTrue[T Float](trueZenith T, index T, radiusRatio T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `trueZenith` | float32 or float64 | radian | True zenith distance, without refraction.. | From 0 to pi/2, including pi/2. |
  | `index` | float32 or float64 | none | Refractive index of the air at the ground.. | Finite and at least 1 (air is about 1.0003). |
  | `radiusRatio` | float32 or float64 | none | Planet radius divided by the height of the air shell.. | Above 0 and at most the largest number of the type divided by 4. |

- **Result:** type `T`. The refraction, in radians. It is the true zenith distance minus the seen zenith distance.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is an input that is outside its range. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.RefractionShellFromTrue(1.0, 1.0003, 800.0))
  ```

  ```text
  0.0004649281439371711 <nil>
  ```

- **Method:** It solves for the seen zenith distance by bisection (200 halvings) with the shell formula of `RefractionShellFromApparent`.

### `SignalToNoise`

- **In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

- **Call:** `func SignalToNoise[T Float](sourceRate T, skyRate T, darkRate T, readNoise T, pixels T, exposure T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sourceRate` | float32 or float64 | electrons | electrons for each time unit from the whole source. | Finite and at least 0. |
  | `skyRate` | float32 or float64 | electrons | electrons for each pixel for each time unit from the sky. | Finite and at least 0. |
  | `darkRate` | float32 or float64 | electrons | electrons for each pixel for each time unit from the camera heat. | Finite and at least 0. |
  | `readNoise` | float32 or float64 | electrons | electrons (rms) for each pixel from the camera read-out. | Finite and at least 0. |
  | `pixels` | float32 or float64 | see meaning | number of pixels in the aperture. | A part of a pixel is allowed. Finite and above 0. |
  | `exposure` | float32 or float64 | time unit of the rates | time, in the time unit of the rates. | Finite and above 0. |

- **Result:** type `T`. The signal-to-noise ratio. It has no unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that an input is not finite or is outside its range. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that all noise and the source are 0, or the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.SignalToNoise(100.0, 5.0, 0.1, 10.0, 50.0, 60.0))
  ```

  ```text
  36.99758495869244 <nil>
  ```

- **Method:** It divides the source count by the square root of the total variance of the counts.

### `ExposureTime`

- **In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

- **Call:** `func ExposureTime[T Float](snr T, sourceRate T, skyRate T, darkRate T, readNoise T, pixels T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | float32 or float64 | see meaning | wanted ratio. | Finite and above 0. |
  | `sourceRate` | float32 or float64 | electrons | electrons for each time unit. | Finite and above 0. |
  | `skyRate` | float32 or float64 | electrons | electrons for each pixel for each time unit from the sky. | Finite and at least 0. |
  | `darkRate` | float32 or float64 | electrons | electrons for each pixel for each time unit from the camera heat. | Finite and at least 0. |
  | `readNoise` | float32 or float64 | electrons | electrons (rms) for each pixel from the camera read-out. | Finite and at least 0. |
  | `pixels` | float32 or float64 | see meaning | number of pixels in the aperture. | A part of a pixel is allowed. Finite and above 0. |

- **Result:** type `T`. The exposure time, in the time unit of the rates.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that an input is not finite or is outside its range. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.ExposureTime(20.0, 100.0, 5.0, 0.1, 10.0, 50.0))
  ```

  ```text
  22.924348327814325 <nil>
  ```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the time.

### `LimitingSourceRate`

- **In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

- **Call:** `func LimitingSourceRate[T Float](snr T, exposure T, skyRate T, darkRate T, readNoise T, pixels T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | float32 or float64 | see meaning | wanted ratio. | Finite and above 0. |
  | `exposure` | float32 or float64 | time unit of the rates | time, in the time unit of the rates. | Finite and above 0. |
  | `skyRate` | float32 or float64 | electrons | electrons for each pixel for each time unit from the sky. | Finite and at least 0. |
  | `darkRate` | float32 or float64 | electrons | electrons for each pixel for each time unit from the camera heat. | Finite and at least 0. |
  | `readNoise` | float32 or float64 | electrons | electrons (rms) for each pixel from the camera read-out. | Finite and at least 0. |
  | `pixels` | float32 or float64 | see meaning | number of pixels in the aperture. | A part of a pixel is allowed. Finite and above 0. |

- **Result:** type `T`. The source rate, in electrons for each time unit from the whole source.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is that an input is not finite or is outside its range. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.LimitingSourceRate(20.0, 60.0, 5.0, 0.1, 10.0, 50.0))
  ```

  ```text
  50.94285619028567 <nil>
  ```

- **Method:** It solves the signal-to-noise equation, which is a quadratic, for the source rate.

### `SignalToNoiseCcd`

- **In plain words:** Tells you the signal-to-noise ratio of a CCD camera exposure. It adds two effects to `SignalToNoise`: the noise of the digital converter, and the error of the sky level that you estimate from other pixels.

- **Call:** `func SignalToNoiseCcd[T Float](sourceRate T, skyRate T, darkRate T, readNoise T, digitizationNoise T, pixels T, skyPixels T, exposure T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sourceRate` | float32 or float64 | electrons per time unit | Electrons for each time unit from the whole source.. | Finite and at least 0. |
  | `skyRate` | float32 or float64 | electrons per pixel per time unit | Electrons for each pixel for each time unit from the sky.. | Finite and at least 0. |
  | `darkRate` | float32 or float64 | electrons per pixel per time unit | Electrons for each pixel for each time unit from the camera heat.. | Finite and at least 0. |
  | `readNoise` | float32 or float64 | electrons per pixel | Noise of the camera read-out (rms).. | Finite and at least 0. |
  | `digitizationNoise` | float32 or float64 | electrons per pixel | Noise of the digital converter (rms).. | Finite and at least 0. |
  | `pixels` | float32 or float64 | pixels | Number of pixels in the aperture.. | Finite and above 0. |
  | `skyPixels` | float32 or float64 | pixels | Number of pixels that you use to estimate the sky level.. | Finite and above 0. |
  | `exposure` | float32 or float64 | the time unit of the rates | Exposure time.. | Finite and above 0. |

- **Result:** type `T`. The signal-to-noise ratio. It has no unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is an input that is not finite, a rate or a noise below 0, or a count or time that is not above 0. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the variance is zero, or the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.SignalToNoiseCcd(100.0, 5.0, 0.1, 10.0, 0.3, 50.0, 400.0, 60.0))
  ```

  ```text
  35.32924277913016 <nil>
  ```

- **Method:** It divides the source electrons by the square root of the sum of all variances, with the sky term scaled by 1 + pixels / skyPixels.

### `ExposureTimeCcd`

- **In plain words:** Tells you how long a CCD camera must expose to reach a wanted signal-to-noise ratio. It uses the same noise terms as `SignalToNoiseCcd`.

- **Call:** `func ExposureTimeCcd[T Float](snr T, sourceRate T, skyRate T, darkRate T, readNoise T, digitizationNoise T, pixels T, skyPixels T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | float32 or float64 | none | Wanted signal-to-noise ratio.. | Finite and above 0. |
  | `sourceRate` | float32 or float64 | electrons per time unit | Electrons for each time unit from the whole source.. | Finite and above 0. |
  | `skyRate` | float32 or float64 | electrons per pixel per time unit | Electrons for each pixel for each time unit from the sky.. | Finite and at least 0. |
  | `darkRate` | float32 or float64 | electrons per pixel per time unit | Electrons for each pixel for each time unit from the camera heat.. | Finite and at least 0. |
  | `readNoise` | float32 or float64 | electrons per pixel | Noise of the camera read-out (rms).. | Finite and at least 0. |
  | `digitizationNoise` | float32 or float64 | electrons per pixel | Noise of the digital converter (rms).. | Finite and at least 0. |
  | `pixels` | float32 or float64 | pixels | Number of pixels in the aperture.. | Finite and above 0. |
  | `skyPixels` | float32 or float64 | pixels | Number of pixels that you use to estimate the sky level.. | Finite and above 0. |

- **Result:** type `T`. The exposure time, in the time unit of the rates.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is an input that is not finite, a rate or a noise below 0, or `snr`, `sourceRate` or a pixel count that is not above 0. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.ExposureTimeCcd(20.0, 100.0, 5.0, 0.1, 10.0, 0.3, 50.0, 400.0))
  ```

  ```text
  24.62155775428407 <nil>
  ```

- **Method:** It solves the signal-to-noise equation for the time, with the noise terms of `SignalToNoiseCcd`.

### `LimitingSourceRateCcd`

- **In plain words:** Tells you the faintest source rate that a CCD camera can measure at a wanted signal-to-noise ratio in a set time. It uses the same noise terms as `SignalToNoiseCcd`.

- **Call:** `func LimitingSourceRateCcd[T Float](snr T, exposure T, skyRate T, darkRate T, readNoise T, digitizationNoise T, pixels T, skyPixels T) (T, error)`. Pass `float32` values for a `float32` result, or `float64` values for a `float64` result.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `snr` | float32 or float64 | none | Wanted signal-to-noise ratio.. | Finite and above 0. |
  | `exposure` | float32 or float64 | the time unit of the rates | Exposure time.. | Finite and above 0. |
  | `skyRate` | float32 or float64 | electrons per pixel per time unit | Electrons for each pixel for each time unit from the sky.. | Finite and at least 0. |
  | `darkRate` | float32 or float64 | electrons per pixel per time unit | Electrons for each pixel for each time unit from the camera heat.. | Finite and at least 0. |
  | `readNoise` | float32 or float64 | electrons per pixel | Noise of the camera read-out (rms).. | Finite and at least 0. |
  | `digitizationNoise` | float32 or float64 | electrons per pixel | Noise of the digital converter (rms).. | Finite and at least 0. |
  | `pixels` | float32 or float64 | pixels | Number of pixels in the aperture.. | Finite and above 0. |
  | `skyPixels` | float32 or float64 | pixels | Number of pixels that you use to estimate the sky level.. | Finite and above 0. |

- **Result:** type `T`. The source rate from the whole source, in electrons for each time unit.
- **Errors:** each error is a pointer type that also matches a sentinel value.

  - `*InvalidInputError` (matches `ErrInvalidInput`): the cause is an input that is not finite, a rate or a noise below 0, or `snr`, `exposure` or a pixel count that is not above 0. Correct the input that `Name` names, so that it is inside its limits.
  - `*NoValueError` (matches `ErrNoValue`): the cause is that the result is not finite. The inputs are valid, so change them to values for which a finite result exists.

- **Example:**

  ```go
  fmt.Println(astroobs.LimitingSourceRateCcd(20.0, 60.0, 5.0, 0.1, 10.0, 0.3, 50.0, 400.0))
  ```

  ```text
  53.82267489282597 <nil>
  ```

- **Method:** It solves the signal-to-noise equation for the source rate, with the noise terms of `SignalToNoiseCcd`.

## Errors

Each function returns a value and an error. A nil error means success. Check the error before you use the value.

- `*InvalidInputError` has the fields `Name` and `Reason`. It reports an input that is not finite or is outside its limits. `Name` is the name of the first bad input. Inputs are checked in argument order.
- `*NoValueError` has the field `Reason`. It reports valid inputs that have no finite result. Overflow, a geometry that cannot happen and a fit that has no solution give this error. Underflow can return zero with no error.
- `ErrInvalidInput` and `ErrNoValue` are sentinel values. Test with `errors.Is(err, astroobs.ErrInvalidInput)` or `errors.Is(err, astroobs.ErrNoValue)`. This works also for an error that you wrap.
- Read the fields with `errors.As`: declare `var detail *astroobs.InvalidInputError`, then call `errors.As(err, &detail)`. The program in the quick start shows this.
- The text of an error is `invalid input <Name>: <Reason>` or `no value: <Reason>`.

## Number types

- The constraint `Float` is `~float32 | ~float64`. A type that you define with one of these base types also works.
- Choose the precision with the type of the arguments, for example `float32(1.0)`. You can also give the type argument, as in `astroobs.AirmassPlaneParallel[float32]` followed by the call brackets.
- All arguments of one call have the same type. The result has that type.
- An untyped constant such as `1.0` makes a `float64`.
- Go computes `float32` transcendental functions in `float64` and then rounds the result.
- `LineFit[T]` holds `Slope` and `Intercept` of type `T`.

This call uses single precision:

```go
fmt.Println(astroobs.AirmassPlaneParallel(float32(1.0)))
```

```text
1.8508158 <nil>
```

## Accuracy

- **What was compared:** each Go result was compared with a reference value that a separate program computes with high precision. Single precision and double precision were both compared.
- **Bound:** the error must be at most `k * eps * scale`. `eps` is 2^-52 for `float64` and 2^-23 for `float32`. `scale` is a size of the sum of the terms in the formula, and `k` is set for each case. When `scale` is zero, the result must match exactly. These are the bounds of the Rust tests.
- **Largest error:** the validation report of the Rust library gives the largest error as a multiple of `eps * scale`. The largest is 10.46, for `StMagnitude` with `float64`. Go meets the same bounds. See the [validation report](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/validation-report.json).
- **Difference from Rust:** the `math` package of Go uses other algorithms than the Rust `libm`. A result can differ from the Rust result in the last bits.
- The bounds cover the tested cases, not every possible input.

Not in this language: dawes_limit, seeing_fwhm_fried, seeing_fwhm_power

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/CHANGELOG.md), and the Go list is in [go/CHANGELOG.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/go/CHANGELOG.md).

- **Unreleased:** no change for users yet.
- **Go module 0.1.2 (released):** the first Go version. The tag will be `go/v0.1.2`. It has all 53 functions of the Rust crate for airmass, refraction, extinction, the Langley fit, magnitudes, flux densities, horizon geometry, plate scale, diffraction limit, and signal-to-noise ratio with CCD inverses. It uses the standard library only.
- **Rust crate 0.1.1 (2026-12-08) and 0.1.0 (2026-12-07):** the library that this package ports. The Go version number follows the Rust version number.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-astro-obs/issues).

### Forms with uncertainty that are not in this language yet

| Name | Reason |
|---|---|
| `magnitude_total_u` | The measured source slice and caller workspace need a separate Go binding. |

## Technical notes

This part is for people who work on the binding. Users do not need it.

- The package is pure Go. The Rust crate is the model. The file [docs/go.md](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/go.md) holds the mapping of each Rust function to its Go function.
- A product that feeds a sum is written `T(x*y) + z`. The conversion rounds the product, so no processor fuses the operations.
- Tests replay the generated value tables, plus independent `float64` values and the row bounds. Property tests cover inverses, limits, symmetries and errors.
- `go test` also runs every example of this page and compares its output with the text block after it (`TestGoReadmeExamplesRun`).
- The `cgo` package (`ricemath.com/astro-obs/cgo`, import name `astroobscgo`) calls the Rust results through the C library. It covers 39 functions. Build the static library first with `cargo build --release -p ricemath-astro-obs-capi`. It needs a C compiler and `CGO_ENABLED=1`.
- Choose `astroobs` for portability and for all 53 functions. Choose `astroobscgo` when you need the exact Rust bits.
- The gate rejects a `require` line in `go/go.mod` and any `go/go.sum`. It runs `go vet`, `staticcheck`, `golangci-lint`, the race detector and cross builds.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-astro-obs/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
