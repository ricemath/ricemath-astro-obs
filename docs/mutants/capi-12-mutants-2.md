Previously not caught: 3; killed by this row: 0; equivalent: 3.

The three mutations are in private test support of `capi/tests/mutants_2_run.rs`,
which `capi/src/lib.rs` also includes as a unit-test module. They are not in
production code. A test in another file cannot call these private helpers, and
the existing call sites give the same test result with the changed helpers.
Equivalence here means the same caller-visible behavior and the same test
result at the current call sites. The helpers are not equivalent for arbitrary
wrong detail values: removing their assertions makes future checks weaker.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/../tests/mutants_2_run.rs:10`, `check_text` | Replace body with `()` | Its only callers compare the core error strings with arrays that `Fault::detail` zeroes and fills with those same strings without truncation, so removing assertions that pass changes no state and no test result. |
| `capi/src/../tests/mutants_2_run.rs:22`, `dirty_detail` | Delete unary `-` in `code: -1` | Each caller passes the detail to an export whose `finish` writes a full new detail without reading the old one, so either code sign gives the same outputs. |
| `capi/src/../tests/mutants_2_run.rs:35`, `check_numbers` | Replace body with `()` | Every caller gets the returned status and zero numeric fields from `finish` and `Fault::detail`, so removing assertions that pass changes no state and no test result. |

`capi/tests/mutants_12_mutants_2.rs` checks the facts named in the table through
the f64 and f32 plane-parallel airmass exports. Given a detail with code -1 or
1 and poisoned numeric and text fields, when the zenith is inside the domain,
at the excluded bound (f64) or negative, then the status, the kind
(`code & 255`), the kind name, all detail fields, the NUL padding and the output
bits match the core result. The tests are
`plane_parallel_f64_replaces_poisoned_detail_for_either_code_sign` and
`plane_parallel_f32_replaces_poisoned_detail_for_either_code_sign`. They support
the reasons above; they do not kill mutations that only remove assertions in a
separate private test module.

Validation: the offline cargo-mutants 27.1.0 run on this file found 4 mutants:
these 3 MISSED, 1 unviable (`dirty_detail` to `Default::default()`, the struct
has no `Default`) and no TIMEOUT. Two workers were used to respect the CPU
limit of the repository. No production defect was found and no production
source was changed.
