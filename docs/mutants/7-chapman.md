Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason it is equal |
|---|---|---|
| `src/chapman.rs` line 180, col 29 (`integrand`) | `&&` to `\|\|` in `!(sinh_u.is_finite() && cosh_u.is_finite())` | When exactly one of `sinh_u` and `cosh_u` is not finite, the later code also returns positive zero, because `s` is then not finite (the guard on `s` returns zero) or is zero, which makes `s * half_pi * cosh_u` positive zero or NaN (the guard on `y` returns zero for NaN). |

The same mutant is listed as equivalent in `3-chapman.md`, `4-chapman.md`, `5-chapman.md`
and `6-chapman.md` of this folder. A mutation scan reports it as MISSED again until the
scan is told to skip it or the code of `integrand` changes.

This row adds no test, because no test can kill an equivalent mutant. The tests
`hyperbolic_overflow_tails_are_positive_zero_f32` and
`hyperbolic_overflow_tails_are_positive_zero_f64` in `src/chapman.rs` already check the
positive-zero result on both tails.

The mutation was made by hand and `cargo test --offline` passed with it, then it was
undone. The `cargo mutants` scan was not run in this row, because the command needed an
approval that the session did not have.
