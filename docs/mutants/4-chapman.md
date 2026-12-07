Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason it is equal |
|---|---|---|
| `src/chapman.rs:180`, `integrand` | `&&` to `\|\|` in `!(sinh_u.is_finite() && cosh_u.is_finite())` | When only one of `sinh_u` and `cosh_u` is not finite, the later guards still give positive zero: `sinh_u = +inf` or NaN makes `s` not finite (return 0), `sinh_u = -inf` gives `s = 0`, `height(0) = 0` and `y = 1 * (0 * pi/2 * cosh_u) = +0`, and `cosh_u = +inf` with a finite `s` makes `s * pi/2 * cosh_u` infinite or NaN, so `y` is not finite (return 0). |

Each case in the table follows the code of `integrand` and `height` in `src/chapman.rs`.
`Float` is sealed to `f32` and `f64`. It has no floating-point exception flags, and
`integrand` has no counter or other side effect, so no test can see which guard returned
the zero.

The private tests `hyperbolic_overflow_tails_are_positive_zero_f32` and
`hyperbolic_overflow_tails_are_positive_zero_f64` in the `#[cfg(test)]` module of
`src/chapman.rs` already check positive-zero bits on both tails. They use the adjacent
inputs near hyperbolic overflow, the largest finite input and NaN. These tests protect
the fallback, but they cannot kill an equivalent mutant. This row adds no test file,
because a test with no mutant to kill would only repeat these checks.

This row did not find an error in the code. The scan command of the row (cargo-mutants
27.1.0) was run at the head of the row. The scan lists 80 mutants. The full run stopped
with "interrupted" after 69 mutants, so the 12 mutants of `height` were run again with
`--re "in height"`: 17 caught, 1 unviable. Together the runs tested all 80 mutants.
This mutant was the only MISSED mutant, and there was no TIMEOUT.
