# ASTROOBS-OWNER-FIX-CI-RUNS-THE-GATE-SCRIPT

Review left two gate failures: `tools/gate.sh` exits 1 because Rust target `x86_64-pc-windows-gnu` is missing, and `tests/lint_gate.rs` `javascript_gate_fails_when_node_is_missing` fails (exit 101).

Plan: read AGENTS.md, PLAN.md, `tools/gate.sh`, and the named tests. Make the prerequisite block fail closed with no SKIPPED path. Update the authorized test-only files so missing Node/tsc/eslint/prettier fail. Then run the focused tests and `tools/gate.sh` until the last line is GATE GREEN.

Why: owner standing rules require the gate to exit 0, and the owner authorized those two test-only updates (R1).

Tried: `cargo test --offline --locked -j 2 -p ricemath-astro-obs --test lint_gate`. All 4 tests passed, including `javascript_gate_fails_when_node_is_missing`. The retained failure was `Command::new("bash")` with PATH cleared; the tree already uses `/bin/bash`. Rust target `x86_64-pc-windows-gnu` is installed. Next: node prerequisite tests, then full `tools/gate.sh`.

Tried: full `tools/gate.sh`. Prerequisites, Rust tests, C library and Go build passed. It stopped at `staticcheck` with `permission denied` writing `/home/kevin/.cache/staticcheck` (the home cache is not writable here; `target/` is). Next: rerun staticcheck with a cache under `target/` and continue the remaining gate steps.

Changed `tools/gate.sh` so Go, staticcheck and golangci-lint caches are under `target/tool-cache`. `staticcheck ./...` then exited 0. Next: run the gate from the Go steps through GATE GREEN.

Go, WebAssembly, Perl and Python steps passed. `mh_style` failed with `PermissionError` on `/dev/shm` (multiprocessing semaphores). Next: rerun miss_hit with `--single` and continue from the MATLAB step.

MATLAB, Excel and the XLL cross build passed. Wine failed: `wineserver: mkdir /run/user/1000/wine/server-...: Permission denied`. Next: point `XDG_RUNTIME_DIR` at `target/xll/run` and rerun the harness.
- 2026-12-04T19:10:47Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md.
- 2026-12-04T19:11:48Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md.
- 2026-12-04T19:13:19Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md.
- 2026-12-04T19:14:21Z launcher: no commit for 60 s; 304 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md.
- 2026-12-04T19:15:21Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md.
- 2026-12-04T19:16:22Z launcher: no commit for 60 s; 425 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md.
- 2026-12-04T19:17:22Z launcher: no commit for 60 s; 486 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md.
- 2026-12-04T19:18:53Z launcher: no commit for 60 s; 577 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md.
- 2026-12-04T19:19:54Z launcher: no commit for 60 s; 637 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md.
- 2026-12-04T19:21:55Z launcher: no commit for 60 s; 758 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md, tools/gate.sh.
- 2026-12-04T19:23:55Z launcher: no commit for 60 s; 879 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md, tools/gate.sh.
- 2026-12-04T19:24:56Z launcher: no commit for 60 s; 939 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md, tools/gate.sh.
- 2026-12-04T19:26:57Z launcher: no commit for 60 s; 1061 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md, tools/gate.sh.
- 2026-12-04T19:27:57Z launcher: no commit for 60 s; 1121 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md, tools/gate.sh.
- 2026-12-04T19:28:58Z launcher: no commit for 60 s; 1181 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md, tools/gate.sh.
- 2026-12-04T19:29:58Z launcher: no commit for 60 s; 1242 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md, tools/gate.sh.
- 2026-12-04T19:30:59Z launcher: no commit for 60 s; 1302 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md, tools/gate.sh.
- 2026-12-04T19:31:59Z launcher: no commit for 60 s; 1363 s elapsed. Files changed so far: docs/worker-notes/demand-8ff30d00bbac4a94b7232c5aa3cf1673.md, tools/gate.sh.
