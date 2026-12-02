# Pure Go library

`go/` provides package `astroobs`, a pure Go port of all 53 public Rust functions.
It uses the Go standard library only. The module is not published.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, float types, errors, fixtures and seed airmass functions | Done |
| 2 | Exponential spherical airmass | Done |
| 3 | Refraction and plate scale | Done |
| 4 | Extinction and Langley fit | Done |
| 5 | Magnitudes and flux densities | Done |
| 6 | Horizon geometry | Done |
| 7 | Signal-to-noise ratio and CCD inverses | Done |
| 8 | User document and checked examples | Done |
| 9 | cgo package | Planned |

## Use

Use Go 1.24 or newer. The module path is
`github.com/ricemath/ricemath-astro-obs-rust/go`; the package name is `astroobs`.
Until publication, clone this repository and use a local replacement in your
application's `go.mod` (replace the path below with your clone's absolute path):

```go
module example.org/observing

go 1.24

require github.com/ricemath/ricemath-astro-obs-rust/go v0.0.0

replace github.com/ricemath/ricemath-astro-obs-rust/go => /path/to/ricemath-astro-obs-rust/go
```

Import it in your Go source:

```go
import "github.com/ricemath/ricemath-astro-obs-rust/go"
```

The library has no third-party module dependency and requires no Rust toolchain
or C compiler. The race detector used by the gate needs a C compiler.

## API

Functions accept `float32` and `float64` through the `Float` type set
`~float32 | ~float64`, including user-defined types with those underlying types.
Select precision with an input such as `float32(0)` or a type argument such as
`astroobs.AirmassPlaneParallel[float32](0)`.
Each function returns `(T, error)`, except `LangleyFit`, which returns
`(LineFit[T], error)`. Check the error before using the result.

| Rust function | Go function | Result and units |
|---|---|---|
| `airmass_plane_parallel` | `AirmassPlaneParallel` | Airmass; dimensionless |
| `airmass_spherical` | `AirmassSpherical` | Airmass; dimensionless |
| `airmass_exponential` | `AirmassExponential` | Airmass; dimensionless |
| `observed_magnitude` | `ObservedMagnitude` | Observed magnitude; mag |
| `extra_atmospheric_magnitude` | `ExtraAtmosphericMagnitude` | Extra-atmospheric magnitude; mag |
| `transmission` | `Transmission` | Transmission; dimensionless |
| `extinction_from_optical_depth` | `ExtinctionFromOpticalDepth` | Extinction coefficient; mag/airmass |
| `optical_depth_from_extinction` | `OpticalDepthFromExtinction` | Optical depth; dimensionless |
| `langley_fit` | `LangleyFit` | Fitted line; structs below |
| `optical_depth_power_law` | `OpticalDepthPowerLaw` | Optical depth; dimensionless |
| `angstrom_exponent` | `AngstromExponent` | Spectral exponent; dimensionless |
| `rayleigh_optical_depth` | `RayleighOpticalDepth` | Optical depth; dimensionless |
| `ab_magnitude` | `AbMagnitude` | AB magnitude; mag (input Jy) |
| `flux_density_from_ab` | `FluxDensityFromAb` | Flux density; Jy |
| `st_magnitude` | `StMagnitude` | ST magnitude; mag (input erg s^-1 cm^-2 A^-1) |
| `flux_density_from_st` | `FluxDensityFromSt` | Flux density; erg s^-1 cm^-2 A^-1 |
| `flux_nu_from_lambda` | `FluxNuFromLambda` | Flux density; Jy (input erg s^-1 cm^-2 A^-1, wavelength A) |
| `flux_lambda_from_nu` | `FluxLambdaFromNu` | Flux density; erg s^-1 cm^-2 A^-1 (input Jy, wavelength A) |
| `zenith_distance` | `ZenithDistance` | Zenith distance; rad |
| `parallactic_angle` | `ParallacticAngle` | Parallactic angle; rad |
| `hour_angle_at_zenith_distance` | `HourAngleAtZenithDistance` | Nonnegative hour angle; rad |
| `zenith_distance_rate` | `ZenithDistanceRate` | d(zenith distance)/d(hour angle); rad/rad |
| `parallactic_angle_rate` | `ParallacticAngleRate` | d(parallactic angle)/d(hour angle); rad/rad |
| `magnitude_from_flux_ratio` | `MagnitudeFromFluxRatio` | Magnitude difference; mag |
| `flux_ratio_from_magnitude` | `FluxRatioFromMagnitude` | Flux ratio; dimensionless |
| `magnitude_sum` | `MagnitudeSum` | Combined magnitude; mag |
| `distance_modulus` | `DistanceModulus` | Distance modulus; mag |
| `distance_from_modulus` | `DistanceFromModulus` | Distance; pc |
| `absolute_magnitude` | `AbsoluteMagnitude` | Absolute magnitude; mag |
| `magnitude_per_pixel` | `MagnitudePerPixel` | Pixel magnitude; mag |
| `count_rate` | `CountRate` | Counts per time unit of the zero point |
| `magnitude_total` | `MagnitudeTotal` | Combined magnitude; mag |
| `surface_brightness` | `SurfaceBrightness` | Surface brightness; mag per solid-angle unit |
| `apparent_magnitude` | `ApparentMagnitude` | Apparent magnitude; mag |
| `magnitude_error_from_snr` | `MagnitudeErrorFromSnr` | Magnitude uncertainty; mag |
| `plate_scale` | `PlateScale` | Plate scale; rad per length unit |
| `angular_size` | `AngularSize` | Full angular size; rad |
| `size_from_angle` | `SizeFromAngle` | Full size; focal length unit |
| `focal_plane_angle` | `FocalPlaneAngle` | Field angle; rad |
| `focal_plane_offset` | `FocalPlaneOffset` | Offset; focal length unit |
| `diffraction_limit` | `DiffractionLimit` | First dark-ring angle; rad |
| `refraction_from_apparent` | `RefractionFromApparent` | Refraction; rad |
| `refraction_from_true` | `RefractionFromTrue` | Refraction; rad |
| `differential_refraction` | `DifferentialRefraction` | Differential refraction; rad |
| `refraction_tan_series` | `RefractionTanSeries` | Refraction; rad |
| `refraction_shell_from_apparent` | `RefractionShellFromApparent` | Spherical-shell refraction; rad |
| `refraction_shell_from_true` | `RefractionShellFromTrue` | Spherical-shell refraction; rad |
| `signal_to_noise` | `SignalToNoise` | Signal-to-noise ratio; dimensionless |
| `exposure_time` | `ExposureTime` | Exposure; rate time unit |
| `limiting_source_rate` | `LimitingSourceRate` | Source rate; electrons per exposure time unit |
| `signal_to_noise_ccd` | `SignalToNoiseCcd` | CCD signal-to-noise ratio; dimensionless |
| `exposure_time_ccd` | `ExposureTimeCcd` | CCD exposure; chosen time unit |
| `limiting_source_rate_ccd` | `LimitingSourceRateCcd` | CCD source rate; electrons/time |

