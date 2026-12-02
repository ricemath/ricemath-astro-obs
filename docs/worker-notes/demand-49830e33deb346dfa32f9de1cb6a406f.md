Implement the assigned C99 smoke test for the existing 39-function C API in both precisions.
Read the repository plan, provenance rules, header, Rust boundary, and gate before writing checks.
Add the smoke gate step, verify strict C lint and sanitizers, and try an altered header outside the checkout.
Record the check count and validation evidence here because the launcher manages commits.
Added the smoke checks and the dedicated C99 gate step; existing C lint remains unchanged. Next: compile and run focused checks.
Focused C99 smoke passed: 271 checks. Altered-header trial: changing f64 intercept to float compiled successfully, then failed the f64 intercept result check (exit 1). No Rust/header discrepancy found; no named function changed or removed.
First gate reached C lint: gcc, analyzer, headers, and sanitizers passed; clang-tidy rejected macro wrapper cognitive complexity. Replaced artificial do/while loops with compound blocks before rerunning lint.
Focused clang-tidy now exits 0 with no project diagnostics. The no-cc gate branch was exercised with command discovery unavailable and printed the exact required skip message. Full gate is running again.
C lint v1 passed including strict gcc -fanalyzer, C11/C++11 headers, ASan/UBSan, clang-tidy, and cppcheck. Object-symbol check confirms 81 assigned exports; focused execution finishes well under one second. Gate continues through Rust tests.
Workspace tests and validation-report checks passed. The full gate is compiling no_std tests; no code changes remain, and the final C99 gate step will confirm the final smoke source.
Complete: tools/gate.sh exited 0 with last line GATE GREEN; its C99 smoke step printed 271 checks. Strict C lint, sanitizers, both Rust modes, documentation, header/symbol checks, and microcontroller builds passed. The altered-header trial compiled then exited 1; evidence and check count are recorded for the launcher-managed commit.
