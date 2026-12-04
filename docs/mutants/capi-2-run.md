Previously not caught: 1; killed by this row: 1; equivalent: 0.

The default C API suite now runs `cargo test --offline --locked -j 2
--manifest-path capi/Cargo.toml --no-default-features --lib mutants_2_run::`.
The new test file is also a unit-test module only when testing without `std`.
This uses the host test harness without building a no_std shared library.
No production implementation is changed.

| Location | Mutation | Result and checkable reason |
|---|---|---|
| `capi/src/lib.rs:62`, no_std `run` | Replace `Ok(f())` with `Ok(Ok(Default::default()))` | Caught by `no_std_run_is_exercised_by_the_default_suite`: the nested build activates this function, whose unconstrained output type `O` does not implement the `Default` bound required by the replacement. |

There are no equivalent mutants. The regression also checks observable behavior:
`run_preserves_core_success_in_both_precisions` compares exported f64/f32 output
bits with the core at zero and an interior input, and
`run_preserves_core_error_at_excluded_bound` checks the excluded upper bound,
exact status 257, kind 1, name `invalid_input`, unchanged output, and the core's
field and reason with NUL termination and zero numeric detail fields.
These two tests run in both feature modes; the default-suite test cannot recurse
because it is compiled only with the `std` feature.

Validation uses cargo-mutants 27.1.0, offline, without shuffling, with two workers
instead of four to follow the repository CPU limit. The first run tested 44
mutants: 39 caught, 5 unviable, zero missed and zero timeouts. The reported no_std
`run` mutant was classified as caught, not equivalent or unviable.
The final rerun gave the same totals: 44 tested, 39 caught, 5 unviable,
zero missed and zero timeouts. The workspace tests passed; the new default
suite completed in 0.51 seconds, including the two no_std unit tests.
The full `tools/gate.sh` exited 0 and ended with `GATE GREEN` with
`XDG_CACHE_HOME`, `GOCACHE`, and `GOLANGCI_LINT_CACHE` directed under `target/`
to keep tool caches writable. Its optional microcontroller and WebAssembly
checks were skipped because their Rust targets are not installed.

The current checkout already contains this regression. Revalidation preserves the
existing tests and production code. The focused command is
`cargo test --offline --locked -j 2 -p ricemath-astro-obs-capi --test mutants_2_run`;
all three tests passed, and the nested no_std test completed in 3.57 seconds
including compilation.
Both current-head mutation sweeps reproduced 44 tested, 39 caught, five unviable,
zero missed, and zero timeouts, using two workers for the repository CPU limit.
The current-head gate exited 0 and ended with `GATE GREEN`, including the MATLAB
MEX checks and Octave tests. Microcontroller and WebAssembly target checks were
skipped because the required Rust targets are not installed.
