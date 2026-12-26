# Spectrum conventions (Rust): expansion note

Module `ricemath_astro_obs::spectrum` (`src/spectrum.rs`). All functions are `f64` and return `Result<f64, Error>`.
Wavelengths in angstrom, velocities in km/s.

## Signatures

- `const SPEED_OF_LIGHT_KM_S: f64` (299792458 / 1000)
- `enum AirFormula { VacuumTwoTerm { a, b1, c1, b2, c2 }, AirInversePowers { a0, a2, a4 } }` (public `f64` fields)
- `struct AirIndexSet { key: &'static str, citation: &'static str, valid_min: f64, valid_max: f64, formula: AirFormula }`
- consts `AIR_CIDDOR_1996`, `AIR_PECK_REEDER`, `AIR_EDLEN_1953`, `AIR_IUGG_1999` (no Edlen 1966 set)
- `enum VelocityConvention { Radio, Optical, Relativistic }`
- `air_refractivity(set: &AirIndexSet, vacuum_wavelength: f64) -> Result<f64, Error>` (n - 1)
- `air_wavelength_from_vacuum(set: &AirIndexSet, vacuum_wavelength: f64) -> Result<f64, Error>`
- `vacuum_wavelength_from_air(set: &AirIndexSet, air_wavelength: f64) -> Result<f64, Error>`
- `velocity_from_redshift(convention: VelocityConvention, redshift: f64) -> Result<f64, Error>`
- `redshift_from_velocity(convention: VelocityConvention, velocity_km_s: f64) -> Result<f64, Error>`
- `velocity_from_wavelength(convention: VelocityConvention, wavelength: f64, rest_wavelength: f64) -> Result<f64, Error>`
- `line_width_km_s(width: f64, wavelength: f64) -> Result<f64, Error>`
- `line_width_intrinsic(observed_width: f64, instrumental_width: f64) -> Result<f64, Error>`
- `k_correction_power_law(redshift: f64, spectral_index: f64) -> Result<f64, Error>`
- `log10_nu_l_nu(flux_density_jy: f64, wavelength: f64, luminosity_distance_pc: f64) -> Result<f64, Error>`

## Reading of the numbers

Read directly in the fetched PDFs: Shetrone et al. 2015, Eq. A1 and Table 10 (Ciddor, Peck and Reeder, Edlen 1953
rows, and the range 0.23 to 1.7 micrometre given for the Ciddor constants); Greisen et al. 2006, Eq. 65 (287.6155;
1.62887; 0.01360). Each equals the planner reading. The Edlen 1953 set gives no limit in the document, so its limits
are infinite. The lower limit 2000 angstrom of the functions is the one of the IUGG record, and a choice of this
library for the other sets. The Peck and Reeder set uses the limits of the Ciddor set (the document says its data reach
1.7 micrometre and gives no lower limit).

## Not read

The document arXiv:1510.07674 (IAU 2012 Resolution B2, the astronomical unit) was not fetched in this run, so
149597870700 m is `read: via` the planner record. The value is the exact definition of the au. A later run can read it.

## Measured accuracy

`tests/spectrum.rs` replays 129 rows of `tools/oracle/gen_spectrum.py` (mpmath, 60 digits, shares no code with the crate)
within 1e-13 relative, checks the round trips b/c for each set from 2010 to 25000 angstrom within 1e-13, the Ciddor
refractivity at 5000 angstrom (2.78e-4 to 2.80e-4), the set differences (below 3e-8; IUGG above Ciddor by 1.4e-5 to
1.7e-5), d/e inverses, f against d, the order radio < relativistic < optical, and one invalid input per limited argument.

## Left out, with the reason

- `_f32`, `_u` and `_propagate` forms: not written in this run (see `docs/uncertainty-scope.md`).
- `spec/spectrum.yaml` and the C, Java and other language ports: later tasks.

## Languages that have the spectrum functions now

Go (`go/spectrum.go`), WebAssembly and JavaScript (function numbers 61 to 76), and the Excel add-in. Ada: not written in this run (time). The Go and JavaScript results use the same operations as the Rust code; the fractions `2.0 / 5.0`, `299_792_458.0 / 1000.0` and `648_000.0 / pi` stay fractions. In the WebAssembly lane `f32` the f64 core runs and the result is rounded to `f32`. The Rust `UvCurve` rows (`SMC_BAR_G03`) are in the same calls as curve 3.

## Languages that have the functions in the C library and bindings

All the functions with a number result are in the C library (`rm_astroobs_air_refractivity` and 9 more), C#, Java, Python (ctypes and pyo3), Perl, MATLAB/Octave and R: double only; air set 0 to 3 and convention 0 to 2 are whole numbers. Not offered anywhere: the const `SPEED_OF_LIGHT_KM_S` and the records `AirIndexSet` and `AirFormula` (use the set number). Fortran, COBOL and the Excel XLL have them too (COBOL: double only, named constants for the whole number). No fault of the Rust code was found.
