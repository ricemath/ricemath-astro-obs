I will verify the exact AGENTS.md row-cap wording and any code checks of that cap.
I will change only the requested 400-to-800 limit and keep the new-file limit intact.
I will run the repository gate and record its result.
Changed only the AGENTS.md row cap from 400 to 800; no tools/tests literal checks target it.
Ran gate with Bash after sh startup failed; Rust, lint, C, and Go build checks passed.
Gate stopped at staticcheck because its cache path is read-only; next verify diff and record final state.
Final check: AGENTS.md contains 800-line cap and unchanged three-new-file cap; diff check is clean. Gate limitation: staticcheck cache is read-only.
