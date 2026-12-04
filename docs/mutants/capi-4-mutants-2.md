Previously not caught: 3; killed by this row: 0; equivalent: 3.

These survivors mutate private test support in `capi/tests/mutants_2_run.rs`,
not the C library implementation. Equivalence here concerns the existing call
sites with the unchanged implementation. Removing assertions weakens regression
coverage; the assertion helpers are not equivalent on arbitrary invalid data.
A separate exported-API test cannot observe another test's missing assertions.

| Location | Mutation | Checkable reason |
|---|---|---|
| `capi/src/../tests/mutants_2_run.rs:10`, `check_text` | Replace body with `()` | Its only callers pass the core field and reason copied into zero-initialized arrays by `Fault::detail`, so the original assertions pass and both bodies return unit without changing state. |
| `capi/src/../tests/mutants_2_run.rs:22`, `dirty_detail` | Delete `-` in `code: -1` | Every returned detail is passed to `finish`, which writes the entire struct without reading it, so either initial sign produces identical outputs. |
| `capi/src/../tests/mutants_2_run.rs:35`, `check_numbers` | Replace body with `()` | Its only callers receive the returned code and zero numeric fields from `finish` and `Fault::detail`, so the original assertions pass and both bodies return unit without changing state. |

`capi/tests/mutants_4_mutants_2.rs` adds
`f32_reused_detail_replaces_either_sentinel_sign`: given details initialized
with either sign, when the exported f32 function reuses them across invalid,
successful, null-output and successful calls, then every detail field describes
the latest call. It checks exact status, kind, kind name, output bits, all numeric
fields and set bits, and complete text including the NUL and zero tail. The core
crate supplies successful result bits and invalid-input text for the same input.
This complements the preceding row's f64 test; it does not kill assertion
deletions in an unrelated private test module. No production defect was found.

Both offline cargo-mutants 27.1.0 sweeps reported exactly the three MISSED
entries above, one additional unviable mutant, and no TIMEOUT entries (exit 2).
They used `--no-shuffle` and `-j 2` to honor the repository CPU limit, with output
under `target/mutants-capi-4`. The focused new test passed in 0.00 seconds.

`tools/gate.sh` exited 0 and ended with `GATE GREEN`, including workspace tests,
no_std tests and embedded builds, C smoke tests, and installed binding checks.
The gate used `XDG_CACHE_HOME="$PWD/target/gate-cache"` for a writable cache.
XLL checks were skipped because the Windows GNU Rust target is not installed.
No production source or existing test file was changed.
