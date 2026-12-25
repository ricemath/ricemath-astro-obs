# Exact numbers of the new functions (Rust)

Rule: an exact number (an integer, a fraction of two integers, a number that a standard defines, a
mathematical constant) is never rounded decimal text, and is rounded to the float type one time.

## Scope

`tools/exact_scope.txt`: `src/dust.rs`, `src/spectrum.rs`, `src/settings.rs`, `src/config.rs`. These
are all the files that the three tasks added (`dust-extinction-curves-rs.md`,
`spectrum-conventions-rs.md`, `settings-and-config-text-rs.md` name no other file). Those tasks added
no function to a file that was in the library before.

## The check

`tools/check_exact_numbers.py` (`--self-test` first, both in `tools/gate.sh`). The files have no
`#[cfg(test)]` section, so the check reads each whole file. Marks: `// cited: <source>` and
`// cited-begin: <source>` ... `// cited-end` (a number that a source measured, fitted or chose),
`// exact-ok: <reason>` (a tolerance or a limit), `// exact-ok-begin: <reason>` ... `// exact-ok-end`
(a table of constants of a formula). A mark without text stops the check.

## Changed literals

| File | Old | New |
| --- | --- | --- |
| `src/dust.rs` (`flux_corrected_for_extinction`) | `0.4 * x` | `(2.0 / 5.0) * x` (the same `f64`, the same bits) |
| `src/spectrum.rs` (`checked_refractivity`) | `l_angstrom * 1e-4` | `l_angstrom / 1e4` |
| `src/spectrum.rs` (`log10_nu_l_nu`) | `log10(C_M_S / 1e-10)` | `log10(C_M_S) + 10.0` (a logarithm: subtract the exponent) |
| `src/settings.rs` | `48.60`, `21.10`, `-0.2` | `243.0 / 5.0`, `211.0 / 10.0`, `-1.0 / 5.0` (the same bits) |

## Marks and reasons

- `src/dust.rs`: the curve tables (`SMC_BAR_G03`, `CCM89`, `CCM89_ODONNELL94`, `CALZETTI00`, the two
  stellar to nebular constants) are numbers that a paper fitted or measured: `cited-begin` with the
  paper of the item. The breaks 5.9, 0.3, 1.1, 3.3, 1.82 and 8.4 are numbers of the cited papers or
  the choice named in the code: `cited`.
- `src/spectrum.rs`: the four air index tables are coefficients of Shetrone et al. 2015 and Greisen et
  al. 2006: `cited-begin`.
- `src/settings.rs`: the default `3.1` (R_V of the CCM set) and `0.98` (the Fried factor of the
  `seeing` module) are cited values of those modules.

## Results that changed in the last bit

The `spectrum` functions that use `checked_refractivity` (the wavelength is now divided by 1e4, one
rounding, where the old code multiplied by a rounded 1e-4) and `log10_nu_l_nu` can differ by one unit
in the last place. No test tolerance needed a change; no fixture changed.

## The oracle

`tools/oracle/` was read for the new functions (`gen_spectrum.py`, `gen_wavelaw.py`, `formulas.py`):
it gives each exact number as an `mpmath` string (`"2.5"`, `"1e-10"`, an integer), which is exact at
60 digits. Nothing changes there and no fixture is made again.

## Config text

Numeric key of the tests: `stellar_to_nebular` (with `_sd`); `dust_curve.r_v` for 743/336. Tests:
`tests/exact_numbers.rs`. `settings::fraction` builds the `f64` of an integer of at most 2^53 from its
bits (no cast), and divides once. The value grammar of `.yml` and `.env` text now lets a bare value
with a `/` reach the number parser, so a text such as `1 / 3` is `BadNumber` (it was `BadSyntax`); a text
without `/` gives the same result as before. A named-set key given a bare text with `/` is an unknown
set, not a syntax error.

## Not done

Nothing of steps 1 to 6 is left. `go/snr_test.go` needs no change: `fraction` is a `pub const fn`, which
the inventory test does not list, and `fraction` is not re-exported at the crate root.
