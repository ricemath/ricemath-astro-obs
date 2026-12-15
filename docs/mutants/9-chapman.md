Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| src/chapman.rs line 180 (`integrand`), col 29 | `&&` to `||` | The guard differs only when exactly one of `sinh_u`, `cosh_u` is finite; since `cosh >= |sinh|`, that is `sinh_u` finite and `cosh_u` infinite, where `s = exp(pi/2 * sinh_u)` is infinite and the next guard returns zero, the same value as the real guard. |
