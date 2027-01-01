Continue the retained C number-form implementation and resolve review failures.
Read repository scope and inspect the existing tests before editing.
Verify generator freshness and cross-language exclusions with focused checks.
Do not run the full gate here; the factory will run it after this session.
Existing C and COBOL generation checks and shared coverage pass; focused C examples, fixtures, API-name and COBOL tests started. Inspecting whether coverage independently checks the assembled C header.
Added independent index-to-main-header coverage and negative cases for missing declarations, rows and omission reasons; this gives criterion 1 a direct regression test beyond generator freshness.
The initial mw-test invocation collected zero tests because automatic selection replaced Rust paths; reran with explicit selection disabled and package names. C tests and workspace clippy are running; header-reader generator checks started.
C tests passed (291 examples, 7 boundary/coverage checks, 4 fixture checks); API-name and all 6 COBOL tests passed. Replaced unchecked indexing in the new coverage helper after clippy findings; rerunning tests and lint. Using actual nested Fortran generator path after two example paths proved absent.
Header-reader checks passed for retained C, PHP, Kotlin, Swift, Fortran, MATLAB and uncertainty generators. R generator does not implement --check and unexpectedly regenerated wrappers; investigating and restoring only those accidental outputs. Workspace clippy requires explicit expectation messages in the new helper.
Java BindingTest passed: 153 C functions covered, 3763 fixture rows, 4987 equal-bit native rows and concurrency/error checks. R generation now excludes exactly the generated C additions, preserves all 83 original wrappers and supports read-only --check; added a regression test.
Focused PHP, Fortran/XLL and COBOL coverage passed. The Ada plain-header coverage step reproduces the review's long list of ratio/i64 names; it does not yet honor generated-form deferrals. Fixing that checker with a negative control that preserves ordinary binding coverage.
