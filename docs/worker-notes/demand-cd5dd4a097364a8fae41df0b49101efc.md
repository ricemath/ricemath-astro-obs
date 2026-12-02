Repair attempt: reduce the documentation row below the 400-line budget.
Inspect existing examples and document tests; retain all required behavior.
Run focused Go checks, mutation proof, and the declared project gate.
Existing row totals 490 lines; preserve examples and mappings while shortening prose and document-test helpers.
Shortened documentation by 75 lines; API tables and checked snippets remain intact. Focused race tests started.
Focused tests pass; simplified inventory extraction and first-mismatch reporting to keep the full row below 400 lines.
Mutation check rejected changed output at docs/go.md:192 and restored the file. Gate reached Go lint, then staticcheck failed writing its read-only default cache; retry with temporary caches.
Gate passed with temporary caches and ended GATE GREEN, including Go lint, race tests, benchmarks and cross builds. Final scope and line-budget checks remain.
Complete: row is 384 lines plus 9 lines of required notes (393 total), below 400. Five examples, two document tests, output mutation check and full gate pass; gate ended GATE GREEN. README diff is only its required two-line addition.
