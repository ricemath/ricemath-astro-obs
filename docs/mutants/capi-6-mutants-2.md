Previously uncaught: 3; killed by this row: 0; equivalent: 3.

These mutations target test helpers included in the C API unit test module,
not production functions. Equivalence here means the result with the current
library and the existing helper call sites; removing assertions would weaken
coverage of future library changes. The existing tests are unchanged.

| Location in `capi/tests/mutants_2_run.rs` | Mutation | Code fact establishing equivalence |
|---|---|---|
| `check_text`, line 10 | Replace body with `()` | Its only calls check the field and reason produced by `Fault::detail`, which zeroes both arrays and copies the same core strings supplied as expectations, so the assertions already succeed and removing them changes no result. |
| `dirty_detail`, line 22 | Delete unary `-` from `code: -1` | Every caller passes the detail to an export whose `finish` writes a complete new struct without reading the sentinel, so initial codes of -1 and 1 produce identical outputs. |
| `check_numbers`, line 35 | Replace body with `()` | Its callers receive `finish` details whose code matches the returned status and whose numeric fields are zero by construction in `Fault::detail`, so removing these successful assertions changes no result. |

Independent checks in `capi/tests/mutants_6_mutants_2.rs` exercise both sentinel
signs at the included and excluded airmass bounds, compare result bits and error
text with the core, and check every numeric detail directly. Additional tests
check exported kind decoding and exact names, plus empty, exact-capacity,
over-capacity and UTF-8 truncation of detail text. They do not call or modify the
original helpers, and do not claim to kill assertion-removal mutations.

Both runs with cargo-mutants 27.1.0 and the packet's exact command reported the
same three MISSED mutations listed above, one unviable mutation, and no TIMEOUT.
The focused test target passed all three tests in 0.00 seconds; the offline,
locked workspace test suite also passed.

The gate passed formatting, clippy, Rust tests, C checks and the binding checks
through Excel, then exited 1 during XLL clang-tidy: unchanged
`excel-xll/src/xll.c:37:50` uses `size_t` without directly including its header
(`misc-include-cleaner`, warnings as errors). That file is outside this row's
allowed paths; no production fix was made and the gate did not reach GATE GREEN.
