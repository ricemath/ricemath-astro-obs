# Air mass formulas: signatures, accuracy and what was left out

Status: the six interpolative formulas of the article "Air mass (astronomy)" of Wikipedia, section "Interpolative formulas" (read via the task text, 2026-12-24), are in `src/airmass.rs` and re-exported at the crate root. Later tasks for other languages read this page.

## Signatures (all `f32` and `f64`, `no_std`, no allocation)

```rust
pub fn airmass_young_irvine<T: Float>(zenith: T) -> Result<T, Error>
pub fn airmass_hardie<T: Float>(zenith: T) -> Result<T, Error>
pub fn airmass_rozenberg<T: Float>(zenith: T) -> Result<T, Error>
pub fn airmass_kasten_young<T: Float>(zenith: T) -> Result<T, Error>
pub fn airmass_young<T: Float>(zenith: T) -> Result<T, Error>
pub fn airmass_pickering<T: Float>(zenith: T) -> Result<T, Error>
```

`zenith` is in radians. The result is the airmass, which has no unit. Errors: `Error::InvalidInput` with name `"zenith"` for a value that is not finite or outside its range; `Error::NoValue` for a result that is not finite.

## Ranges and the true or apparent angle

| Function | Zenith angle | Range | Value at z = 0 (table) | Value at 90 degrees or the limit | Fit error at zenith |
|---|---|---|---|---|---|
| Function | Angle | Range | Value at z = 0 | Value at the top of the range | Note |
|---|---|---|---|---|---|
| `airmass_young_irvine` | true | 0 to 80 degrees | 1.000000000000 | 5.536504 | refused above 80 degrees |
| `airmass_hardie` | apparent | 0 to 85 degrees | 1.000000000000 | 10.210604 | refused above 85 degrees |
| `airmass_rozenberg` | apparent | 0 to 90 degrees | 0.999999582458 | 40.000000 | 40 exactly at 90 degrees |
| `airmass_kasten_young` | apparent | 0 to 90 degrees | 0.999711991856 | 37.919608 | about 38 at 90 degrees |
| `airmass_young` | true | 0 to 90 degrees | 1.000000363648 | 31.734862 | about 31.7 at 90 degrees |
| `airmass_pickering` | apparent | 0 to 90 degrees | 1.000000196171 | 38.749399 | about 38.8 at 90 degrees |

The table values are from `tools/oracle/gen_airmass_formulas.py` (mpmath, 50 digits), in `tests/data/airmass_formulas.tsv`. The crate matches every row within 1e-12 relative (`tests/airmass_formulas.rs`, `matches_reference_table`).

## Accuracy

- The reference values are the six equations as written in the task text. The crate reproduces them to rounding: 1e-12 relative in `f64` (test above). The `f32` form agrees with the `f64` form at 60 degrees within 1e-5 (test `single_precision_matches_double_at_sixty`).
- The fit itself: at the zenith the formula gives 1.000000000000 (Young and Irvine), 1.000000000000 (Hardie), 0.999999582 (Rozenberg), 0.999711992 (Kasten and Young), 1.000000364 (Young), 1.000000196 (Pickering). These are the fit errors at the zenith, and the tests bound them by 1e-12, 1e-12, 1e-6, 1e-3, 1e-6, 1e-6.
- At 60 degrees all six agree with `airmass_spherical` (radius ratio 6371 / 8.4) within 1 percent (test `agrees_with_spherical_within_one_percent_at_sixty`).
- Each function rises with the zenith angle over its range (test `rises_with_zenith_over_each_range`).

## Left out, with the reason

- Uncertainty forms (`_u`, `_u_f32`, `_propagate`): not added in this pass. The first-order rule is a derivative of each formula, which needs its own tests; the task allowed the later rows to add them. No function here has an uncertainty form yet.
- Reference values in the fixture table `tests/fixtures/values.tsv`: not added. The fixture rule says fixtures come from `tools/oracle/gen_fixtures.py`, which this pass does not change. The reference table is `tests/data/airmass_formulas.tsv`, made by its own generator.
- Route X (numpy float64) for these formulas: not run in this pass, because the numpy check is not part of the generator here.
- The C, Python and other bindings: left to later tasks, as the `Not in this language:` lines record.

## Languages that have the functions now

Rust, Go (`AirmassYoungIrvine` and five more, in `go/airmass.go`), Ada (`Airmass_Young_Irvine` and five more, in package `Ricemath_Astro_Obs.Airmass`), WebAssembly and JavaScript, and the Excel add-in. Every language offers all six functions. The C library and the languages over it are a separate task.
