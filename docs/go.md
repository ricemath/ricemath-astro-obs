# Pure Go library

`go/` provides package `astroobs`, a pure Go port of all 53 public Rust functions using only the standard library.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, float types, errors, fixtures and seed airmass | Done |
| 2 | Exponential spherical airmass | Done |
| 3 | Refraction and plate scale | Done |
| 4 | Extinction and Langley fit | Done |
| 5 | Magnitudes and flux densities | Done |
| 6 | Horizon geometry | Done |
| 7 | Signal-to-noise ratio and CCD inverses | Done |
| 8 | User document and checked examples | Done |
| 9 | cgo package | Done |

## Use

Use Go 1.24 or newer. The module path is `ricemath.com/astro-obs`, package `astroobs`. Install it from the module proxy:

```sh
go get ricemath.com/astro-obs@latest
```

Import `"ricemath.com/astro-obs"` in your source. See [go/README.md](../go/README.md) for a short guide. No Rust toolchain or C compiler is needed by the library; the race detector needs a C compiler.

## API

The `Float` type set is `~float32 | ~float64`, including user-defined types with those underlying types. Choose precision with `float32(0)` or `astroobs.AirmassPlaneParallel[float32](0)`. Functions return `(T, error)`, except `LangleyFit`, which returns `(LineFit[T], error)`. Check errors before using results.

| Rust function | Go function | Result and units |
|---|---|---|
| `airmass_plane_parallel` | `AirmassPlaneParallel` | Airmass; dimensionless |
| `airmass_spherical` | `AirmassSpherical` | Airmass; dimensionless |
| `airmass_exponential` | `AirmassExponential` | Airmass; dimensionless |
| `airmass_young_irvine` | `AirmassYoungIrvine` | Airmass; dimensionless |
| `airmass_hardie` | `AirmassHardie` | Airmass; dimensionless |
| `airmass_rozenberg` | `AirmassRozenberg` | Airmass; dimensionless |
| `airmass_kasten_young` | `AirmassKastenYoung` | Airmass; dimensionless |
| `airmass_young` | `AirmassYoung` | Airmass; dimensionless |
| `airmass_pickering` | `AirmassPickering` | Airmass; dimensionless |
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

`Version` is the corresponding Rust crate version, currently `0.1.2`. Function comments in `go/` give argument order and domains.

Angles are radians; geometry rates are derivatives with respect to hour angle, not time. Airmass, refractive index, optical depth, transmission and flux ratios are dimensionless. Radius ratio is planet radius divided by shell height or exponential scale height. Extinction is mag/airmass; distances are parsecs. Surface brightness and pixel area use matching solid-angle units; count rates use the zero point's time unit.

Flux density is Jy for f_nu and erg s^-1 cm^-2 Å^-1 for f_lambda; conversion wavelengths are Å. Focal-plane lengths share one unit; plate scale is rad per that unit. Diffraction wavelength and aperture share a length unit. Extinction wavelength and pressure ratios use matching units.

CCD source rate is total electrons/time; sky and dark rates are electrons/pixel/time. Read and digitization noise are rms electrons/pixel. Exposure uses the same time unit; pixels and sky-estimate pixels are counts.

## Dust and spectra

Go has the six dust functions and the ten spectrum functions of the Rust modules `dust` and `spectrum`: `DustExtinctionRatio`, `DustExtinctionCoefficient`, `DustExtinctionMagnitude`, `FluxCorrectedForExtinction`, `ColourExcessFromLineRatio`, `StellarColourExcess`, `AirRefractivity`, `AirWavelengthFromVacuum`, `VacuumWavelengthFromAir`, `VelocityFromRedshift`, `RedshiftFromVelocity`, `VelocityFromWavelength`, `LineWidthKmS`, `LineWidthIntrinsic`, `KCorrectionPowerLaw` and `Log10NuLNu`.

- A curve is a value: `Ccm89`, `Ccm89ODonnell94`, `Calzetti00` or `SmcBarG03`. Wavelengths of curves are in micron.
- An air set is a pointer: `&AirCiddor1996`, `&AirPeckReeder`, `&AirEdlen1953` or `&AirIugg1999`. Air and vacuum wavelengths are in angstrom (at least 2000).
- A velocity convention is `Radio`, `Optical` or `Relativistic`. Velocities are in km/s.
- Each function returns a result and an error. `InvalidInputError` names the bad input; `NoValueError` means no finite result.

```go
r, err := astroobs.DustExtinctionRatio(astroobs.Ccm89, 0.5, 3.1)
fmt.Println(r, err) // 1.1222468788993019 <nil>
```

