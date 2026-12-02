Repair the CCD equation row's reported 560-line addition to fit the 400-line budget.
Preserve numerical behavior, independent oracle routes, and the existing test coverage.
Inspect the current implementation and reduce duplication within the authorized file set.
Run the focused CCD tests and tools/gate.sh before handoff.
Existing row totals 561 added code/spec lines including tests (405 excluding tests); graph index has no matching code. Reducing generator formatting and shared validation, keeping all data checks.
Generator now reuses shared fixture headers, input validation, condition scales, quadratic roots, bisection, and numpy routes. First regeneration and focused test run started; resolving Python lint before the gate.
Regenerated both data files through the shared generator; all four focused CCD tests pass. Reused the library's finite-result helper for effective noise. Full project gate is running.
First full gate ended GATE GREEN. Final cleanup also reduces repeated test setup and checks; four focused tests still pass. Checking the final aggregate line budget and rerunning the gate on the final source.
Final additions total 390 code/spec/test lines. Clippy caught missing equation backticks in shortened module docs; corrected, with final gate rerunning.
Complete: final gate ends GATE GREEN, all four CCD tests pass, generated references reproduce byte for byte, and additions fit 400 lines including these notes (excluding generated TSV data).
