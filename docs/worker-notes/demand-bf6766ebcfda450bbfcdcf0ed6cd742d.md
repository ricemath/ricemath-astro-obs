# worker notes demand-bf6766ebcfda450bbfcdcf0ed6cd742d
- Plan: add 6 air mass fns to src/airmass.rs, re-export in src/lib.rs, tests under tests/, docs in README/functions.md, Not-in-language lines, pendingGoText in go/snr_test.go, expansion doc, PLAN/CHANGELOG.
- Run gate tools/gate.sh last.
- fixed tests/fixtures.rs PLAN array 39->45; running gate
- 2026-12-25T02:01:21Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-bf6766ebcfda450bbfcdcf0ed6cd742d.md, tests/fixtures.rs.
- 2026-12-25T02:02:53Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/uncertainty-scope.md, docs/worker-notes/demand-bf6766ebcfda450bbfcdcf0ed6cd742d.md, tests/fixtures.rs.
- removed six airmass rows from gen_fixtures (no C-ABI names); PLAN back to 39; regen fixtures
- gate red: check_specs needs fixture rows for six fns; capi/wasm forbidden. wrote NEEDS_OWNER.json; stopping
