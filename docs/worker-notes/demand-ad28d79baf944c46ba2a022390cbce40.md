Will inspect the XLL harness and binding guides, then add a document contract test first.
Will document every registered UDF and a harness-generated example, including unsigned installation.
Will change the named task files only, plus this required worker record; run focused checks and the project gate.
Added docs.c before the guide: exported examples, exact block comparison with first-line diagnostics, registered-name coverage and required installation wording. Next build and demonstrate missing-document failure.
Strict C compilation succeeded but initial manual link lacked Rust native libraries; switched to the exact gate native-static-libs discovery. Missing-guide failure is next, then guide creation.
- 2026-12-04T15:11:35Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-ad28d79baf944c46ba2a022390cbce40.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
Guide and single README bullet written. Wine startup is blocked by read-only /run/user/1001 even with alternate runtime/temp environment; full gate started. Example numbers will be generated through the native C API if Wine remains unavailable.
Gate stopped at exception baseline: a second include suppression is disallowed. Removed it; checking a shared smallest-scope suppression that preserves the one-exception baseline.
Wine works inside bwrap with a writable temporary runtime directory. Real harness replay: 2238 f64 rows, zero differences; empty example failed at its first line. Filled example from actual exported-UDF output, resolving lint without new exceptions.
Real harness passes the generated guide. Mutation checks reject changed, missing and extra example lines with first-line diagnostics, plus a missing registered function. Original guide restored after each run.
Missing-guide negative case also fails explicitly. Guide restored. Testing a shared source-include macro so intentional C composition retains the existing single lint exception; no lint configuration changed.
All negative checks pass and clang-tidy retains one exception. Full gate rerun uses target-local caches after a sandbox-only Go cache failure. Launcher snapshots changed HEAD during verification, so README needs comparison with the original task base.
Gate now passes Go lint and race tests; cross builds are running. Document and mutation harness checks passed under Wine. Reviewing README snapshot ancestry because launcher commits are changing HEAD during the run.
Gate still running Go cross compilation without failures. Inspecting exact README history to distinguish original base from launcher snapshots; guide and harness files are complete.
README verified byte-for-byte against original base using the system Git reader: exactly the requested bullet. The command shim shortened blob output. Full diff contains only authorized files and required notes; whitespace check passes. Gate passed Go, wasm, Perl and Python and reached MATLAB.
Final guide has 53 function rows, actual 12-significant-digit exported results and unsigned-install instructions; new checker is 79 C lines. Gate passed MATLAB replay (4467 rows, zero differences) and is approaching Excel/XLL checks.