The Go examples `ExampleDustExtinctionRatio` and four more in `go/dust_spectrum_example_test.go` check this output. `go/dust_spectrum_test.go` replays `tests/data/spectrum.tsv` within 1e-13 relative and tests one invalid input for each group.

## Errors

A nil error means success. Inputs are checked in argument order. `*InvalidInputError` has `Name` (the Rust input name) and `Reason` fields for nonfinite inputs or domain violations. `*NoValueError` has `Reason` for valid inputs with no finite result, including overflow, unreachable geometry and singular fits. Underflow can return zero.

Use `errors.Is(err, astroobs.ErrInvalidInput)` or `errors.Is(err, astroobs.ErrNoValue)` for classification, including wrapped errors. Use `errors.As(err, &detail)` with `var detail *astroobs.InvalidInputError` or `*astroobs.NoValueError` for fields. The sentinels' texts are `invalid input` and `no value`; concrete errors reproduce Rust `Display`:

| Rust variant | Go error text |
|---|---|
| `InvalidInput` | `invalid input {name}: {reason}` |
| `NoValue` | `no value: {reason}` |

## Results and bits

Go functions take the Rust code's steps, but Go's `math` transcendental functions use different algorithms from Rust's `libm`. Go computes `float32` transcendental operations in `float64`, then rounds. Results can differ in the last bits and are not guaranteed bit-identical to Rust.

Go tests hold every tested result within its fixture row's tolerance, using the same bounds as Rust: `abs(result - oracle) <= k * eps * scale`, with `eps` = 2^-52 for `float64` or 2^-23 for `float32`. Zero scale requires an exact match. These bounds cover the tested fixtures, not every possible input.

Products that feed a sum are written `T(x*y) + z`. Conversion rounds the product to `T` before addition, so no architecture fuses the operations into an FMA (fused multiply-add).

## Tests

Tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, plus paired f64/f32 extensions under `tests/data/`: `wavelaw.tsv`, `wavelaw_f32.tsv`, `horizonrate.tsv`, `horizonrate_f32.tsv`, `magsum.tsv`, `magsum_f32.tsv`, `shellrefraction.tsv`, `shellrefraction_f32.tsv`, `ccdeq.tsv` and `ccdeq_f32.tsv`. They check oracle values, independent float64 values and row bounds. Property tests cover inverses, limits, symmetries and errors.

`TestDocsGoHoldsTheExample` compares marked code and output with `go/example_test.go`, reporting output mismatches by document line. `TestDocsGoNamesEveryFunction` checks all 53 mappings from `TestEveryRustFunctionHasAGoFunction`. Run focused checks inside `go/`: `go test -race -run 'Example|Docs' -v ./...`.

Run `tools/gate.sh` from the repository root. Its Go steps use:

