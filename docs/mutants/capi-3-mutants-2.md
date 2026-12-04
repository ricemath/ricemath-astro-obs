Previously not caught: 3; killed by this row: 0; equivalent: 3.

These mutations change test support, not the C library implementation. They are
equivalent for the existing calls with the unchanged implementation; the two
assertion deletions weaken the tests but cannot make a passing assertion fail.
This classification does not claim that assertion helpers are equivalent on
arbitrary invalid inputs, or that deleting assertions preserves their ability to
catch future production faults. Existing test files are outside this row's edit
scope, so their private helpers are left unchanged.

| Location | Mutation | Checkable reason |
|---|---|---|
| `capi/tests/mutants_2_run.rs:10`, `check_text` | Replace body with `()` | Every caller supplies the core error's field or reason copied by `Fault::detail` into zero-filled buffers, so both the original assertions and an empty body return normally. |
| `capi/tests/mutants_2_run.rs:22`, `dirty_detail` | Delete `-` from `code: -1` | Every use passes the detail to `finish`, which overwrites the entire struct without reading it, so starting with code `1` or `-1` produces identical observable results. |
| `capi/tests/mutants_2_run.rs:35`, `check_numbers` | Replace body with `()` | `finish` writes the returned code and `Fault::detail` zeros all numeric fields, so all existing calls satisfy the assertions and removing them leaves the suite passing. |

`capi/tests/mutants_3_mutants_2.rs` tests this overwrite property through the
exported API with both sentinel signs, at the included zero bound, the excluded
upper bound, and a null output pointer. It checks exact status, kind, kind name,
output bits, every numeric detail field, and the text including its terminating
NUL and zero tail. The successful result and invalid-input text come from the
core crate for the same input. This test demonstrates the sentinel equivalence;
it does not claim to kill mutations that merely remove other tests' assertions.

Validation used cargo-mutants 27.1.0, offline and without shuffling, with two
workers to respect the repository CPU limit. Both sweeps tested four mutants:
the three table entries were MISSED, one additional mutant was unviable, and
none timed out. The tool therefore exited 2 on both sweeps, as expected for the
three documented survivors; no production defect was found.

The focused test passed in 0.00 seconds and focused clippy passed with warnings
as errors. `tools/gate.sh` exited 0 and its last line was `GATE GREEN`, including
the workspace tests, no_std core tests, C smoke tests, and installed binding
checks. Optional embedded and WebAssembly target checks were skipped because
the targets are not installed; absent Excel add-in files were also skipped.
No production source or existing test file was changed.

Follow-up verification of the merged work reproduced the three MISSED entries
above with cargo-mutants 27.1.0; the fourth mutant was unviable and none timed
out. The focused test
`either_sentinel_sign_is_replaced_on_success_and_errors` passed in 0.00 seconds.
The assertion deletions cannot be killed by a separate exported-API test:
`check_text` and `check_numbers` are private to the existing test module, and
neither helper changes the library state or outputs.
The follow-up gate exited 0 with `GATE GREEN` using
`XDG_CACHE_HOME="$PWD/target/gate-cache"` to keep staticcheck's cache writable;
the initial run stopped because its default cache directory was read-only.
