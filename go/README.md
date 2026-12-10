# astroobs

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/astro-obs.svg)](https://pkg.go.dev/ricemath.com/astro-obs)

`astroobs` calculates observational astronomy quantities: airmass, refraction, extinction, magnitudes, flux densities, horizon geometry, plate scale and signal-to-noise ratio. It works with `float32` and `float64`. It is a port of the Rust crate `ricemath-astro-obs` of the [ricemath-astro-obs](https://github.com/ricemath/ricemath-astro-obs) repository.

## Install

```sh
go get ricemath.com/astro-obs@latest
```

Use the Go version of the `go` line in [go.mod](go.mod). The package needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	astroobs "ricemath.com/astro-obs"
)

func main() {
	airmass, err := astroobs.AirmassPlaneParallel(0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("airmass_plane_parallel: %.10g\n", airmass)
}
```

```text
airmass_plane_parallel: 1
```

## Functions

| Name | Use |
|---|---|
| `Float` | Generic constraint `~float32 \| ~float64` |
| `LineFit[T]` | Result of a line fit, with `Slope` and `Intercept` |
| `AirmassPlaneParallel`, `AirmassSpherical`, `AirmassExponential` | Airmass for a zenith distance |
| `ObservedMagnitude`, `ExtraAtmosphericMagnitude`, `Transmission` | Magnitude and transmission through the atmosphere |
| `ExtinctionFromOpticalDepth`, `OpticalDepthFromExtinction` | Convert between extinction and optical depth |
| `LangleyFit` | Fit a line to magnitudes against airmass |
| `OpticalDepthPowerLaw`, `AngstromExponent`, `RayleighOpticalDepth` | Optical depth by wavelength |
| `AbMagnitude`, `FluxDensityFromAb`, `StMagnitude`, `FluxDensityFromSt` | AB and ST magnitudes and flux densities |
| `FluxNuFromLambda`, `FluxLambdaFromNu` | Convert between flux density per frequency and per wavelength |
| `ZenithDistance`, `ParallacticAngle`, `HourAngleAtZenithDistance` | Horizon geometry |
| `ZenithDistanceRate`, `ParallacticAngleRate` | Rates with respect to hour angle |
| `MagnitudeFromFluxRatio`, `FluxRatioFromMagnitude`, `MagnitudeSum`, `MagnitudeTotal` | Magnitude and flux ratio arithmetic |
| `DistanceModulus`, `DistanceFromModulus`, `AbsoluteMagnitude`, `ApparentMagnitude` | Distance and absolute magnitude |
| `MagnitudePerPixel`, `CountRate`, `SurfaceBrightness`, `MagnitudeErrorFromSnr` | Detector magnitudes and counts |
| `PlateScale`, `AngularSize`, `SizeFromAngle`, `FocalPlaneAngle`, `FocalPlaneOffset`, `DiffractionLimit` | Focal plane geometry |
| `RefractionFromApparent`, `RefractionFromTrue`, `DifferentialRefraction`, `RefractionTanSeries` | Atmospheric refraction |
| `RefractionShellFromApparent`, `RefractionShellFromTrue` | Spherical-shell refraction |
| `SignalToNoise`, `ExposureTime`, `LimitingSourceRate` | Signal-to-noise ratio and its inverses |
| `SignalToNoiseCcd`, `ExposureTimeCcd`, `LimitingSourceRateCcd` | CCD signal-to-noise ratio and its inverses |

## Errors

A nil error means success. `*InvalidInputError` has the fields `Name` and `Reason`. It reports an input that is not finite or is outside its domain. `*NoValueError` has the field `Reason`. It reports valid input with no finite result. Use `errors.Is(err, astroobs.ErrInvalidInput)` or `errors.Is(err, astroobs.ErrNoValue)` to classify an error. Use `errors.As` to read the fields.

## Accuracy

Go tests hold every tested result within the tolerance of its fixture row, with the same bounds as the Rust tests. Go `math` functions use different algorithms from Rust `libm`. Results can differ from Rust in the last bits. The bounds cover the tested fixtures, not every possible input.

## Versions

The version of this module is the version of the Rust crate. The constant `Version` holds it. Each release is a git tag of the form `go/vX.Y.Z`. Version 0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/astro-obs
- https://github.com/ricemath/ricemath-astro-obs/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
