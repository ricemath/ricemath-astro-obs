Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

# Mutants of `src/chapman.rs`: equivalent mutants

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/chapman.rs` line 180, col 29 (`integrand`) | `&&` to `\|\|` in `if !(sinh_u.is_finite() && cosh_u.is_finite())` | When only one of `sinh u` and `cosh u` is finite, the finite one has a magnitude near `T::MAX`, so `s = exp((pi/2) sinh u)` is `inf` (the guard `!s.is_finite()` at line 185 returns `T::ZERO`) or `+0` (then `0 * cosh u` is NaN, and `y.is_finite()` at line 189 returns `T::ZERO`, or with a finite `cosh u` it is `+0`); every path gives positive zero. |

## Detail of the reason

The mutant skips the early return only when exactly one of `sinh u` and `cosh u` is finite. Because
`|sinh u| <= cosh u`, this happens only at the overflow edge of `|u|` (near 710 for `f64` and near
89 for `f32`, as the tests `hyperbolic_overflow_tails_are_positive_zero_f64` and `_f32` show). The four cases are:

1. `sinh u` is a large finite positive value and `cosh u = inf`: `exp((pi/2) sinh u)` is `inf`, and line 185
   returns `T::ZERO`.
2. `sinh u` is a large finite negative value and `cosh u = inf`: `s = +0`, `height(+0) = 0` (because `r > 0`),
   so `y = 1 * (0 * (pi/2) * inf) = NaN`, and line 189 returns `T::ZERO`.
3. `sinh u = +inf` and `cosh u` is finite: `s = inf`, and line 185 returns `T::ZERO`.
4. `sinh u = -inf` and `cosh u` is finite and positive: `s = +0` and `y = 1 * (+0 * (pi/2) * cosh u) = +0`,
   which has the same bits as `T::ZERO`.

A NaN `u` makes both values NaN, so the mutated condition also returns early. Each case gives `+0`, which
is the result of the real code, so the mutant is equivalent. The line-180 guard is a short path only.
It does not change any result.

A cargo-mutants 27.1.0 run on `src/chapman.rs` tested 80 mutants: 70 caught, 9 unviable, and 1 missed.
The missed mutant is the line-180 mutant in the table above.
