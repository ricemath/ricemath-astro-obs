Inspect COBOL copybooks, replay tests, and language coverage for the 14 requested names.
Add only missing CALL documentation or declarations, reusing existing replay coverage.
Regenerate COBOL gaps and run focused language and repository checks.
Do not run the whole gate; factory validation owns that run.
Confirmed all 14 names lack COBOL CALL forms; settings can use caller-owned C memory and native ABI fields. Existing COBOL runner is the focused gate entry.
