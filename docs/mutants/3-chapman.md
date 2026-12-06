Previously uncaught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `src/chapman.rs:177`, `integrand` | `&&` to `\|\|` in the hyperbolic finiteness guard | Both finite values follow identical code and both nonfinite values return positive zero immediately; with only `sinh_u` nonfinite, `s` is nonfinite or zero (giving zero or a nonfinite product), and with only `cosh_u` nonfinite, `y` is nonfinite, so the later guards also return positive zero. |

`Float` is sealed to `f32` and `f64`; neither exposes floating-point exception
flags, and this function has no counter or other observable side effect.
The equivalence argument does not require `sinh` and `cosh` to overflow at
the same input.

The private tests `hyperbolic_overflow_tails_are_positive_zero_f32` and
`hyperbolic_overflow_tails_are_positive_zero_f64` in `src/chapman.rs` check
positive-zero bits on both tails, at adjacent representable inputs near
hyperbolic overflow, at the largest finite input and infinity, and at NaN.
They cover vertical and horizon rays at radius ratios one and `MAX / 4`.
These checks protect the fallback behavior; they cannot kill an equivalent
mutation. No separate integration test file is needed for the private helper.

Validation uses cargo-mutants 27.1.0 with two workers to respect the repository
CPU limit. The first complete scan tested 80 mutants: 70 caught, 9 unviable,
and the single equivalent mutation above missed; no timeout was reported.
The expected mutation-scan exit status is 2 because the equivalent mutation
remains missed.
The final full scan gave the same counts and the same sole miss, with no
timeouts. Both new tests pass in std and no_std modes in under 0.01 seconds.
Both complete runs of `tools/gate.sh`, including the run after the final
mutation scan, exited zero with the last line `GATE GREEN`.
