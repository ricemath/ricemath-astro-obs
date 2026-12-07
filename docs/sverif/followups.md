KEY_TAIL: SVERIF-FIX-R2-1-CORE-ORACLES
TITLE: Complete fresh core oracle route evidence
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the oracle portion of F1 (D2.1–D2.16, D7.3): retain the successful 263 fresh S comparisons, add the missing later-function independent routes, and replay admitted X values against both Rust lanes. Document unmatched upstream models and dropped X values rather than claiming comparison success. No ignored tests exist to enable; retain fresh_f64 and fresh_f32.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only. Do not edit numerical implementation, original oracle definitions, main fixtures, tolerances or dependencies. If a permitted upstream remains unavailable, keep the precise limitation SKIPPED. Keep tests under one minute (new SVERIF tests under five seconds); no whole-board reads or Petri changes.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given all 53 functions and both Langley components, when tests/sverif.rs fresh_f64 and fresh_f32 run on independently generated fresh inputs, then each applicable O/S/X route has an explicit function/type/variant crosswalk in docs/sverif/report.md and admitted references meet the unchanged spec bounds.
2. Given cancellation and near-boundary inputs, when tools/sverif/fresh_points.py checks references, then O and independent S agree to the applicable spec precision and every unavailable or dropped route is named with its reason in docs/sverif/report.md.
3. Given the generated fresh inputs, when tests/sverif.rs fresh_inputs_are_absent_from_existing_tables runs, then no tuple collides with original fixtures and no expected value comes from Rust or bindings.

KEY_TAIL: SVERIF-FIX-R2-2-CORE-BOUNDARIES
TITLE: Complete core boundary and property verification
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the boundary/property portion of F1 (D3.1, D3.2, D3.6–D3.10, D3.17, D4.6, D4.7, D7.5) and the tests/sverif.rs portion of F3. Cover each input and lane with the specified special-value classes and adjacent regime values; verify transmission in both variables and noisy regression residual equations. No ignored tests exist to enable; strengthen boundary_neighbors and retain error_kind_and_first_argument_name.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only. Preserve implementation, fixtures, original oracle definitions and spec bounds. Every error assertion checks kind and first argument name where applicable; every new test runs under five seconds, all tests under one minute. No whole-board reads or Petri changes.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given both precisions and the D3 special-value and adjacent-regime inventory, when tests/sverif.rs boundary_neighbors and error_kind_and_first_argument_name run with the added cases, then each valid result or ordered invalid outcome is explicitly checked and residual coverage limits are named in docs/sverif/report.md.
2. Given nonnegative optical depth and airmass, when tests/sverif.rs transmission_and_regression_properties runs in both lanes, then transmission lies in [0,1], is nonincreasing in either input and agrees with the independent magnitude/depth relation within composed condition bounds.
3. Given noisy nondegenerate regression inputs, when tests/sverif.rs transmission_and_regression_properties runs in both lanes, then both residual normal equations and permutation invariance hold within condition-scaled bounds and deliberate incorrect results fail the assertions.

KEY_TAIL: SVERIF-FIX-R2-3-BINDING-EVIDENCE
TITLE: Complete present binding replay and error evidence
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the binding portion of F1 (D5.5, D5.7–D5.12). Inventory present APIs separately from pending extensions, then verify independent fixture outcomes, declared status mappings, slice ownership and repeated-call state. No ignored SVERIF tests exist to enable. Missing future binding surfaces are pending work, not implementation defects.
Files it may change: capi/tests/, wasm/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/, docs/sverif/report.md.
Limits: tests only. No implementation changes, dependencies, fixture edits, service calls, whole-board reads or Petri changes. Every new test runs under five seconds and all tests under one minute.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the present C, wasm, Go, Go-cgo and ctypes APIs, when their existing fixture replay suites run, then every applicable function, lane and regression component has independent O/X evidence or an explicit unavailable-route explanation in docs/sverif/report.md.
2. Given each reachable core error and declared boundary status, when capi/tests/replay.rs, wasm/tests/replay.mjs, Go binding tests and Python binding tests run with added mapping cases, then kind/status, first input name and available detail fields are retained without requiring a core panic.
3. Given alternating successful and failing slice/scalar calls, when those binding suites run, then results and error details are replaced correctly, invalid lengths are rejected and the report distinguishes pending APIs from tested surfaces.

KEY_TAIL: SVERIF-FIX-R2-4-PUBLIC-DOC-EVIDENCE
TITLE: Finish shared API examples and documentation audit
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the remaining F2 example inventory (D6.5), the airmass doctest portion of F3 (D7.4), and the semantic-documentation portion of F1 (D6.1, D6.2, D6.6). Preserve the closed precision/provenance portions. Add examples for Float and its thirteen constants listed in the report; replace is_err-only documentation checks with kind/name assertions. No ignored tests exist to enable.
Files it may change: src/ documentation only, docs/ documentation, tests/doc_examples.rs.
Limits: documentation and documentation tests only. Preserve signatures, numeric behavior, spec/oracle/fixture definitions and dependencies. Every new test runs under five seconds and all tests under one minute; no whole-board reads or Petri changes.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given Float and every public constant/type/function, when cargo test --doc runs and tests/doc_examples.rs inventories examples, then each item has a compiling example, including Float and ZERO through MANTISSA_DIGITS, and docs/sverif/report.md lists the item-level evidence for D6.5.
2. Given the horizon error example in src/airmass.rs, when its airmass_plane_parallel doctest runs, then it checks InvalidInput and the zenith input name, and preserves the successful example's documented units and bound.
3. Given each Rust and present binding public item, when the documentation audit and tools/lint/check_fn_docs.py run, then units, ranges, endpoints, input validation order, NoValue outcomes, physical exclusions and accuracy limits match the specs, with any remaining gap identified by item in docs/sverif/report.md.
