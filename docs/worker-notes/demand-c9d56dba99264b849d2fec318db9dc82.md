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
