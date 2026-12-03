Implement Python fixture replay tests using the Rust result stream.
Read the existing replay protocol and Python binding before writing comparisons.
Verify unset-environment failure, bit equality, function coverage, lint, and the project gate.
Keep fixture data and runtime code unchanged unless an explicitly allowed prerequisite is required.
Read the native stream and existing Python tests; the stream uses indexed function names and widened f32 result bits. CodeGraph has no indexed symbols, so named source files were read directly.
Added replay decoding, function/lane coverage, exact outcome comparisons, and missing-variable validation. Initial lint found one compound assertion; split it and formatted the new test file.
Python lint and format checks passed. Full Python tests ran with the generated native stream; checking explicit unset-variable failure before the full gate.
All 4467 replay calls matched. Coverage initially also matched an unrelated C string; narrowed extraction to FUNCTION_NAMES. Unset-variable run failed as required with the variable named. Added checks that deliberately altered outcome bits, statuses, and fields are detected in both lanes.
Focused validation passed: 283 Python tests in 1.42 seconds; all 4467 native rows replay with equal outcomes. The gate is passing Rust workspace and no_std checks so far.
The full gate reached Go lint, then staticcheck could not write its default cache outside the checkout. Rerun with XDG_CACHE_HOME inside target; no source change needed.
Gate rerun passed staticcheck and golangci-lint with the cache redirected into target. Go race tests and remaining language binding checks are running.
Suggested commit subject: test(python): replay 4467 fixture rows; pytest 1.42 s.
Go race tests passed; the gate is building the configured cross-platform Go targets. Python replay remains complete and validated.
The gate is still compiling the configured Go cross targets; no new failure has appeared.
Completed: the gate exited 0 and ended GATE GREEN with XDG_CACHE_HOME redirected into target/cache. Final Python step: 283 passed in 1.16 seconds; replay count: 4467 rows. Only the new replay test and required worker notes were authored in this session.
Final commit evidence: replay 4467 fixture rows; Python pytest step 1.16 seconds. No git writes were run; the launcher manages commits.
