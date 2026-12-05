Previously not caught: 3; killed by this row: 0; equivalent: 3.

The target is test support in `capi/tests/mutants_2_run.rs`, included by
`capi/src/lib.rs` under `#[cfg(test)]`, rather than the C implementation.
Equivalence below is relative to its current callers and the unchanged library:
removing a passing assertion preserves today's result but weakens detection of
future production faults. It does not make these helpers equivalent for arbitrary
inputs. A separate exported-API test cannot observe deletion of another test's
private, side-effect-free assertions.

| Location | Mutation | Checkable reason |
|---|---|---|
| `capi/tests/mutants_2_run.rs:10`, `check_text` | Replace body with `()` | Its only callers pass the core error's name and reason, which `Fault::detail` copies into zero-filled arrays with sufficient capacity, so both assertions succeed and deleting them leaves the result unchanged. |
| `capi/tests/mutants_2_run.rs:22`, `dirty_detail` | Delete unary `-` from `code: -1` | Every use passes the struct to an export whose `finish` overwrites the whole detail without reading it, so initial codes of `-1` and `1` produce identical caller-visible results. |
| `capi/tests/mutants_2_run.rs:35`, `check_numbers` | Replace body with `()` | Every caller receives a detail built by `finish` and `Fault::detail` with the returned status and zero numeric fields, so removing these successful assertions changes no observable result. |

No production defect was found. No existing test or production source is changed.
The independent tests already in `capi/tests/mutants_6_mutants_2.rs` check both
sentinel signs at both bounds, exact returned status, all numeric detail fields,
output bits and text against the core, all exported kind names, and text capacity
and UTF-8 truncation. These checks demonstrate the underlying facts; they do not
claim to kill deletion of assertions in a different test module.

The focused command
`cargo test --offline --locked -j 2 -p ricemath-astro-obs-capi --test mutants_6_mutants_2 --test mutants_2_run`
passed all six integration tests and both nested no_std tests; the independent
checks completed in 0.00 seconds. No new test is needed for a distinguishable
fault in this row, because all three listed mutants are equivalent as described.

Both sweeps with cargo-mutants 27.1.0 and the packet's exact offline command
reported the same three MISSED entries in the table, one unviable mutant, and
no TIMEOUT. Each sweep exited 2 because of the documented survivors.

`nice -n 10 tools/gate.sh` exited 0 with final line `GATE GREEN`, including
workspace tests, no_std checks and all binding checks. No file in `capi/src/`
or any existing test was changed; only this report and the required worker notes
were added.

Review verification: `excel-xll/src/xll.c` already directly includes `<stddef.h>`,
which provides `size_t` used by `slice`. The focused C API suites passed again.
Fresh mutation sweeps use `-j 2` to respect the repository CPU limit.
Both fresh sweeps again reported only the three table entries, one unviable mutant
and no TIMEOUT. `nice -n 10 tools/gate.sh` exited 0 with final line `GATE GREEN`;
XLL clang-tidy, cppcheck and the Wine harness passed, including 2,238 f64 fixture
rows with zero differences. The retained gate failure does not reproduce at this
head, so no source or test change was required.

Retained-review recheck: `nice -n 10 tools/gate.sh` exited 0 and ended with
`GATE GREEN`. In particular, XLL clang-tidy and cppcheck passed, and the Wine
harness reported 53 registrations, zero failures and 2,238 f64 fixture rows with
zero differences. The reported missing `size_t` header error does not reproduce:
`excel-xll/src/xll.c:9` directly includes `<stddef.h>`. No production or existing
test file needed an edit; the focused C API suites also passed, including their
nested no_std checks.
The fresh offline cargo-mutants 27.1.0 sweep (`-j 2`) again reported precisely
these three MISSED entries and one unviable mutant, with no TIMEOUT (14 seconds;
exit 2). All survivors are accounted for in the table above.
The final gate after this sweep also exited 0 and ended with `GATE GREEN`;
XLL lint and the Wine harness passed again.
