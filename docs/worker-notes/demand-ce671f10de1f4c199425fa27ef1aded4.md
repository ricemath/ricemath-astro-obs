I will compare the existing lint standard with the requested v1 rules and preserve the current API and numerical behavior.
I will fix only verified gaps, keep the exception baseline accurate, and leave fixtures and Cargo.lock unchanged.
I will run focused checker tests and the declared tools/gate.sh gate, recording results here.
The requested standard is already present; the checker and its mutation self-test pass with three Python baseline pairs and zero source suppression markers. The full gate is running to verify all acceptance criteria before deciding whether any fix is needed.
Found one acceptance gap: JavaScript lint silently skipped an empty source set. Added Rust regression tests; the empty-source test failed before the fix. The gate now prints the skip reason and checks Node availability once.
All three focused Rust tests now pass (0.21 s total), and the checker still reports three exceptions. The initial gate had already read tools/gate.sh when it was edited and stopped on a shifted shell offset; restarting the gate with the final script.
The restarted gate passes clippy, the standard checker/self-test, C/Python/shell lint, fixture replay tests and the byte-for-byte validation report comparison; JavaScript now prints its empty-source skip reason. No changes to Cargo.lock, fixtures or the committed report.
The Go staticcheck step could not write its cache under the sandbox's read-only home directory. Re-running the unchanged gate with XDG_CACHE_HOME pointing into target/lint-cache; this changes only the command environment, not project configuration.
- 2026-12-03T05:54:58Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-ce671f10de1f4c199425fa27ef1aded4.md, tests/lint_gate.rs, tools/gate.sh.
