# X14: ozone extinction by wavelength

Status: built in Rust (task ASTROOBS-OZONE-RS, 2026-12-22). The earlier task of this item built nothing,
because it could not change the generator, the specs or `src/lib.rs`; this task could.

## New Rust functions

Module `ricemath_astro_obs::ozone` (`src/ozone.rs`), spec `spec/ozone.yaml`, reference values
`tests/data/ozone.tsv` and `tests/data/ozone_f32.tsv` from `tools/oracle/gen_ozone.py`
(mpmath at 60 digits, numpy float64 as second route), tests `tests/ozone.rs`. The functions are
not re-exported at the crate root yet: the language bindings and the user pages key on the
root re-exports, and the next tasks add them with the bindings.

```rust
pub fn ozone_column_from_dobson<T: Float>(dobson: T) -> Result<T, Error>
pub fn ozone_optical_depth<T: Float>(cross_section: T, dobson: T) -> Result<T, Error>
pub fn ozone_cross_section_interpolated<T: Float>(wavelengths: &[T], cross_sections: &[T], wavelength: T) -> Result<T, Error>
pub fn ozone_optical_depth_from_table<T: Float>(wavelengths: &[T], cross_sections: &[T], wavelength: T, dobson: T) -> Result<T, Error>
pub fn ozone_extinction_magnitude<T: Float>(optical_depth: T, airmass: T) -> Result<T, Error>
```

Units: cross section in cm^2 per molecule; column in Dobson units (the first function gives
molecules per cm^2); wavelengths in any one unit, the same for the table and the query; optical depth
has no unit; the extinction is in magnitudes. Errors: `InvalidInput` with the name of the argument
(`dobson`, `cross_section`, `wavelengths`, `cross_sections`, `wavelength`, `optical_depth`, `airmass`),
`NoValue` for a result that is not finite. The table slices need no allocation. No extrapolation.

## Derivations (no paper read; `read: none`, `locator: missing`)

- 1 DU = 0.01 mm of pure gas at 273.15 K and 101325 Pa = `101325e22 / (1380649 * 27315)` cm^-2, from the
  ideal gas law with the exact SI Boltzmann constant.
- `tau = sigma N` (Bouguer's law for one absorber with a height-independent cross section).
- `dm = 2.5 log10(e) tau X`.
- Linear interpolation of the table.

No cross-section data and no fitted constant are in the crate.

## Left out, with the reason

- Cross-section tables (Chappuis, Huggins, Hartley bands): data with no source recorded in
  `PROVENANCE.md`; the caller gives the values.
- Temperature dependence of the cross section and the ozone layer height in the airmass: no derivation
  without a source; the caller can use `airmass_exponential` or `airmass_spherical` for the airmass.
- Aerosol models: a later item.
- Perl, Fortran, COBOL, Go,
  Ada still need the five functions and their reference replay tests.

## Language binding status

All five functions are available in the C ABI and Java, in double and single precision.
Python (ctypes and pyo3), WebAssembly and JavaScript expose the same five functions
in both precisions. R has header-generated wrappers; its ozone tests and examples remain.
MATLAB/Octave has all five wrappers, with native replay and executable examples.
Its independent ozone reference tolerance checks pass in both precisions.
Their Node replay checks the ozone reference files in place with the Rust tolerance,
including invalid inputs. Existing WebAssembly function numbers remain unchanged.
The Excel add-in exposes all five functions, with native replay and checked page examples.
The XLL exposes all five functions; its Wine harness covers all 61 C functions and
replays 2381 double-precision rows with no differences.
The other language bindings listed above remain continuation work.

## Earlier status (kept)

| Function | Status | Where |
|---|---|---|
| Rayleigh extinction by wavelength | present | `rayleigh_optical_depth` in `src/extinction.rs` |
| Power-law extinction by wavelength | present | `optical_depth_power_law`, `angstrom_exponent` in `src/extinction.rs` |

## Remaining user-page work

The C user page still needs the five ozone sections. R has generated wrappers but
still needs ozone reference replay and checked examples on its user page. The Perl,
Fortran, COBOL, Go and Ada ports listed above need their wrappers or native ports,
reference tests, invalid-input checks and user-page sections.

Languages: the five ozone functions are now also in Fortran and COBOL (generated from the C header;
tests `fortran/test/ozone_replay.f90` and `cobol/tests/ozone_template.cob`).
