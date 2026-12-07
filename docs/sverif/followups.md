KEY_TAIL: SVERIF-FIX-R3-1-CORE-ORACLE-CROSSWALK
TITLE: Write the core oracle route crosswalk
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the oracle portion of F1 (D2.1 to D2.16, D3.1, D3.2, D3.17, D7.3). No test is ignored; fresh_f64 and fresh_f32 stay. Write a table in docs/sverif/report.md with one line per function, type and variant naming the O, S and X route or the reason it is absent (46 rows have no S or X route; 3 airmass_spherical X values were dropped). Add S routes for the later functions only where an independent defining relation exists in tools/oracle/.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given all 53 functions and both Langley components, when docs/sverif/report.md is read, then each function has an O/S/X crosswalk line or a named reason.
2. Given the fresh table, when fresh_f64 and fresh_f32 run, then they pass and no expected value comes from Rust or a binding.
3. Given the added S routes, when tools/sverif/fresh_points.py checks them, then O and S agree to the spec bound.

KEY_TAIL: SVERIF-FIX-R3-2-CORE-SUBNORMAL-PROPS
TITLE: Cover subnormal outcomes and property gaps
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the boundary and property portion of F1 (D3.6 to D3.10, D4.6, D4.7, D7.5). Add tests for subnormal and overflow outcomes of transmission and the conversions, and for monotonicity of transmission in airmass with a random sweep of noisy regression inputs. Each test has a deliberate wrong result that it detects. Name residual limits in docs/sverif/report.md.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given both precisions, when tests/sverif.rs runs, then subnormal and overflowing inputs of the six covered functions have an explicit result or an error with kind and first argument name.
2. Given noisy regression inputs from a fixed seed, when the test runs, then both normal equations hold within the condition-scaled bound.
3. Given a deliberately wrong slope, when the test runs, then the assertion fails for it.

KEY_TAIL: SVERIF-FIX-R3-3-BINDING-ORACLE-EVIDENCE
TITLE: Add per-binding independent oracle evidence
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the binding portion of F1 (D5.5, D5.7 to D5.12). For each present binding (C, wasm, Go, Go-cgo, ctypes), add a replay of fresh O rows from tests/sverif/generated/fresh_points.tsv, or record the unavailable route in docs/sverif/report.md. List the 14 later Go-cgo functions as pending.
Files it may change: capi/tests/, wasm/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the fresh table, when each present binding suite runs, then its results match the O rows or the report names the reason.
2. Given each reachable core error, when the binding suites run, then kind, status and first input name are checked.
3. Given alternating success and failure calls, when the suites run, then results and details are replaced correctly.

KEY_TAIL: SVERIF-FIX-R3-4-DOC-SEMANTIC-AUDIT
TITLE: Audit units, ranges and order in documentation
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the documentation portion of F1 (D6.1, D6.2, D6.6) and the public-api part of D1.20. Check item by item that units, ranges, endpoints, validation order, NoValue outcomes and accuracy limits in the Rust and binding docs match spec/. List each gap by item in docs/sverif/report.md. Keep the check_fn_docs.py pass.
Files it may change: docs/sverif/report.md, tests/doc_examples.rs, src/ documentation comments only.
Limits: documentation and documentation tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each public function, when the audit runs, then each documented unit, range and error order matches its spec file.
2. Given a gap, when the report is read, then the gap is named by item with the spec line.
3. Given tools/lint/check_fn_docs.py, when it runs, then it passes.
