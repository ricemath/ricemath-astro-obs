Plan: build PHP FFI package, generator tools/gen_php.py, gate, page. Start by reading AGENTS.md, headers, java tests.
t1: read headers, check_pages, java page; next: write tools/gen_php.py
- 2026-12-27T23:28:01Z launcher: no commit for 60 s; 98 s elapsed. Files changed so far: docs/worker-notes/demand-142d956178104e1dbcebfa2fa2ee391f.md.
t2: design done (generic Native::call over C param string); writing tools/gen_php.py
t3: gen_php.py + small php classes written; next Native.php, page, tests, gate.sh
t4: Native.php, page, generated files written; next: run example, tests, gate.sh, ruff
t5: replay.php written; running
t6: tests coverage/errors/loader/page written; next gate.sh, ruff, check_pages
t7: gate.sh, ruff clean, check_pages ok; committing, final checks
t8: all focused checks green; final commit
