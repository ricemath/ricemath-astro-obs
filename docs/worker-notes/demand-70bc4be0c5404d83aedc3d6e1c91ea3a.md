Inspect the Chapman integrand and its existing tests within the authorized file set.
Check the reported logical-operator mutation against observable behavior.
Add a regression test if distinguishable, or document the code fact proving equivalence.
Run focused tests, mutation validation when available, and the repository gate.
The reported guard mutation appears equivalent because later finite-result checks also return zero; added private overflow-tail checks for both precisions and started the full mutation run with two workers.
Documented the equivalent guard mutation with separate arguments for each nonfinite operand; focused tests and lint checks are running while cargo-mutants establishes its baseline.
- 2026-12-06T16:21:59Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/mutants/3-chapman.md, docs/worker-notes/demand-70bc4be0c5404d83aedc3d6e1c91ea3a.md, src/chapman.rs.
Focused Chapman tests pass in std and no_std modes, including all eight fixture/property tests; clippy and formatting pass, and the gate has passed its prerequisite, provenance, spec, and lint checks so far.
The workspace test stage of the gate passed, including both new tests; no production code has changed, and the complete mutation scan is still running.
The gate passed workspace tests and the validation report comparison; its no_std suite is passing as it progresses, while mutation validation continues without a reported miss yet.
Cargo-mutants reported the expected sole guard mutation as MISSED so far; the gate passed Rust std/no_std suites, documentation, the microcontroller build, and C smoke checks.
Mutation scanning is finishing its remaining cases after the expected equivalent miss; the gate is checking Go formatting and static analysis, with no changes needed.
- 2026-12-06T16:27:34Z launcher: no commit for 60 s; 486 s elapsed. Files changed so far: docs/mutants/3-chapman.md, docs/worker-notes/demand-70bc4be0c5404d83aedc3d6e1c91ea3a.md, src/chapman.rs.
Go static analysis passed with zero issues; mutation and gate validation continue, with the sole observed miss already explained in the equivalence table.
First complete mutation run: 80 tested, 70 caught, 9 unviable, 1 equivalent miss, no timeouts; starting the required final scan followed by a fresh gate run.
The final full mutation run is underway; the equivalence document now records the first run counts and expected exit status 2, and the initial gate continues through cross builds.
The final mutation baseline passes; the initial gate has passed Go race tests and cross builds and reached WebAssembly validation.
WebAssembly replay passed all 4467 fixture rows with equal bits and Perl passed 5102 checks; the final mutation scan is still running and the gate has reached Python bindings.
Python bindings passed 286 tests; MATLAB style, lint, metrics, gateway lint, and the completed Octave tests pass, with the final mutation scan continuing.
Both validation processes remain active: the gate is completing Octave coverage and the final mutation run is checking its remaining operators; no failure or additional miss has appeared.
- 2026-12-06T16:33:08Z launcher: no commit for 60 s; 820 s elapsed. Files changed so far: docs/mutants/3-chapman.md, docs/worker-notes/demand-70bc4be0c5404d83aedc3d6e1c91ea3a.md, src/chapman.rs.
- 2026-12-06T16:34:09Z launcher: no commit for 60 s; 881 s elapsed. Files changed so far: docs/mutants/3-chapman.md, docs/worker-notes/demand-70bc4be0c5404d83aedc3d6e1c91ea3a.md, src/chapman.rs.
The final scan reported the same equivalent guard mutation; MATLAB replay passed 4467 rows with zero differences, and the gate reached Excel checks.
Final mutation scan matches the first: 80 tested, 70 caught, 9 unviable, one equivalent miss, no timeouts; the fresh gate has started and the initial gate passed all Excel tests.
The first complete gate exited zero with GATE GREEN; both mutation scans agree, and the gate rerun after the final mutation scan is finishing its binding checks.
Verified Chapman production code exactly matches the dependency head before #[cfg(test)]; the final gate has passed Excel and reached the last XLL checks.
Complete: the final gate exited zero and ended GATE GREEN; two mutation scans confirmed the single documented equivalent miss, both new tests pass in std/no_std, and production code is unchanged.
