I will inspect the listed test helpers and the repository requirements.
I will check the three listed mutations and add caller-visible tests where they can detect a fault.
I will document equivalent mutations with code-based reasons, then run focused tests and the project gate.
The three mutations affect private test helpers only; their current callers cannot distinguish them with unchanged exports. The first mutation command needed target/ created; retry uses two workers to obey repository CPU limits.
Initial cargo-mutants sweep reproduced all three MISSED helpers, one unviable mutant, and no timeout. Added f64/f32 spherical boundary checks with both sentinel signs, NaN and negative-zero poison; documented all three equivalences.
Both new tests pass in 0.00 seconds. Focused clippy initially rejected slicing and explicit panic; replaced these with iterator checks and assertions, then clippy passed. The second sweep again reports three MISSED, one unviable, no timeouts; workspace verification is running.
Workspace tests passed, including the new tests; the full gate has passed Rust tests and is continuing through binding/build checks with a writable XDG cache under target/.
The gate passed no_std host tests, documentation, embedded builds, C99 smoke tests (337 checks), and static/shared C examples; it is now checking Go. Formatting and whitespace checks are clean.
Go lint, race tests, benchmarks and cross builds passed. The gate is building WebAssembly and will continue through remaining bindings; no change to the equivalence classification is needed.
WebAssembly replay, Perl tests, Python bindings and MATLAB/Octave replay passed. The gate reached Excel checks; production code and existing tests remain unchanged.
Finished: tools/gate.sh exited 0 with GATE GREEN, including Excel and XLL checks. All three survivors are documented as equivalent at existing call sites; two new caller-visible tests pass, and no production defect was found.
