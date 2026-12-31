Inspect COBOL copybooks, replay tests, and language coverage for the 14 requested names.
Add only missing CALL documentation or declarations, reusing existing replay coverage.
Regenerate COBOL gaps and run focused language and repository checks.
Do not run the whole gate; factory validation owns that run.
Confirmed all 14 names lack COBOL CALL forms; settings can use caller-owned C memory and native ABI fields. Existing COBOL runner is the focused gate entry.
Added failing replay test, then native settings copybook and documented all 14 calls; canonical config cases already live under tools/settings_cases rather than tests/data. Building C library and Rust oracle for focused replay.
Replay reached numeric case 42 and exposed NUMVAL-F rounding; switched to existing sscanf parsing convention. Focused replay and Rust integration checks now running.
All 54 shared config cases pass against Rust fingerprints and error positions. Added small-buffer and invalid-key output-preservation checks. Full COBOL folder replay and focused Rust tests are running; whole gate remains reserved for factory.
