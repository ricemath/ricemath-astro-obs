Previously not caught: 3; killed by this row: 3; equivalent: 0.

All three mutations are in private test helpers of `capi/tests/mutants_2_run.rs`,
not in production code. `capi/tests/mutants_15_mutants_2.rs` copies the text of
the helpers into a probe program, builds it with `rustc` and runs it, so a changed
helper changes the result. `capi/tests/mutants_14_mutants_2.rs` and its document
list these mutations as equivalent; the probe replaces that finding.

| Location | Mutation | Killed by, and the checkable reason |
|---|---|---|
| `capi/tests/mutants_2_run.rs`, `check_text` | Replace body with `()` | `check_text_rejects_wrong_text_and_padding` requires the helper to fail on a wrong byte or on padding that is not NUL. |
| `capi/tests/mutants_2_run.rs`, `dirty_detail` | Delete `-` in `code: -1` | `dirty_detail_poisons_every_field` requires the code -1. |
| `capi/tests/mutants_2_run.rs`, `check_numbers` | Replace body with `()` | `check_numbers_rejects_each_wrong_number` requires the helper to fail on each wrong number. |

Each mutation was made by hand, the new tests were run, and the change was undone:
the named test failed each time and the other two passed. The `cargo mutants`
command was not run on this head, because the session did not permit it.

The probe depends on the helpers staying between `fn check_text` and the first
`#[test]` of that file. No production defect was found.
