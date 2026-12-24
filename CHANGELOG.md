# Release notes

## Unreleased

- New module `spectrum` (Rust): air and vacuum wavelengths for four named sets, the radio, optical and relativistic velocity conventions, line widths, a power-law K-correction and `log10_nu_l_nu`. See `docs/expansion/spectrum-conventions-rs.md`.
- Documentation: new guide page `docs/guide/numbers-with-an-uncertainty.md` (plain and uncertain call side by side, warnings, unavailable outputs, correlated inputs), a later section in `README.md`, and a limits and corners line for each `_u` function in `docs/pages/functions.md`. Plain calls do not change.
- Repository: the scratch folder `scratch-gate/` (logs and a helper script left by a task run) is removed; no tool, test or document used it. `tools/gate.sh` now fails when a tracked path at the repository root starts with `scratch-` or is `msg.tmp/`, and names each such path.
- Java: tests only, no change to results: `PlainCompatTest` and `tests/java_plain_compat.rs` check that every in-scope plain `double` and `float` call compiles without a cast and keeps its return type, result bits and errors; `java/README.md` has a section that shows plain and measured calls side by side.
- COBOL: `-U` entries (`RMUNC64` and the copybook `RMASTROU.cpy`) for every in-scope function: measured pairs in plain order, gradient, note and note text. Plain calls do not change.
- Java: every function with number inputs has an overload with one `Measured` per input and a `...Propagate(double[] values, double[] stdDevs, double[][] correlation)` method over the C `_propagate` call; the result has the value, the uncertainty, the full gradient and the warnings. Plain overloads do not change. `tools/gen_java_propagate.py` writes the methods.
- Ada: the stop rule of the chapman quadrature and the Ada tolerances use the machine epsilon (`Real'Model_Epsilon`) instead of `Real'Epsilon`, as Rust does. For `Float` the old value was 8 times too large and for `Long_Float` 4 times too large, so the chapman quadrature may stop one level later and a result may change in the last bits; the functions otherwise keep their values.
- Perl: every scalar function (and its `_f32` twin) accepts `{ value => ..., std_dev => ... }` hash references mixed with plain numbers and then returns a hash reference with `value`, `std_dev`, `gradient`, `warnings` and `unavailable`. Plain calls do not change. See `docs/perl.md`.

- C: optional `_propagate` exports of the uncertainty header (`ricemath_astro_obs_uncertain.h`): arrays of value and std_dev in plain input order, an optional row-major correlation matrix (NULL means independent), `out_value`, `out_std_dev`, `out_note` and an optional row-major `out_grad` with every partial derivative, also of exact inputs. Nothing is written when the call fails. A near-limit input or seam gives the `near_limit` note; the status stays 0. No change to the plain functions or their results.
- C#: NuGet package `RiceMath.AstroObs` with the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64 (none for win-arm64), and the workflow `.github/workflows/nuget.yml`. No change to the functions or their results.
- Fortran and COBOL: the five ozone functions, with tests on `tests/data/ozone.tsv`. No change to other results.
- Tests and docs only, no change to the functions or their results: `tests/plain_api_unchanged.rs` pins the plain signatures, the C header and the result bits; `docs/uncertainty-scope.md` lists the scope and the seams for numbers with an uncertainty; `benches/plain_calls.rs` and `docs/benchmarks.md` give the time per call.
- Rust: new module `ozone` with the ozone optical depth from a cross section you give (or a table), the column in Dobson units and the extinction in magnitudes. C, Java, Python, MATLAB/Octave, Excel, XLL and WebAssembly/JavaScript bindings are available in both precisions; other language bindings follow later.

## Rust crate `ricemath-astro-obs` 0.1.2 and Python package `pyrmathastroobs` 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Python package `pyrmathastroobs` 0.1.1 (2026-12-11)

- First release on PyPI: `pip install pyrmathastroobs`.
- It calls the C library through `ctypes`. Results have the same bits as the Rust library.
- It is safe to use from many threads.
- A guide in `docs/python.md` has a checked example.

## JavaScript package `@ricemath/astro-obs` 0.1.1 (2026-12-10)

- First release on npm: `npm install @ricemath/astro-obs`. It needs Node 22 or later.
- It wraps a WebAssembly module and has TypeScript types.
- A guide in `docs/wasm.md` has an example for Node.

## Rust crate `ricemath-astro-obs` 0.1.1 (2026-12-08)

- A README for users, with install steps and a table of functions.

## Rust crate `ricemath-astro-obs` 0.1.0 (2026-12-07)

- First release on crates.io, with 39 functions. Each function works with `f32` and `f64`.
- The crate has no `unsafe` code, no memory allocation, and a `no_std` mode. Math goes through `libm`, so results are the same on every platform.
- Each function returns a `Result` with an `Error` that names the input that is wrong.
- `LineFit` holds the result of `langley_fit`.
- Airmass: `airmass_plane_parallel`, `airmass_spherical`, `airmass_exponential`.
- Extinction: `observed_magnitude`, `extra_atmospheric_magnitude`, `transmission`, `extinction_from_optical_depth`, `optical_depth_from_extinction`, `langley_fit`.
- Flux density: `ab_magnitude`, `flux_density_from_ab`, `st_magnitude`, `flux_density_from_st`, `flux_nu_from_lambda`, `flux_lambda_from_nu`.
- Position in the sky: `zenith_distance`, `parallactic_angle`, `hour_angle_at_zenith_distance`.
- Magnitudes: `magnitude_from_flux_ratio`, `flux_ratio_from_magnitude`, `magnitude_sum`, `distance_modulus`, `distance_from_modulus`, `absolute_magnitude`, `magnitude_per_pixel`, `count_rate`.
- Telescope scale: `plate_scale`, `angular_size`, `size_from_angle`, `focal_plane_angle`, `focal_plane_offset`, `diffraction_limit`.
- Refraction: `refraction_from_apparent`, `refraction_from_true`, `differential_refraction`, `refraction_tan_series`.
- Signal and noise: `signal_to_noise`, `exposure_time`, `limiting_source_rate`.
- A [validation report](docs/validation-report.json) lists the worst error of every function for both number types.

## In this repository, not in a package registry

- C library (`capi/`): the 39 functions in `f64` and `f32`, status codes, and a header in `capi/include/ricemath_astroobs.h`. See `docs/c-api.md`.
- Perl, MATLAB and Octave, and Excel: build from a checkout. See `docs/perl.md`, `docs/matlab.md` and `docs/excel.md`.
- Go: `go get ricemath.com/astro-obs@v0.1.2`. To build from a checkout instead, see `docs/go.md`.
