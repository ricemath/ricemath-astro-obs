Previously not caught: 11; killed by this row: 10; equivalent: 1.

The tests are in `tests/mutants_2_chapman_refraction.rs` and the test module of
`src/chapman.rs`; production code is unchanged.

| Location | Mutation | Regression and checkable reason |
|---|---|---|
| `chapman::quadrature`, line 125 | `-` to `+` | `vertical_ray_quadrature_has_unit_integral` checks the analytic integral of `exp(-s)` within two epsilons, which unnecessary refinement exceeds. |
| `chapman::quadrature`, line 125 | `-` to `/` | `vertical_ray_quadrature_has_unit_integral` detects the rounding error from exhausting refinement instead of stopping on agreement. |
| `chapman::quadrature`, line 125 | final `*` to `/` | `chapman_selected_fixture_is_correctly_rounded` compares bits with the generated oracle at zenith 1.3 and radius ratio 758, where the changed stopping threshold changes the result. |
| `chapman::extend_side`, line 152 | `*` to `/` | `tiny_spacing_does_not_stop_after_the_first_term` requires multiple positive contributions for a tiny running sum, where division makes the stopping threshold enormous. |
| `chapman::tail_ratio`, line 169 | `*` to `+` | `tail_threshold_is_the_documented_decimal` checks the documented `1e-20` in both precisions. |
| `horizon::hour_angle_at_zenith_distance`, line 246 | `||` to `&&` | `unreachable_hour_angle_preserves_the_geometric_error_reason` checks the geometric reason rather than the later nonfinite-result reason. |
| `refraction::refraction_shell_from_apparent`, line 314 | `||` to `&&` | `shell_apparent_negative_zero_returns_positive_zero` detects negative zero propagating through the arithmetic instead of the exact positive-zero return. |
| `refraction::refraction_shell_from_apparent`, line 318 | `>` to `>=` | `shell_grazing_outgoing_ray_is_allowed` requires success at outgoing sine exactly one. |
| `refraction::refraction_shell_from_true`, line 357 | `||` to `&&` | `shell_true_identity_and_signed_zero_are_exact` requires the exact zero return for vacuum and signed-zero zenith independently. |
| `refraction::refraction_shell_from_true`, line 364 | `||` to `&&` | `shell_true_bisection_stops_when_midpoint_rounds_to_upper_bound` checks that a rounded upper-endpoint midpoint retains the previous lower bound. |

Equivalent mutant:

| Location | Mutation | Reason |
|---|---|---|
| `chapman::integrand`, line 177 | `&&` to `||` | If either hyperbolic value is nonfinite, continuing still returns zero because the exponential is nonfinite or the final product is zero or nonfinite, which the existing guards map to zero. |

The selected oracle value is read from the existing generated fixture at test time;
no reference value or formula was copied into the test. The tiny-normal bisection test
checks the documented stopping rule and its retained lower bound, rather than claiming
correctly rounded physical refraction at underflow.

Validation: each of the eleven listed changes was also applied individually, followed by
`cargo test --offline --locked -j 2 -p ricemath-astro-obs --lib --test mutants_2_chapman_refraction`,
and restored immediately: ten changes failed their named regression and the equivalent
guard change passed. The unmutated tests pass in both default and no_std modes.
The exact repeat of the full parallel sweep waited on the initial sweep's retained
output lock. A focused parallel run additionally reported unviable builds; these
were not counted as regression kills. The subsequent sequential cargo-mutants run
selected the listed locations, including adjacent operator variants: 16 tested,
15 caught, one missed (the equivalent `integrand` guard), no unviable builds and
no timeouts. Thus all ten non-equivalent mutations in the task were also caught
by cargo-mutants. The unfiltered repeat had not completed at handoff.

The project gate passed with exit 0 and final line `GATE GREEN`, using
`XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh` so the Go lint
cache stays in a writable directory. All nine new tests completed below one second.