| Rust type or variant | Go name | Meaning |
|---|---|---|
| `Float` | `Float` | Generic floating-point constraint |
| `LineFit<T>` | `LineFit[T]` | Line fit result |
| `LineFit::slope` | `LineFit.Slope` | Extinction slope, mag/airmass |
| `LineFit::intercept` | `LineFit.Intercept` | Extra-atmospheric magnitude, mag |
| `Error` | `error` | Standard Go error interface |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError` | `Name`, `Reason`; matches `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError` | `Reason`; matches `ErrNoValue` |

`Version` is the corresponding Rust crate version, currently `0.1.0`.

Angles are radians. Airmass, refractive index, optical depth, transmission and
flux ratios are dimensionless. Radius ratio is planet radius divided by shell
height or exponential scale height. Extinction coefficients are mag/airmass.
Magnitudes and magnitude differences are mag; distances are parsecs. Surface
brightness and pixel area use matching solid-angle units, such as mag/arcsec²
and arcsec². Count rates use the time unit of the supplied zero point.

Flux density is Jy for f_nu and erg s^-1 cm^-2 Å^-1 for f_lambda; the flux-density
conversion wavelengths are Å. Focal-plane lengths share one caller-selected
unit; plate scale is rad per that unit. For diffraction, wavelength and aperture
must share a length unit. Extinction wavelength ratios use matching wavelength
units; pressure ratios use matching pressure units.

CCD source rate is total electrons/time, sky and dark rates are electrons/pixel/time,
read and digitization noise are rms electrons/pixel, and exposure uses the same
time unit. Pixels and sky-estimate pixels are counts. Geometry rates are derivatives
with respect to hour angle, not time; multiply by the hour-angle rate to get a time rate.
See the function comments in `go/` for argument order and input domains, including
the extended shell, wavelength, magnitude and CCD functions.

## Errors

A nil error means success. Inputs are checked in argument order. Nonfinite inputs
or violated domain rules return `*InvalidInputError`, with `Name` identifying the
Rust input name and `Reason` explaining its constraint. Valid inputs with no finite
result return `*NoValueError`; this includes overflow, unreachable geometry and
singular fits. Underflow can return zero.

Use `errors.Is(err, astroobs.ErrInvalidInput)` or
`errors.Is(err, astroobs.ErrNoValue)` to test the two sentinels. Use `errors.As`
with `var detail *astroobs.InvalidInputError` (or `*astroobs.NoValueError`) and
`&detail` to read the fields. These checks also work through wrapped errors.
The Error methods reproduce the Rust `Display` texts:

| Rust variant | Go error text |
|---|---|
| `InvalidInput` | `invalid input {name}: {reason}` |
| `NoValue` | `no value: {reason}` |

The sentinel texts are `invalid input` and `no value`. They classify errors;
the concrete error values supply the argument name and reason. The example below
shows both classification and detail extraction.

## Results and bits

The Go functions take the same steps as the Rust code. Go's `math` transcendental
functions use different algorithms from Rust's `libm`, and Go computes the
`float32` transcendental operations in `float64` before rounding to `float32`.
Results can differ from Rust in the last bits: they are not guaranteed bit-identical.
The Go tests hold every tested result within its fixture row's tolerance, using
the same bounds as the Rust tests: `abs(result - oracle) <= k * eps * scale`,
where `eps` is 2^-52 for `float64` or 2^-23 for `float32`. A zero scale requires
an exact match. These bounds describe the tested fixtures, not a bound over every
possible input.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds
the product to `T` before addition so no architecture fuses the operations into
an FMA (fused multiply-add).

## Tests

The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, together
with the paired f64/f32 extension fixtures `extinction_wave.tsv`,
`extinction_wave_f32.tsv`, `horizon_rates.tsv`, `horizon_rates_f32.tsv`,
`magnitude_extra.tsv`, `magnitude_extra_f32.tsv`, `refraction_shell.tsv`,
`refraction_shell_f32.tsv`, `snr_ccd.tsv` and `snr_ccd_f32.tsv`.
Fixtures retain the oracle and independent float64 checks and each row's bound.
Property tests cover inverse pairs, limits, symmetries and input errors.
`TestDocsGoHoldsTheExample` compares the marked code and output below with
`go/example_test.go`; output mismatches report the document line number.
`TestDocsGoNamesEveryFunction` checks all 53 function mappings against the
inventory in `TestEveryRustFunctionHasAGoFunction`.

From the repository root, run the examples and document checks:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

Run `tools/gate.sh` from the repository root for all project checks. Its Go steps
use the following commands (Go commands run inside `go/`, except formatter paths):

```sh
# From the repository root; both commands must print nothing.
gofumpt -l go
goimports -l go

