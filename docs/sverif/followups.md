KEY_TAIL: SVERIF-FIX-R5-1-REST-OF-SPECIAL-VALUES
TITLE: Finish the special values and regime neighbors
SIZE: m
DEPENDS_ON: none
TEXT:
Close D3.1 and D3.17. In tests/sverif.rs add signed zero, negative, signed subnormal, MIN_POSITIVE and signed MAX for each input of all 53 functions in both precisions, and the adjacent inputs on both sides of each named regime change. Classify from the spec range_note. Files it may change: tests/sverif.rs, docs/sverif/report.md.
CRITERIA:
1. Given each function and input, when the test runs, then each special value has an asserted outcome.
2. Given each regime change, when the test runs, then both neighbors have an asserted outcome.

KEY_TAIL: SVERIF-FIX-R5-2-EXTREMES-AND-MUTATION
TITLE: Check finite extremes and wrong results of the properties
SIZE: m
DEPENDS_ON: none
TEXT:
Close D3.6 to D3.10 (finite extremes, typed 10^x overflow and underflow, Langley close-spaced abscissae, magnitude_total extremes, flux density edges) and D7.5 (a deliberate wrong result that each property test rejects). Files it may change: tests/sverif.rs, docs/sverif/report.md.
CRITERIA:
1. Given each listed function, when the test runs, then the extreme outcome is asserted.
2. Given a wrong result for each property, when the test runs, then it fails.

KEY_TAIL: SVERIF-FIX-R5-3-ACCURACY-DOCS
TITLE: State the accuracy limit in the item docs
SIZE: m
DEPENDS_ON: none
TEXT:
Close G3 of D6.6: state the declared accuracy limit and the subnormal and near-NoValue behavior in the `# Precision and provenance` section of each public function. Files it may change: src/*.rs, docs/sverif/report.md.
CRITERIA:
1. Given each of the 53 functions, when its doc is read, then it states the accuracy limit from its spec.

Open limits, not rows: G2 (owner decision on spec/extinction.yaml:17 against the langley_fit doc) and D1.20 (needs a versioned upstream listing that we may not use).
