I will inspect the three numerical modules and existing tests under the repository rules.
I will add boundary and internal regression tests that distinguish the listed mutations.
I will document equivalent mutations with checkable reasons and keep production code unchanged.
I will run focused tests, mutation checks where available, and the project gate.
Added exact shell boundaries, geometric error reasons, and private tail/extension tests; the baseline mutation run is in progress.
Focused shell/error and Chapman helper tests pass; checking exact analytic normalization to distinguish convergence-stop mutations.
Analytic normalization is not bit-exact even in the original quadrature; measuring mutation effects before choosing a defensible test.
Two convergence mutations change unit-integral rounding beyond two epsilons; testing the remaining threshold mutation against generated oracle rounding.
The initial mutation run confirmed the five Chapman arithmetic survivors; stopped it to start validation of the completed regressions within the session budget.
All nine new tests pass; documented ten regression kills and one equivalent guard mutation. Gate started; repeat mutation run is waiting for the prior output lock.
- 2026-12-03T16:44:23Z launcher: no commit for 60 s; 428 s elapsed. Files changed so far: docs/mutants/2-chapman-refraction.md, docs/worker-notes/demand-c9d56dba99264b849d2fec318db9dc82.md, src/chapman.rs, tests/mutants_2_chapman_refraction.rs.
Waiting for gate and focused mutation validation; production changes remain confined to the Chapman test module.
Waiting for gate and focused mutation validation; production changes remain confined to the Chapman test module.
Waiting for gate and focused mutation validation; production changes remain confined to the Chapman test module.
Waiting for gate and focused mutation validation; production changes remain confined to the Chapman test module.
Waiting for gate and focused mutation validation; production changes remain confined to the Chapman test module.
Waiting for gate and focused mutation validation; production changes remain confined to the Chapman test module.
Focused cargo-mutants reports 13 unviable variants and an unexpected bisection survivor; checking that survivor directly before trusting counts.
Direct reproduction showed index 2 does not expose the bisection mutation; changed the test to the next representable index above vacuum and rechecking both versions.
The bisection midpoint rounds downward at the smallest subnormals; now checking a tiny normal input where the half-gap remains representable.
Direct mutation check: fn quadrature, sum - previous to sum + previous, test exit 101; restored production text.
Direct mutation check: fn quadrature, sum - previous to sum / previous, test exit 101; restored production text.
Direct mutation check: fn quadrature, T::EPSILON * sum.abs() to T::EPSILON / sum.abs(), test exit 101; restored production text.
Direct mutation check: fn extend_side, ratio * sum.abs() to ratio / sum.abs(), test exit 101; restored production text.
Direct mutation check: fn tail_ratio, e16 * e4 to e16 + e4, test exit 101; restored production text.
Direct mutation check: fn integrand, sinh_u.is_finite() && cosh_u.is_finite() to sinh_u.is_finite() || cosh_u.is_finite(), test exit 0; restored production text.
Direct mutation check: pub fn hour_angle_at_zenith_distance, hav_h < T::ZERO || hav_h > T::ONE to hav_h < T::ZERO && hav_h > T::ONE, test exit 101; restored production text.
Direct mutation check: pub fn refraction_shell_from_apparent, s <= T::ZERO || index <= T::ONE to s <= T::ZERO && index <= T::ONE, test exit 101; restored production text.
Direct mutation check: pub fn refraction_shell_from_apparent, u > T::ONE to u >= T::ONE, test exit 101; restored production text.
Direct mutation check: pub fn refraction_shell_from_true, true_zenith <= T::ZERO || index <= T::ONE to true_zenith <= T::ZERO && index <= T::ONE, test exit 101; restored production text.
Direct mutation check: pub fn refraction_shell_from_true, mid <= lo || mid >= hi to mid <= lo && mid >= hi, test exit 101; restored production text.
Direct checks verified all eleven mutations: ten failed the named new tests, and the equivalent integrand guard passed. Gate hit a read-only staticcheck cache; retrying with XDG_CACHE_HOME under target/.
- 2026-12-03T16:54:06Z launcher: no commit for 60 s; 1011 s elapsed. Files changed so far: docs/mutants/2-chapman-refraction.md, docs/worker-notes/demand-c9d56dba99264b849d2fec318db9dc82.md, src/chapman.rs, tests/mutants_2_chapman_refraction.rs.
Ten named mutations are directly killed and one is equivalent; waiting for the gate with a writable cache and sequential cargo-mutants confirmation.
Ten named mutations are directly killed and one is equivalent; waiting for the gate with a writable cache and sequential cargo-mutants confirmation.
Ten named mutations are directly killed and one is equivalent; waiting for the gate with a writable cache and sequential cargo-mutants confirmation.
Ten named mutations are directly killed and one is equivalent; waiting for the gate with a writable cache and sequential cargo-mutants confirmation.
Ten named mutations are directly killed and one is equivalent; waiting for the gate with a writable cache and sequential cargo-mutants confirmation.
Ten named mutations are directly killed and one is equivalent; waiting for the gate with a writable cache and sequential cargo-mutants confirmation.
Ten named mutations are directly killed and one is equivalent; waiting for the gate with a writable cache and sequential cargo-mutants confirmation.
Sequential cargo-mutants validation finished: 16 tested, 15 caught, one documented equivalent survivor, no unviable builds or timeouts; all ten task kills confirmed.
Ten named mutations are directly killed and one is equivalent; waiting for the gate with a writable cache and sequential cargo-mutants confirmation.
Ten named mutations are directly killed and one is equivalent; waiting for the gate with a writable cache and sequential cargo-mutants confirmation.
Ten named mutations are directly killed and one is equivalent; waiting for the gate with a writable cache and sequential cargo-mutants confirmation.
Ten named mutations are directly killed and one is equivalent; waiting for the gate with a writable cache and sequential cargo-mutants confirmation.
- 2026-12-03T17:03:21Z launcher: no commit for 60 s; 1566 s elapsed. Files changed so far: docs/mutants/2-chapman-refraction.md, docs/worker-notes/demand-c9d56dba99264b849d2fec318db9dc82.md, src/chapman.rs, tests/mutants_2_chapman_refraction.rs.
Mutation verification is complete (15 caught, one equivalent); gate is completing cross-platform and binding checks with a writable cache.
Mutation verification is complete (15 caught, one equivalent); gate is completing cross-platform and binding checks with a writable cache.
Mutation verification is complete (15 caught, one equivalent); gate is completing cross-platform and binding checks with a writable cache.
Mutation verification is complete (15 caught, one equivalent); gate is completing cross-platform and binding checks with a writable cache.
Finished: nine new tests pass, all ten non-equivalent task mutations are caught, one equivalent is documented, production code is unchanged, and the full gate exited 0 with GATE GREEN; the unfiltered mutation repeat remains incomplete behind the retained output lock.