cd go
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
go build ./...
go vet ./...
staticcheck ./...
# Finds go/.golangci.yml from this working directory.
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The gate also checks that `go/go.mod` has no `require` and that no `go/go.sum`
exists. It reports missing optional tools or targets as skipped; without a C
compiler it runs tests without the race detector and with `CGO_ENABLED=0`.
Cross builds compile the package; they do not execute tests on those targets.

## Example

The five executable examples in [go/example_test.go](../go/example_test.go)
use the first successful fixture row for each function. `Example_errors` uses
the first error row of `airmass_plane_parallel`. `go test` checks all five
`Output` blocks. Values print with 10 significant digits (`%.10g`).

For the following snippets, import `fmt`, `errors` and
`github.com/ricemath/ricemath-astro-obs-rust/go` as `astroobs`; run each snippet
inside a function. The first snippet is `ExampleAirmassPlaneParallel`:

```go
airmass, err := astroobs.AirmassPlaneParallel(0.0)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("airmass_plane_parallel: %.10g\n", airmass)
```

The second snippet is `Example_errors`:

```go
_, err := astroobs.AirmassPlaneParallel(-0.1)
fmt.Printf("invalid input: %t\n", errors.Is(err, astroobs.ErrInvalidInput))
var detail *astroobs.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("field: %s\nreason: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("error: %v\n", err)
```

The two snippets print the following output, in order:

<!-- expected output of go/example_test.go -->
```text
airmass_plane_parallel: 1
invalid input: true
field: zenith
reason: must be finite, at least 0 and less than pi/2
error: invalid input zenith: must be finite, at least 0 and less than pi/2
```
