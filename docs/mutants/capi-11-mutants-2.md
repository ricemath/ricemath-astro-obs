Previously not caught: 3; killed by this row: 0; equivalent: 3.

These mutations affect private test support in `capi/tests/mutants_2_run.rs`,
included as a unit-test module by `capi/src/lib.rs`, rather than production code.
Equivalence here means unchanged caller-visible behavior and test results at
their existing call sites with the current implementation. Removing assertions
weakens future regression detection; the assertion helpers are not equivalent
on arbitrary incorrect detail values.

| Location | Mutation | Checkable reason |
|---|---|---|
| `capi/src/../tests/mutants_2_run.rs:10`, `check_text` | Replace body with `()` | Its only callers compare the core error strings with arrays that `Fault::detail` zeroes and fills with those same strings without truncation, so deleting successful assertions changes no state or test result. |
| `capi/src/../tests/mutants_2_run.rs:22`, `dirty_detail` | Delete unary `-` in `code: -1` | Each caller passes the detail to an export whose `finish` writes a complete replacement without reading it, so starting with either code sign produces identical outputs. |
| `capi/src/../tests/mutants_2_run.rs:35`, `check_numbers` | Replace body with `()` | Every caller receives the returned status and zero numeric fields from `finish` and `Fault::detail`, so deleting these passing assertions changes no state or test result. |

`capi/tests/mutants_11_mutants_2.rs` independently checks the overwrite fact
through the f64 and f32 spherical-airmass exports. Given either initial code sign
and poisoned numeric and text fields, when the radius is zero or positive at
zenith zero, then status, kind, kind name, all detail fields, NUL padding and
output bits match the contract and core result. The two scenarios are
`spherical_f64_replaces_poisoned_detail_independently_of_code_sign` and
`spherical_f32_replaces_poisoned_detail_independently_of_code_sign`.
These tests support the equivalence explanation; they do not kill mutations
that merely remove assertions in a separate private test module.

Validation: both offline cargo-mutants 27.1.0 sweeps found these three MISSED
mutants, one additional unviable mutant and no TIMEOUT. Both exited 2 because
of the documented survivors. Two workers were used to respect the repository
CPU limit. The focused tests passed in 0.00 seconds, focused clippy passed
with warnings as errors, and `cargo test --offline --locked -j 2 --workspace`
passed. No production defect was found and no production source was changed.

The full project gate exited 0 and ended with `GATE GREEN`, including the
workspace tests and all binding checks. It ran with
`XDG_CACHE_HOME="$PWD/target/gate-cache"` to keep caches inside the checkout.
