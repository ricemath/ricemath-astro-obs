Inspect the three surviving mutations in the existing C API test helpers.
Add tests within the assigned file set where mutations are observable; document equivalent cases.
Keep production code and existing integration tests unchanged.
Run focused tests, mutation checks when available, workspace tests and the declared gate.
The initial mutation run reproduced all three MISSED helpers (and one unviable mutation); all three are equivalent at their current call sites.
Added independent boundary, sentinel, kind-name and text-capacity checks; focused tests and the gate are running.
All three new tests passed in 0.00 seconds; formatting, clippy and lint checks passed in the gate. The final mutation run and workspace checks are in progress.
The second mutation run again reported exactly three MISSED and one unviable mutation, with no timeout; the full offline workspace suite passed. The gate is checking the remaining language bindings.
Scope review confirms only the new test, mutation report and required worker notes changed (175 lines); whitespace checks pass. Rust, C and Go gate checks have passed so far.
WebAssembly replay, Perl tests, Python binding tests and MATLAB replay passed; waiting for the gate's remaining checks and final GATE GREEN marker.
The gate exited 1 at unchanged excel-xll/src/xll.c:37:50: clang-tidy misc-include-cleaner requires a direct header for size_t; this protected path is outside the row, so it was not edited.
Finished: all three survivors have equivalence explanations, three new tests and the workspace suite pass, both mutation runs agree; full gate validation remains blocked by the unrelated XLL lint error.
- 2026-12-04T23:48:44Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-7aad6ed384f443fcad07d725a77df25f.md.
