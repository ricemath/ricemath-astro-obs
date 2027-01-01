KEY_TAIL: SVERIF-FIX-R4-1-SPECIAL-VALUE-TABLE
TITLE: Check every input with every special value
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the boundary portion of F1 (D3.1, D3.6 to D3.10, D3.17). No test is ignored. Add a table-driven test in tests/sverif.rs, in the f64 and f32 modules, that sets each floating input and each slice element of all 53 functions in turn to signed zero, a negative value, NaN, both infinities, the smallest and largest signed subnormals, MIN_POSITIVE and signed MAX, with the other inputs valid. Classify each outcome from the spec range_note: a value, NoValue, or InvalidInput with the first argument name. Add the neighbors on both sides of each named regime change (rounded angular bounds, Snell and shell escape thresholds, zero variance, degenerate regression, typed 10^x overflow and underflow). Name the residual limits in docs/sverif/report.md.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each of the 53 functions in both precisions, when the special-value test of tests/sverif.rs runs, then each input and special value has an outcome that agrees with the spec range_note.
2. Given an invalid special value, when the test runs, then the error kind and the first argument name are asserted.
3. Given each named regime change, when the test runs, then the adjacent representable inputs on both sides have an asserted outcome.
4. Given a deliberately wrong classification, when the test runs, then the test fails for it.

KEY_TAIL: SVERIF-FIX-R4-2-FRESH-X-REPLAY
TITLE: Replay route X of the fresh points against Rust
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the numerical portion of F1 (D2.1 to D2.16, D3.2). No test is ignored. Add a column x to tests/sverif/generated/fresh_points.tsv from tools/sverif/fresh_points.py (formulas.x_value, gen_ccdeq.oracle(..., "x"), gen_wavelaw.x_value and gen_shellrefraction.vector_value), with "-" for a dropped or absent X and the reason in the crosswalk. Compare Rust with the admitted X values in fresh_f64 and fresh_f32. Add fresh points near each cancellation neighborhood that the spec names. No expected value may come from Rust or a binding.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the regenerated fresh table, when tools/sverif/fresh_points.py runs twice, then the two tables are identical.
2. Given each admitted X value, when fresh_f64 and fresh_f32 run, then Rust agrees with it to the row bound.
3. Given the crosswalk in docs/sverif/report.md, when crosswalk_names_every_function_type_and_route runs, then each absent or dropped X has a reason.

KEY_TAIL: SVERIF-FIX-R4-3-PROPERTY-MUTATION-AUDIT
TITLE: Show that each property test detects a wrong result
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve the D7.5 portion of F1. No test is ignored. For each test named for monotonicity, inverse closure, edge handling or stability in the module test files and tests/sverif.rs, show in tests/sverif.rs that its assertion fails for a deliberately wrong result in f64 and in f32, or run cargo-mutants on the function it covers and record the result. List each property test with its wrong result and outcome in docs/sverif/report.md.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each named property test, when the audit runs, then docs/sverif/report.md names a wrong result that the test fails for, in both precisions.
2. Given a property test that does not fail for any wrong result, when the report is read, then it is named as a gap.
3. Given the added checks, when `cargo test --offline --test sverif` runs, then every check takes less than 5 seconds.

KEY_TAIL: SVERIF-FIX-R4-4-DOC-ORDER-AND-ACCURACY
TITLE: State validation order and accuracy limits in docs
SIZE: m
DEPENDS_ON: none
TEXT:
Resolve gaps G1 and G3 of F1 (D6.2, D6.6). No test is ignored. Add to the doc comment of each of the 14 items of G1 the order in which the inputs are checked (the argument order, as tests/doc_examples.rs undocumented_order_functions_check_in_argument_order shows). Add to each `# Precision and provenance` section the declared accuracy limit (k eps times the condition scale, from the spec or fixture header) and the subnormal and near-NoValue behaviour. Gap G2 (langley_fit airmass sign against spec/extinction.yaml:17) is an owner decision and is not in this row.
Files it may change: src/ documentation comments only, tests/doc_examples.rs, docs/sverif/report.md.
Limits: documentation and documentation tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each of the 14 items of G1, when its doc comment is read, then it states the order of input validation.
2. Given each public function, when tests/doc_examples.rs runs, then its `# Precision and provenance` section states an accuracy limit.
3. Given tools/lint/check_fn_docs.py, when it runs, then it passes.
4. Given src/, when it is compared with the base, then only documentation comment lines are changed.

STATUS OF THE FINDINGS (task ASTROOBS-SVERIF-FIX-OPEN-FINDINGS)

- R4-2 (route X replay, D2.1 to D2.16): repaired. tools/sverif/fresh_points.py skipped no table layout before and stopped with a KeyError on the later data tables; it now reads only tables that have the variant and error columns. The table is regenerated with route X: 227 rows have an admitted X value, 82 have "-" (no route X exists for them, or X lies farther than the row bound from O; the reason per function is in the crosswalk of docs/sverif/report.md). Proof: `cargo test --offline --test sverif` (fresh_f64 and fresh_f32 compare Rust with each admitted X value, 23 passed); running `python3 -I tools/sverif/fresh_points.py --date 2026-12-06 --upstream-src tools` twice gives identical tables (`cmp` is silent).
- R4-1 (special-value cross-product, D3.1, D3.6 to D3.10, D3.17): partly repaired. tests/sverif.rs non_finite_inputs_f64 and non_finite_inputs_f32 set every input of every function of the fresh table to NaN, +inf and -inf and assert InvalidInput, and that the first bad input is named; non_finite_check_fails_for_wrong_class shows the check fails for a wrong class. Still open: signed zero, negative, subnormal, MIN_POSITIVE and MAX values, and the regime-change neighbors for each function (beyond boundary_neighbors).
- R4-3 (property mutation audit, D7.5): not repaired here; still open.
- R4-4, part G1 (validation order, D6.2): repaired. The 14 doc comments of gap G1 state the argument order; proof: `cargo test --offline --doc` and `python3 tools/lint/check_fn_docs.py` pass, and tests/doc_examples.rs undocumented_order_functions_check_in_argument_order asserts the order. Part G3 (accuracy limit text, D6.6) is still open. Gap G2 needs an owner decision.
- D1.20 cannot be closed in this repository: it needs an owner-supplied, versioned upstream listing.
- No `#[ignore]` exists in tests/sverif.rs, so none was removed.
