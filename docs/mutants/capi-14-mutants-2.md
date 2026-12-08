Previously not caught: 3; killed by this row: 0; equivalent: 3.

The three mutations are in private test support of `capi/tests/mutants_2_run.rs`.
`capi/src/lib.rs` also includes that file as a unit-test module. The mutations are
not in production code. The helpers are private to that module, so no test in another
file or module can call them, and this row may not edit the existing file. At the
current call sites, the changed helpers give the same test result. Here, "equivalent"
means the same caller-visible behavior and the same test result at those call sites.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/../tests/mutants_2_run.rs:10`, `check_text` | Replace body with `()` | Its only callers compare the core error strings with arrays that `Fault::detail` zeroes and then fills with those same strings through `copy_text`, with no truncation, so removing assertions that pass changes no state and no test result. |
| `capi/src/../tests/mutants_2_run.rs:22`, `dirty_detail` | Delete unary `-` in `code: -1` | Each caller passes the detail to an export whose `finish` writes a full new detail without reading the old one, so either code sign gives the same outputs. |
| `capi/src/../tests/mutants_2_run.rs:35`, `check_numbers` | Replace body with `()` | Every caller gets the returned status and zero numeric fields from `finish` and `Fault::detail`, so removing assertions that pass changes no state and no test result. |

`capi/tests/mutants_14_mutants_2.rs` checks the facts in the table through the
array exports `rm_astroobs_magnitude_total` and `rm_astroobs_magnitude_total_f32`,
which rows 11 to 13 do not use. The setup is a detail with code -1 or 1 and
poisoned numeric and text fields. The inputs are a valid array, an empty array
(status 257), a non-finite value (status 257) and a null array of length zero
(null-pointer kind, parameter position 1). In each case, the status, kind
(`code & 255`), kind name, every detail field, the NUL padding and the output bits
match the core result. The tests are
`magnitude_total_replaces_poisoned_detail_for_either_code_sign`,
`magnitude_total_f32_replaces_poisoned_detail_for_either_code_sign` and
`magnitude_total_null_array_replaces_poisoned_detail`. These tests support the
reasons above. They cannot kill mutations that only remove assertions in a separate
private test module.

No production defect was found, and no production source was changed.
