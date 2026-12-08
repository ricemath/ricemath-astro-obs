Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

# Equivalent mutants of `src/chapman.rs`

| Location | Mutation | Why no test can tell it from the real code |
| --- | --- | --- |
| `src/chapman.rs` line 180, col 29 (`integrand`) | `&&` to `\|\|` in `!(sinh_u.is_finite() && cosh_u.is_finite())` | The two forms differ only when exactly one of `sinh u`, `cosh u` is not finite, and then the later code also gives `+0`: a finite `sinh u` with `cosh u = inf` makes `y` equal to `inf` or `NaN` (`0 * inf`), so the check `y.is_finite()` on line 189 returns `T::ZERO`, and `sinh u = +inf` makes `s` infinite (line 185 returns `T::ZERO`), while `sinh u = -inf` gives `s = 0`, `height = 0` and `y = 1 * (0 * half_pi * cosh u) = +0`. |

## Notes

- `cosh u >= |sinh u|` for every `u`, and a `NaN` input makes both values `NaN`, so in practice
  only the case "finite `sinh u`, infinite `cosh u`" near the overflow limit can occur; each case
  above returns a result with the same bits as `T::ZERO` (`+0`).
- `cargo mutants` was not run in this row: the command needs an approval that the session could
  not get. The list of the row (1 mutant) was used.
