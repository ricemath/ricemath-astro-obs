# Worker notes demand-d7615cd2f02f40cfb88b12b3ca2ce9f8
- Plan: check NOTICE check step, python/licenses copies, wheel license-files, sdist name clash on LICENSE-MIT.
- Run only focused checks: tools/third_party_notices.py --check, python licence copy compare, go NOTICE test.
- Do not run full gate (40 min limit).
- sdist builds with python/licenses copies (clash fixed). NOTICE check rc=0. go/NOTICE == NOTICE. Adding static C-archive/npm NOTICE check to gate; then wheel build check.
- go licence test ok; gate static C/npm copy check added (bash -n ok). Waiting on wheel build; then commit.
- Wheel built; licence files in wheel equal root files. Final: work committed; full gate not run (time limit).
