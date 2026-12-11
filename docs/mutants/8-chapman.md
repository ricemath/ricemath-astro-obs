Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

`cargo mutants` was not run in this session; the mutant was checked by reading `integrand` in `src/chapman.rs`. Production code and tests are unchanged.

| Location | Mutation | Reason it is equal |
|---|---|---|
| `chapman::integrand`, line 180 (`sinh_u.is_finite() && cosh_u.is_finite()`) | `&&` to `||` | If only one of `sinh` and `cosh` is finite, the later code still returns 0: a large positive `sinh` makes `s` infinite, and a large negative `sinh` makes `s` zero so `s * half_pi * cosh_u` is `0 * inf = NaN`, which the final `y.is_finite()` check maps to 0. |
