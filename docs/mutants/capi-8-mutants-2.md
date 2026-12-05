Previously not caught: 3; killed by this row: 0; equivalent: 3.

These mutations affect test support in `capi/tests/mutants_2_run.rs`, included
under `#[cfg(test)]` by `capi/src/lib.rs`, rather than production functions.
Equivalence here is relative to the unchanged library and current call sites:
removing passing assertions preserves their result but weakens detection of
future production faults. The assertion helpers are not equivalent for arbitrary
inputs. A separate exported-API test cannot observe deletion of another test's
private assertions.

| Location in `capi/tests/mutants_2_run.rs` | Mutation | Checkable reason |
|---|---|---|
| `check_text`, line 10 | Replace body with `()` | Its only callers compare core error strings with arrays that `Fault::detail` zeroes and fills with those same strings without truncation, so removing the successful assertions preserves the current test results. |
| `dirty_detail`, line 22 | Delete unary `-` from `code: -1` | Every caller passes the detail to an export whose `finish` writes a complete replacement without reading it, so initial codes of -1 and 1 produce identical outputs. |
| `check_numbers`, line 35 | Replace body with `()` | Its callers receive `finish` details whose code equals the returned status and whose numeric fields are zero by construction in `Fault::detail`, so removing the successful assertions preserves the current test results. |

Existing independent tests in `capi/tests/mutants_6_mutants_2.rs` establish these
facts without calling the mutated helpers:

- Given either initial code sign at both airmass bounds, when the exports run,
  then `either_initial_code_is_overwritten_at_both_bounds` checks output bits
  and text against the core and checks every numeric detail field.
- Given every documented kind and varying high bits, when exported decoding runs,
  then `exported_kind_names_decode_full_codes` checks exact kinds and names.
- Given empty, exact-capacity, overlong and UTF-8 strings, when details are built,
  then `detail_text_reserves_the_last_byte_and_truncates_utf8` checks truncation,
  the final NUL and zero-filled tails.

No distinguishable production fault was found, so no redundant test or existing
source change is needed. These existing tests do not claim to kill removal of
assertions in a different test module.

Both sweeps with cargo-mutants 27.1.0 and the packet's exact offline command
reported precisely the three MISSED entries above, one unviable mutant and no
TIMEOUT; each exited 2 because of those survivors. The focused tests passed all
six integration tests and both nested no_std tests; the independent assertions
completed in 0.00 seconds. `cargo test --offline --workspace -j 2` also passed.

`nice -n 10 tools/gate.sh` exited 0 and ended with `GATE GREEN`, including
no_std, all binding checks and the XLL harness (zero failures). This row adds
only this report and the required worker notes; production code and existing
tests remain unchanged.
