# ASTROOBS-OWNER-FIX-CI-RUNS-THE-GATE-SCRIPT

Review left two gate failures: `tools/gate.sh` exits 1 because Rust target `x86_64-pc-windows-gnu` is missing, and `tests/lint_gate.rs` `javascript_gate_fails_when_node_is_missing` fails (exit 101).

Plan: read AGENTS.md, PLAN.md, `tools/gate.sh`, and the named tests. Make the prerequisite block fail closed with no SKIPPED path. Update the authorized test-only files so missing Node/tsc/eslint/prettier fail. Then run the focused tests and `tools/gate.sh` until the last line is GATE GREEN.

Why: owner standing rules require the gate to exit 0, and the owner authorized those two test-only updates (R1).
