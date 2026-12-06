KEY_TAIL: SVERIF-FIX-1-VALIDATION
TITLE: Complete SVERIF oracle, boundary and binding evidence
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F1 and F3: add fresh S/X checks, deliberate boundary neighbors, transmission/regression residual properties and binding error-category checks; strengthen kind/name assertions. No ignored tests to enable. May change tests/, capi/tests/, wasm/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/, tools/sverif/ and docs/sverif/report.md; preserve generated oracle definitions and main fixtures. Treat pending binding additions as pending work, not missing-function defects. Limits: tests only. Add no dependencies. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given all 53 functions, when tests/sverif.rs fresh_f64/fresh_f32 and new boundary/property tests run, then O/S and available X agree within spec bounds and every previously skipped numerical statement has explicit evidence.
2. Given the present binding APIs, when their replay/error tests run, then each applicable function/lane and reachable error category is checked against independent fixture outcomes; pending surfaces remain identified in docs/sverif/report.md.
3. Given invalid inputs, when strengthened Rust error tests run, then kind and first argument name are asserted; every new test runs under one minute and no whole-board read or Petri change is introduced.

KEY_TAIL: SVERIF-FIX-2-DOCUMENTATION
TITLE: Document per-item precision, provenance and examples
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve F2: document f32 evaluation and citation/no-text-read disclosures for public numerical items and add compilable public type/constant examples. No ignored tests to enable. May change src/ documentation, tests/sverif.rs and docs/sverif/report.md; preserve signatures, formulas and numeric behavior. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given public numerical docs, when the semantic audit and tools/lint/check_fn_docs.py run, then every item states units, domain, f32 evaluation and honest provenance; report rows D4.19 and D6.1–D6.4 have item-level evidence.
2. Given public types/constants, when cargo test --doc runs, then examples for Error, LineFit and applicable constants compile with documented results; D6.5 is backed by the examples.
3. Given the documentation change, when tests/sverif.rs and the gate run, then tests remain under one minute, protected numerical behavior is preserved, and no whole-board read or Petri change occurs.