```sh
# From the repository root; both formatters must print nothing.
gofumpt -l go
goimports -l go
cd go
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
go build ./...
go vet ./...
staticcheck ./...
# Uses go/.golangci.yml.
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The gate rejects `require` in `go/go.mod` and any `go/go.sum`. Missing optional tools or targets are skipped. Without a C compiler, tests use `CGO_ENABLED=0` without the race detector. Cross builds compile but do not execute target tests.

## Example

The five examples in [go/example_test.go](../go/example_test.go) use each function's first successful fixture row; `Example_errors` uses the first `airmass_plane_parallel` error row. `go test` checks their `Output` blocks. Values print with 10 significant digits (`%.10g`).

For these snippets, import `fmt`, `errors` and `ricemath.com/astro-obs` as `astroobs`; run each inside a function. First, `ExampleAirmassPlaneParallel`:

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

## Uncertainty

See the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/guide/numbers-with-an-uncertainty.md): when to use it, warnings, and unavailable outputs.

Each function in the scope of [docs/uncertainty-scope.md](uncertainty-scope.md) has a second call with a standard deviation. The plain call is the same as before: its signature, its result and its error messages do not change, and it needs no extra argument. The `U` form takes `Measured` values from `NewMeasured(value, stdDev)` and returns `Uncertain` with `Value` and `StdDev`. The `Propagate` form takes slices and an optional correlation matrix, and also returns the gradient. The value of the `U` form has the bits of the plain call.

The two calls side by side, with the plain call first:

```go
plain, err := astroobs.AirmassPlaneParallel(0.5)
if err != nil {
	panic(err)
}
zenith, err := astroobs.NewMeasured(0.5, 0.01)
if err != nil {
	panic(err)
}
result, err := astroobs.AirmassPlaneParallelU(zenith)
if err != nil {
	panic(err)
}
fmt.Printf("plain: %.6f\n", plain)
fmt.Printf("uncertain: %.6f +/- %.6f\n", result.Value, result.StdDev)
```

The output is:

```text
plain: 1.139494
uncertain: 1.139494 +/- 0.006225
```

A function that takes arrays (`langley_fit`, `magnitude_total`, `ozone_cross_section_interpolated`, `ozone_optical_depth_from_table`) has no uncertainty form. A plain call does not change.

## cgo package

Import `ricemath.com/astro-obs/cgo` as `astroobscgo` for the Rust results through the C library. Build the static library from the repository root before building or testing this package:

```sh
cargo build --release -p ricemath-astro-obs-capi
```

A C compiler and `CGO_ENABLED=1` are required. The package links `target/release/libricemath_astro_obs_capi.a` with `dl`, `pthread` and `m`; the configured link flags target Unix hosts with those libraries. Cross builds with cgo disabled compile only its documentation.

The package covers the 39 computing functions declared in the C header: unsuffixed functions take `float64`, and functions with suffix `F32` take `float32`. Names and argument order match `astroobs`, without generic type parameters. `LangleyFit` and `LangleyFitF32` return `astroobs.LineFit[float64]` and `astroobs.LineFit[float32]`. Each call owns its error detail record; errors use the same `*astroobs.InvalidInputError` and `*astroobs.NoValueError` types and sentinels. Langley input slices are copied for the C call; C retains no Go storage.

The 14 functions without C entry points remain available in pure Go only; the cgo package comment lists them. The agreement test replays every wrapped function in both generated fixture tables, checking each implementation against the oracle and their difference against twice the row bound. One run found equal bits for 1,075 of 1,379 successful float64 rows and 1,302 of 1,350 successful float32 rows. Concurrent valid and invalid calls also pass under the race detector.

Choose `astroobs` by default for portability, all 53 functions, and lower call overhead. Choose `astroobscgo` when exact Rust result bits matter and the C build requirements fit your application. Both packages meet the shared fixture tolerances.

One Linux/amd64 run on Intel Xeon E5-2650 v4 used `GOMAXPROCS=2 go test -run '^$' -bench . -benchtime 200ms ./cgo/` from `go/`. Each benchmark uses the first successful row of its function in `values.tsv`, loads fixtures before timing, and calls the typed function without reflection in the timed loop. These timings include Go call and cgo boundary costs; they are measurements, not performance guarantees. The gate also runs all four benchmarks with `-benchtime 1x` as a smoke check.

| Benchmark | ns/op |
|---|---:|
| `BenchmarkSignalToNoiseGo` | 206.1 |
| `BenchmarkSignalToNoiseCgo` | 610.1 |
| `BenchmarkAirmassPlaneParallelGo` | 59.64 |
| `BenchmarkAirmassPlaneParallelCgo` | 363.1 |

## Settings

The package `astroobs` has the record `Settings` with the same keys, errors and written text as the Rust crate (see [the settings page](pages/settings.md)). Nothing is read when the package starts: a program calls the readers itself.

```go
s := astroobs.DefaultSettings()
s.AbZeroPoint = 48.5                              // as an attribute
_ = s.Set("rayleigh_exponent", 3.5)                // by key
_ = s.SetNamed("velocity_convention", "radio")     // a named set
_, err := s.ApplyYAML("astroobs:\n  dawes_coefficient: 120\n")   // .yml text
f, err := astroobs.SettingsFromFile("ricemath.yml") // a .yml file by its name
e, err := astroobs.SettingsFromEnv()                // RICEMATH_ASTROOBS_* variables
mag, err := astroobs.AbMagnitudeWith(&s, 2.0)       // a function with the settings
```

An error is a `*ConfigError` with `Kind`, `Line` and the byte range `Start`, `End`; an error changes nothing. `Fingerprint()` returns the 64 bit hash of `YAML()`; for the defaults it equals the Rust value. The `_with` functions are `DustExtinctionRatioWith`, `DustExtinctionCoefficientWith`, `DustExtinctionMagnitudeWith`, `StellarColourExcessWith`, `AirRefractivityWith`, `AirWavelengthFromVacuumWith`, `VacuumWavelengthFromAirWith`, `VelocityFromRedshiftWith`, `RedshiftFromVelocityWith`, `VelocityFromWavelengthWith`, `AbMagnitudeWith`, `FluxDensityFromAbWith`, `StMagnitudeWith`, `FluxDensityFromStWith`, `DawesLimitWith`, `SeeingFWHMFriedWith`, `SeeingFWHMPowerWith` and `RayleighOpticalDepthWith`. With `DefaultSettings()` each gives the result of the plain function. The `_with_u` forms are not in Go yet.
