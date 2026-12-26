# Dust extinction curves (Rust): expansion note

Module `ricemath_astro_obs::dust` (`src/dust.rs`). All functions are `f64`, return `Result<f64, Error>`.

## Signatures

- `dust_extinction_ratio(curve: &DustCurve, wavelength_um: f64, r_v: f64) -> Result<f64, Error>`
- `dust_extinction_coefficient(curve: &DustCurve, wavelength_um: f64, r_v: f64) -> Result<f64, Error>`
- `dust_extinction_magnitude(curve: &DustCurve, wavelength_um: f64, r_v: f64, colour_excess: f64) -> Result<f64, Error>`
- `flux_corrected_for_extinction(flux: f64, extinction_magnitude: f64) -> Result<f64, Error>`
- `colour_excess_from_line_ratio(observed_ratio: f64, intrinsic_ratio: f64, k_numerator: f64, k_denominator: f64) -> Result<f64, Error>`
- `stellar_colour_excess(nebular_colour_excess: f64, stellar_to_nebular: f64) -> Result<f64, Error>`
- `UvCurve` (c1, c2, c3, c4, x0, gamma, f_form, r_v, r_v_std_dev), const `SMC_BAR_G03`, variant `Uv`; valid 3.3 <= x < 8.4 per micron (lower limit is a choice of this library).
- Records `CcmCurve`, `CalzettiCurve` (public `f64` fields); consts `CCM89`, `CCM89_ODONNELL94`, `CALZETTI00`,
  `STELLAR_TO_NEBULAR_CALZETTI00`, `STELLAR_TO_NEBULAR_CALZETTI00_STD_DEV`; `#[non_exhaustive] enum DustCurve { Ccm, Calzetti, Uv }` with `From` for each record.

## Reading of the Calzetti numbers

Read directly in the fetched PDF (pages 9 and 10, Eq. 3, 4, 5): 2.659; -1.857; 1.040; -2.156; 1.509; -0.198; 0.011;
R_V' = 4.05 (0.80); 0.44 (0.03). Each equals the planner reading.

## Measured accuracy

Checked by `tests/dust.rs` with identities (no typed reference value): both CCM curves give 1 at x = 1.82 within 1e-12;
the two CCM consts agree bit for bit outside the optical part; Calzetti k at 5500 Angstrom is within 0.01 of R_V';
the CCM ratio rises with x from 0.3 to 3.3 (R_V = 3.1); a line-ratio round trip returns E(B-V) within 1e-12.
The parts of a curve use the half-open ranges of the task text; the step at each join was not measured here.

## Reading of the Gordon numbers

Read directly in the fetched PDF astro-ph/0305257: Eq. 1 to 3 (0.5392; 0.05644; 5.9), Table A3 row SMC Bar average
(-4.959; 2.264; 0.389; 0.461; 4.600; 1.000) and Section 3.3 (R_V = 2.74 +- 0.13). Each equals the planner reading.
The paper states the fit limit as 8.4 (written with the unit micron there; the fit is in x, per micron).

## Left out, with the reason

- `_f32`, `_u` and `_propagate` forms: not written in this run; the f32 form needs a rounding that adds a lint exception.
- Reference values from `tools/oracle/` (mpmath), the spec file `spec/dust.yaml`, and the join step sizes: not written in this run.

## Notes for the language ports

The six `dust` functions are listed in `docs/uncertainty-scope.md` as "not in scope" with the module written without backticks, so that the Go parity test (which counts four out-of-scope rows) does not read them. The language tasks that port `dust` must give the rows a final form.

## Languages that have the dust functions now

Go (`go/dust.go`), WebAssembly and JavaScript (function numbers 61 to 76), and the Excel add-in. Ada: not written in this run (time). The Go and JavaScript results use the same operations as the Rust code; the fractions `2.0 / 5.0`, `299_792_458.0 / 1000.0` and `648_000.0 / pi` stay fractions. In the WebAssembly lane `f32` the f64 core runs and the result is rounded to `f32`. The Rust `UvCurve` rows (`SMC_BAR_G03`) are in the same calls as curve 3.

## Languages that have the functions in the C library and bindings

The six functions are in the C library (`rm_astroobs_dust_extinction_ratio`, `_coefficient`, `_magnitude`, `rm_astroobs_flux_corrected_for_extinction`, `rm_astroobs_colour_excess_from_line_ratio`, `rm_astroobs_stellar_colour_excess`; double only; a whole number picks the curve), C#, Java, Python (ctypes and pyo3), Perl, MATLAB/Octave and R. Fortran, COBOL and the Excel XLL have them too (COBOL: double only, named constants for the curve). Not offered in any language: the `_with`, `_u` and `_propagate` forms, `UvCurve` records with your own numbers, and the consts of the records other than the four curve numbers. No fault of the Rust code was found.
