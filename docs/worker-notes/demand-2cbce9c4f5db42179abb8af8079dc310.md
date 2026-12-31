Inspect COBOL copybooks, replay tests, and language coverage for the 14 requested names.
Add only missing CALL documentation or declarations, reusing existing replay coverage.
Regenerate COBOL gaps and run focused language and repository checks.
Do not run the whole gate; factory validation owns that run.
Confirmed all 14 names lack COBOL CALL forms; settings can use caller-owned C memory and native ABI fields. Existing COBOL runner is the focused gate entry.
Added failing replay test, then native settings copybook and documented all 14 calls; canonical config cases already live under tools/settings_cases rather than tests/data. Building C library and Rust oracle for focused replay.
Replay reached numeric case 42 and exposed NUMVAL-F rounding; switched to existing sscanf parsing convention. Focused replay and Rust integration checks now running.
All 54 shared config cases pass against Rust fingerprints and error positions. Added small-buffer and invalid-key output-preservation checks. Full COBOL folder replay and focused Rust tests are running; whole gate remains reserved for factory.
Validation passed: complete COBOL folder runner; 13 focused Rust tests via mw-test --full; generated COBOL consistency; language checker self-test and C export comparison; lint standard v1; exact-number check; diff whitespace.
Final: all 14 requested calls have documented 64-bit C ABI forms and replay coverage. New replay passes 54 cases plus metadata, small-buffer and invalid-key checks in 0.04 s with -Wall -Werror. Base comparison proves exactly 14 removals and no additions. Whole gate was not run, as instructed; factory must validate criterion 4.
