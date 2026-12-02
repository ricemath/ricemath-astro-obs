I will check the plan, repository rules, and existing C API implementation.
I will complete the photometry, optics, SNR, and Langley wrappers and their Rust tests within the assigned file.
I will run the focused C API tests and declared project gate, preserving core formulas and fixtures.

I will check the plan, repository rules, and existing C API implementation.
I will complete the photometry, optics, SNR, and Langley wrappers and their Rust tests within the assigned file.
I will run the focused C API tests and declared project gate, preserving core formulas and fixtures.
Checked core signatures and error contracts; the base has no part-2 wrappers, so tests will first demonstrate missing exports.
The new tests failed on missing exports and the fit result type as expected; added 28 scalar pairs and the slice fit pair using existing call/finish helpers.
Focused compilation found redundant qualified module paths after imports were added; corrected those paths and rerunning focused tests before the gate.
All 27 focused tests passed. Gate found test complexity above the lint bound and one safety comment separated by formatting; split the affected test tables and corrected comment placement without exceptions.
Gate now passes complexity checks; rustfmt reflow still separated one safety comment, so shortened that call with local pointer bindings. Verified source has 38 scalar pairs plus the fit pair.
Clippy and all lint checks now pass. Built the shared library and inspected symbols: exactly 78 computing exports (39 per type) and 3 fixed exports; source diff adds 313 lines without lint exceptions. Full gate tests are running.
Workspace tests pass, including all 31 C API tests; validation report matches. Gate is compiling no_std tests, then documentation and the optional embedded build. No further code changes are needed.
Finished: tools/gate.sh exited 0 with GATE GREEN, including no_std tests, rustdoc and embedded build. All 31 C API tests pass; 78 computing plus 3 fixed exports verified. Only the assigned C API source and required worker notes were edited in this attempt.
