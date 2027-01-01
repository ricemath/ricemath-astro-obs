Plan: fix overflow-to-NaN in variance sum in src/uncertain.rs (scaled fallback with m = max |slope*dev|), add Rust tests under tests/, check go/ada copies via git grep.
- edited src/uncertain.rs: combined_sd fix + overflow_tests module; next: run cargo test
- focused tests run; ordinary expectation fixed to 1.25
- committed fix; RESULT next
