Previously not caught: 3; killed by this row: 0; equivalent: 3.

These mutations are in test support code in `capi/tests/mutants_2_run.rs`, not in a production
function. A test in another file cannot observe the removal of assertions in this file, and the
existing call sites give the same result with the changed helpers. The helpers are not equivalent for
arbitrary inputs; the equality holds for the current library and the current callers.

| Location in `capi/tests/mutants_2_run.rs` | Mutation | Checkable reason |
|---|---|---|
| `check_text`, line 10 | Replace body with `()` | Its callers compare core error strings with arrays that the export zero-fills and fills without truncation, so removing the passing assertions keeps the test result. |
| `dirty_detail`, line 22 | Delete unary `-` from `code: -1` | Every caller passes the detail to an export that writes a full replacement without reading it, so initial codes -1 and 1 give equal outputs. |
| `check_numbers`, line 35 | Replace body with `()` | Its callers get details whose code equals the returned status and whose numeric fields are zero by construction, so removing the passing assertions keeps the test result. |

Independent tests that do not call these helpers already check the exported codes, kinds, kind names,
text truncation and the final nul in `capi/tests/mutants_6_mutants_2.rs`. No fault in the real code was
found, so this row adds no test and changes no source. `cargo mutants` could not be run on this
machine, so the list comes from the row text and the three places were read by hand.
