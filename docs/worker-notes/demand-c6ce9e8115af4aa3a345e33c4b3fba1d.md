Continue the retained C number-form implementation and resolve review failures.
Read repository scope and inspect the existing tests before editing.
Verify generator freshness and cross-language exclusions with focused checks.
Do not run the full gate here; the factory will run it after this session.
Existing C and COBOL generation checks and shared coverage pass; focused C examples, fixtures, API-name and COBOL tests started. Inspecting whether coverage independently checks the assembled C header.
Added independent index-to-main-header coverage and negative cases for missing declarations, rows and omission reasons; this gives criterion 1 a direct regression test beyond generator freshness.
The initial mw-test invocation collected zero tests because automatic selection replaced Rust paths; reran with explicit selection disabled and package names. C tests and workspace clippy are running; header-reader generator checks started.
