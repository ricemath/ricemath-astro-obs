# PLAN: ricemath-astro-obs

Status 2026-12-01: all rows of release 0.1 are done. Release 0.1.0 is ready for the owner;
the owner publishes. Nothing is published. Plan source: the owner's `ricemathplan` directory
(domains/astro-astronomy-astrodynamics.md row ASTRO-5; 08-owner-decisions.md;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Why this crate is worth it (the plan row has no overlap note; the near neighbours)

1. astropy (BSD-3) and astroplan give some of these relations in Python only; there is no `no_std`,
   `f32`, allocation-free Rust crate for airmass, extinction, magnitudes and the CCD equation.
2. Observatory control software, exposure-time calculators and camera firmware need them on small
   targets: `no_std`, `f32` and bit-identical results through `libm` serve them.
3. Every function has two independent mpmath routes and condition-scaled fixtures (provenance clean:
   no code read), which the Python sources do not give.
4. The overlap with `ricemath-sky` (ASTRO-1) is small: sky has the empirical refraction formulas
   (Bennett, Saemundsson), this crate the Snell refraction of a given index; sky is `f64` only.
5. It is a natural base for the bindings and the wasm calculators of the plan (plan an observing night).

## Scope of release 0.1

For `f32` and `f64`, unit-neutral where the physics allows it (angles in radians):

- Airmass: plane-parallel `sec z` and the homogeneous spherical shell (the seed); the exponential
  (isothermal) spherical atmosphere, the Chapman integral (row `AIRMASS-EXPONENTIAL`).
- Refraction of a plane-parallel atmosphere from the refractive index at the observer (Snell's law),
  both directions; the differential refraction of two indices; the series `a tan z + b tan^3 z`
  with the caller's coefficients.
- Extinction: Bouguer's law in magnitudes both ways, the transmission, extinction coefficient and
  optical depth, the Langley line fit (two-pass least squares on caller slices, no allocation).
- Magnitudes: flux ratio and magnitude difference, the magnitude of two sources, the distance modulus
  both ways, the absolute magnitude, the magnitude of a pixel from a surface brightness, the count
  rate from a zero point.
- Flux densities: the AB and ST systems both ways, `f_nu` (Jy) and `f_lambda`
  (erg s^-1 cm^-2 A^-1) both ways.
- The CCD signal-to-noise equation, the exposure time for a wanted ratio, the limiting source rate.
- Plate scale, the angle of a focal-plane length and its inverse, the field angle of an offset and
  its inverse, the diffraction limit (first dark ring of the Airy pattern).
- The zenith distance, the parallactic angle and the hour angle of a given zenith distance.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate; dependency `libm` only, no dev-dependency; lint
standard v1 (`tools/lint/`, section "Lint standard v1" of `AGENTS.md`).

Adjustments to the plan row ASTRO-5 (2026-12-01, the seed's recommendation; the owner may change them):

1. Airmass models: only the physical models (plane-parallel, homogeneous and exponential spherical
   shells), which two mpmath routes check exactly. The empirical formulas (Hardie, Young and Irvine,
   Rozenberg, Kasten and Young, Young 1994, Pickering) carry fitted coefficients from papers that were
   not read: a later row adds them after a session reads the papers and records them in
   `PROVENANCE.md`.
2. Refraction: Snell's law for a plane-parallel atmosphere from a given index, and the `tan z` series
   with the caller's `a` and `b`. Refractivity formulas of air (Edlen, Ciddor) and the refraction
   integral of a spherical atmosphere are later (papers not read; data). The empirical
   Bennett/Saemundsson forms are in `ricemath-sky`.
3. Magnitude systems: AB and ST only (their zero points are definitions). Vega-based systems need
   a spectrum or zero-point table (data): the caller gives a zero point (`count_rate`) in 0.1.
4. The CCD equation without the gain, digitization and sky-estimate terms; the exposure time and the
   limiting rate are its exact inverses (quadratics).
5. Plate scale as the exact gnomonic relations, and the diffraction limit of a clear circular
   aperture (`j_{1,1} / pi`, computed by mpmath for the constant). Seeing and Dawes' empirical limit
   are later.
6. The observer's geometry (zenith distance, parallactic angle, hour angle at a zenith distance) is
   here because the airmass and the dispersion need it; frame transforms and time scales stay in
   `ricemath-sky`.

Later, not in 0.1: the empirical airmass formulas, refraction through a
spherical atmosphere, Vega zero points and filter tables, extinction models by wavelength (Rayleigh
and ozone from a caller cross section are built; aerosol models are later), the CCD equation with gain and sky-estimate terms, seeing, a comparison with astropy
or another package, the Python package (its own repository), other languages, wasm
calculators, the platform matrix of the owner decision of 2026-11-28.

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float` (`src/float.rs`), implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `FRAC_PI_2`, `LN_10`, `LOG10_E`, `AIRY_FIRST_ZERO`, `JY_PER_FLAMBDA_A2`, `NAN`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`), `From<u16>` for small integers, `to_f64`, and the operations the functions need. All transcendental operations go through `libm`. Decimal constants are quotients of `T::from(u16)` values (8.90 = `T::from(89) / T::from(10)`). |
| C2 | Units: angles in radians. Airmass: the ratio `r` of the planet radius to the height (homogeneous) or scale height (exponential) of the atmosphere. Plate scale: one length unit of the caller. Signal to noise: electrons and one time unit. Flux densities: Jy, erg s^-1 cm^-2 A^-1 and angstrom. Distances in parsec. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }` and `NoValue { reason }`. Inputs are checked first, in the order of the arguments (each stub doc lists its rules); the name is the argument name. `NoValue`: the inputs are valid but no value exists (no refracted ray, an object that never reaches a zenith distance, a zero variance, a result above the largest value of the type). Helpers in `src/error.rs`: `invalid`, `no_value`, `check_finite`, `check_positive`, `check_closed`, `check_half_open`, `check_radius_ratio`, `value`. |
| C4 | Free functions in one public module per row (`airmass` in the seed; `chapman`, `refraction`, `extinction`, `magnitude`, `fluxdensity`, `platescale`, `snr`, `horizon`). Every function name is unique in the crate, so the crate root can re-export all of them. The seed re-exports its own functions; the report row adds the other re-exports, so no function row edits `src/lib.rs`. |
| C5 | One result struct: `LineFit { slope, intercept }` (`src/types.rs`). All other results are one scalar. |
| C6 | Range bounds are the constants of `Float` rounded to the type: `T::FRAC_PI_2` of `f32` is above the exact pi/2, that of `f64` below it. The fixtures use the same rounded bounds, so an `f32` row can hold a zenith distance just beyond pi/2 (`cos z < 0`; the airmass functions handle it). |
| C7 | Stable forms (the stub docs give each method): the quotient form of the spherical chord; `n - 1` kept exact in the refraction (the `asin` of a difference written as one `asin`); the haversine forms of the zenith distance and the hour angle; `ln_1p` in the magnitude sum; `hypot` in the inverses of the CCD equation; the exp-sinh quadrature of the Chapman integral. The textbook forms fail the bounds in the hard cases (list below). |
| C8 | Accuracy. Each fixture row holds its bound: `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`), `scale = |o| + sum_i |a_i do/da_i|` (the condition of the result for a relative rounding of each input; central differences of route O at 60 digits). `k` is 32 for the closed forms, 64 for `langley_fit` and `hour_angle_at_zenith_distance`, 128 for the quadrature `airmass_exponential`. A scale-0 row must give `o` exactly. A float64 and a float32 mirror (numpy) of the stated methods met every bound of the stub functions (the closest: 0.66 of the bound, `flux_density_from_st` in f64; the quadrature mirror in f64 only). |
| C9 | Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` for all 39 functions, columns `function variant a1 .. a8 error o scale k x`. The variant is `-` for a scalar result and `slope` or `intercept` for `langley_fit` (its arguments: the airmass values, then the magnitudes). The f32 file has its own rounded inputs. Input error rows for every argument. Left out: a case within `1e-6` of a `NoValue` edge, a parallactic angle within `1e-6` of `pi`, a result below the smallest normal value of the type. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written from
the relations of spherical astronomy, photometry and geometrical optics. Each spec cites the sources that
the plan names (papers; astropy) and the usual sources of a relation (Chapman 1931; Oke and Gunn 1983;
Howell's handbook) with `read: none` and no locator. No code of another library was read or copied
(`PROVENANCE.md`). mpmath, numpy and scipy were called for values only; their source was not read.

| Route | What | Where |
|---|---|---|
| O | The defining relations in mpmath at 60 digits; the Chapman airmass as `mpmath.quad` of the line integral along the straight ray | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: `mpmath.quad` of the chord integral (spherical shell) and of Chapman's finite integral over the angle at the centre (exponential atmosphere); bisection roots of the inverse relations (refraction, exposure time, limiting rate, hour angle); the cgs form of the AB definition; `mpmath.diff` for `d lambda / d nu` and the plate scale; `mpmath.lu_solve` of the normal equations; vector geometry of the sphere (zenith distance, parallactic angle); the zero of `J1` by `mpmath.findroot`. The generator stops when O and S differ by more than `1e-30` of the scale (largest seen: `2.5e-40`) | the generator only |
| X | numpy float64 of the textbook forms, `scipy.integrate.quad`, `numpy.polyfit`: a coarse check (an `x` farther than `1e-6` scale from `o` is dropped) | the `x` column |
| P | Properties: inverse pairs, monotony, limits (zenith, horizon, large `r`), symmetries, the f32 results against f64 | `tests/common/`, the test files |

There is no independent astronomy package among the routes (astropy is not installed where the
fixtures were made; nothing was downloaded).

Hard cases in the fixtures: the spherical airmass at `z = 1e-8` with `r = 758` (the textbook
difference form loses three digits: `tests/replay_guard.rs` proves it fails, in f64 and f32) and with
`r = 1e30` (f32: `z` above pi/2); the exponential atmosphere at the horizon with `r = 1e6`; the index of air
`n = 1.000293` (the textbook `asin(n sin z) - z` loses four digits) and two indices `1.000293` and
`1.0002931`; `n sin z` near 1; the zenith distance at `h = 1e-9` with `dec = lat` (the `acos` form loses
half the digits); the magnitude sum at `-300` and `-290` (the textbook sum of the fluxes overflows in f32); a Langley fit with
airmass values `1e-7` apart; the exposure time with no read noise; `10^x` at the overflow edge.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, `tools/` or `tests/common/`. The tolerances are
set from the condition of the problem, not from the code of the row. If a row cannot meet a tolerance with
a correct method, the author does not change the fixture and writes in the commit message: the function,
the fixture rows (variant, arguments), the largest measured error in units of the fixture bound, and the
method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `airmass`, oracle, fixtures, stubs, specs, gate, lint standard v1 | - |
| AIRMASS-EXPONENTIAL | `chapman`: 1 function (exp-sinh quadrature) | - |
| REFRACTION-PLANE-PARALLEL | `refraction`: 4 functions | - |
| EXTINCTION | `extinction`: 6 functions | - |
| MAGNITUDES | `magnitude`: 8 functions | - |
| FLUX-DENSITY | `fluxdensity`: 6 functions | - |
| PLATE-SCALE | `platescale`: 6 functions | - |
| SIGNAL-TO-NOISE | `snr`: 3 functions | - |
| HORIZON-GEOMETRY | `horizon`: 3 functions | - |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all eight rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: 39 functions in f64 and f32, error details, generated header, C smoke test, fixture replay, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -5 | WebAssembly `wasm/`: C-ABI module, JavaScript wrapper and types, gate step with fixture replay, docs/wasm.md and Node example | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | ctypes package `python/`, f64/f32 calls and errors, equal-bit fixture replay, thread tests, checked example and docs/python.md | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file (disjoint
files), so the eight function rows run in parallel without conflicts. A row may call the seed modules
(`airmass`, `error`, `float`, `types`); no function row calls the module of another function row.

## Not measured or not done in the seed

- The tolerances of the stub functions are met by a numpy float64 and float32 mirror of the stated
  methods (C8), not by Rust code (no code exists yet); the Chapman quadrature was mirrored in f64 only.
- No comparison with astropy, astroplan or published tables (not installed, not read, nothing
  downloaded).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
- Exact numbers of the new functions (Rust): done; `tools/check_exact_numbers.py` is a gate step, the config text takes fractions `p/q` (`docs/expansion/exact-numbers-rs.md`).
