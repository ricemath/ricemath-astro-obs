# Release notes

## Unreleased

- CI: the `gate` workflow runs on push only for `main`, `dev-*` and `release/**` branches and for tags (task branches are gated on the computer before merge); pull requests still run it; a new push cancels the older run of the same ref except for tags and release branches.
- COBOL: the 16 dust and spectrum functions (`dust_extinction_ratio` to `log10_nu_l_nu`) in `RMCALL64` (double form only; the whole number that picks the curve, the air set or the convention is a `COMP-5` integer, with named constants in `RMASTRO.cpy`); `cobol/tests/dust_spectrum.cob` replays `tests/data/spectrum.tsv` and gives one invalid input each, `page_dust.cob` is the page example; sections in `cobol/README.md`.
- Tests: `cargo test` passes on a computer that has only Rust. A test that starts another program (`cc`, `c++`, `java`, `javac`, `perl`, `python3`, `grep`, `sort`) prints `SKIP: <program> is not installed` and returns; with `RICEMATH_REPO_TESTS=1` (set by `tools/gate.sh`) a missing program fails the test. Helper: `tests/tool_present/mod.rs` and `capi/tests/tool_present/mod.rs`.
- Gate prerequisites check: every child process has a 60000 ms limit (one constant, `CHILD_TIMEOUT_MS`, was 3 to 10 s), so a busy computer no longer fails it; a process stopped by the limit reports the command and the limit. The limit test is `a child process stopped by the limit names the command and the limit`.
- Fortran and Excel XLL: the 16 dust and spectrum functions (`dust_extinction_ratio` to `log10_nu_l_nu`; the whole number that picks the curve, the set or the convention is the first argument); replay of `tests/data/spectrum.tsv`, one invalid input each, and the coverage test `tests/fortran_xll_coverage.rs`. The name `set` in the task list is an argument name, not a function.
- Excel (Office.js): 32 new `_U` functions (the 22 listed and ten more: `st_magnitude`, `flux_density_from_st`, `flux_nu_from_lambda`, `flux_lambda_from_nu`, `angular_size`, `dawes_limit`, `seeing_fwhm_fried`, `seeing_fwhm_power`, `surface_brightness`, `ozone_optical_depth`), so each C function with a measured form has a `_U` function; `tools/gen_excel_u.py` writes them with the XLL list and the tables of `docs/excel.md` and `docs/excel-xll.md`. The test `excel/tests/coverage.test.ts` reads the C headers and fails, with the name, when a function or a `_U` function is missing (the short list of exceptions has a reason for each name).
- Ada: new packages `Ricemath_Astro_Obs.Dust` and `Ricemath_Astro_Obs.Spectrum` with the 26 missing functions (the dust and spectrum functions and their `_With` forms, and `Log10_Nu_L_Nu`); the coverage test `tests/coverage/ada_function_coverage.py` is in the gate and lists each C function of the plain headers that has no Ada function (the short list of exceptions has a reason for each name).
- Settings in Go and JavaScript: Go has `Settings`, `DefaultSettings`, `SettingsFromFile`, `SettingsFromEnv`, `ApplyYAML`, `ApplyEnvText`, `YAML`, `Fingerprint` and 18 `...With` functions; the WebAssembly wrapper has the class `Settings` (`get`, `set`, `setNamed`, `fromYaml`, `fromEnvText`, `yaml`, `fingerprint`) and the same `...With` members. Same keys, errors (line and byte range) and written text as Rust; the fingerprint of the defaults is equal. Neither package reads a file at start. A call without settings gives the same bits as before. Tests: `go/settings_test.go` and `wasm/tests/settings.mjs` against the Rust example `settings_results` and `tools/settings_cases/cases.tsv`.
- Ada: `Measured` overloads for `Airmass_Exponential`, `Hour_Angle_At_Zenith_Distance`, `Exposure_Time`, `Exposure_Time_Ccd`, `Limiting_Source_Rate` and `Limiting_Source_Rate_Ccd` (first half of the missing forms, with the 19 before them), and the coverage check `tests/test_bdd_ada_uncertain_coverage.py` that lists the C `_u` and `_propagate` functions with no Ada form (it is not in the gate yet). Plain calls do not change. Test program: `ada/examples/uncertain_first_half_main.adb`.
- Go and Ada: the six interpolative air mass formulas (`airmass_young_irvine`, `airmass_hardie`, `airmass_rozenberg`, `airmass_kasten_young`, `airmass_young`, `airmass_pickering`); results match `tests/data/airmass_formulas.tsv` within 1e-12 relative. JavaScript and the Excel add-in already have them.
- Ada: the coverage test `tests/test_bdd_ada_uncertain_coverage.py` is now a step of `tools/gate.sh`: the gate fails and names each C function with a `_u` or `_propagate` form that has no `Measured` overload in `ada/`. `docs/ada.md` lists the functions and has a plain example and an uncertainty example (value, standard deviation, gradient, note) from `ada/examples/doc_uncertain.adb`. Plain calls do not change.
- COBOL: the gate runs `tests/cobol_uncertain_coverage.rs`: it fails when a function with a `_u` or `_propagate` form in `capi/include/` has no `-U` entry in `cobol/` (the short list of exceptions is empty), when a removed form is not named, or when an exception has an empty reason or an entry. `tools/cobol_uncertain_coverage.py` takes `--exceptions FILE`. New user page `docs/cobol.md` with a plain and an uncertainty example (`cobol/tests/page_plain.cob`, `page_uncertain.cob`) and the list of the 57 functions. No change to results.
- Python: the workflow `wheels.yml` builds a source package that needs no built C library (the pyo3 module holds the C exports; `tools/gen_keep.py` writes `python/pyo3/src/keep.rs`) and wheels for free-threaded Python 3.14t (feature `free-threaded`); both are uploaded as `extra-*` artifacts and not published. The default wheels do not change.
- Go, JavaScript (WebAssembly numbers 61 to 76) and the Excel add-in: the dust curves (`dust_extinction_ratio` to `stellar_colour_excess`) and the spectrum conventions (`air_refractivity` to `log10_nu_l_nu`); results match the reference files within 1e-13.
- Rust: six interpolative air mass formulas in `src/airmass.rs`: `airmass_young_irvine`, `airmass_hardie`, `airmass_rozenberg`, `airmass_kasten_young`, `airmass_young` and `airmass_pickering`, with reference values from `tools/oracle/gen_airmass_formulas.py`. See `docs/expansion/air-mass-formulas.md`.
- Settings in R, Perl, Java, C# and MATLAB: each package reads the config text (`.yml` and `.env`) through the C library, with the order defaults, file (`RICEMATH_CONFIG`), environment (`RICEMATH_ASTROOBS_*`), program, settings argument, and never searches for a file. R has `settings_new` and 14 more `settings_*` functions and the argument `settings = NULL`; Perl has `Math::RiceMath::AstroObs::Settings` and the last argument `{ settings => $s }`; Java and C# have the class `Settings` and an overload with the settings for each of the 18 functions with a settings form; MATLAB and Octave have `ricemath_astroobs_settings`, `ricemath_astroobs_settings_load` and the MEX file `ricemath_astroobs_settings_mex`. A call without settings gives the same bits as before. The pages of Excel, the XLL, Fortran and COBOL say that settings are not available there.
- Settings in C and Python: the C library has the settings record as a block of the caller (`rm_astroobs_settings_size`, `_align`, `_default`, `_get`, `_set`, `_set_named`, `_get_named`, `_apply_yaml`, `_apply_env_text`, `_apply_env_var`, `_write_yaml`, `_fingerprint`, `_validate`, `_key_count`, `_info`) and the 18 `_with` exports (for example `rm_astroobs_dust_extinction_ratio_with`). The Python package has `Settings`, `Settings.from_file`, `Settings.from_env`, `load_env_file`, the module object `settings` and the argument `settings=`. At import it reads the file named by `RICEMATH_CONFIG` and the variables `RICEMATH_ASTROOBS_*`, never a folder. A call without `settings=` that takes its model or constants as arguments gives the same bits as before. The `_u` forms of `dust` are not in C or Python yet.
- Dust and spectra in other languages: the 16 functions of the `dust` and `spectrum` modules are in the C library (`rm_astroobs_dust_extinction_ratio` and 15 more, double only, a whole number picks the curve, air set or convention), C#, Java, Python (ctypes and pyo3), Perl, MATLAB and Octave and R. Fortran, COBOL and the Excel XLL do not have them yet. No change to the Rust results.
- The C release adds archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 (Linux and Windows); the normal archives stay baseline. See `docs/c-api.md`.
- Ada: new package `Ricemath_Astro_Obs.Refraction` with `Refraction_From_Apparent`, `Refraction_From_True`, `Differential_Refraction`, `Refraction_Tan_Series`, `Refraction_Shell_From_Apparent` and `Refraction_Shell_From_True` (plain calls; no form with an uncertainty yet). Tested against `tests/fixtures/` and `tests/data/`.
- Exact numbers (Rust): `tools/check_exact_numbers.py` (in the gate) refuses a rounded decimal literal in the files of `tools/exact_scope.txt`; the config text takes a fraction `p/q`; new `settings::fraction` and `Settings::set_fraction`; `Settings::yaml()` writes an exact value as a fraction. Two results can change in the last bit (`spectrum`: the angstrom to micrometre scale and the frequency of `log10_nu_l_nu`).
- Fortran and COBOL: `tools/gate.sh` now builds and runs every test of `fortran/` and `cobol/` (`fortran/tools/run_tests.sh`, `cobol/tools/run_tests.sh`); a missing `gfortran` or `cobc` (GnuCOBOL 3 or later) is an error. COBOL binding fixes found by this: `langley_fit` took a fixed length of 4 per array and now splits the table in two equal halves, the double lane reads numbers with `sscanf` (a value such as pi was one step low), and a result of -0 equals 0. No change to the Rust results or the reference data.
- New modules `settings` and `config` (Rust): the record `Settings` with cited defaults, `.yml` and `.env` config text (`apply_yaml`, `apply_env_text`, `apply_env_var`, `from_yaml`, `yaml`, `fingerprint`) and the `_with` functions that use it. With `Settings::DEFAULT` each gives the bits of the plain function. See `docs/pages/settings.md` and `docs/expansion/settings-and-config-text-rs.md`.
- New module `spectrum` (Rust): air and vacuum wavelengths for four named sets, the radio, optical and relativistic velocity conventions, line widths, a power-law K-correction and `log10_nu_l_nu`. See `docs/expansion/spectrum-conventions-rs.md`.
- C#: every in-scope function has an overload with one `Measured` per input and a `...Propagate(values, stdDevs, correlation)` method over the C `_propagate` call; the result `MeasuredResult` has `Value`, `StdDev`, `Gradient` and `Warnings`. New error kinds `Unavailable` and `InvalidLength`. Plain calls do not change. Generated by `tools/gen_csharp_propagate.py`.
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
