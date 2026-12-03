Plan: add 5 missing C exports (3 extinction, 2 horizon rate) via capi/src/lib.rs + gen_capi header + docs + smoke.c, then python package (ctypes), tests, gate steps.
Why: owner rule 1 for this row allows C exports for functions with none yet.
- 2026-12-03T10:40:09Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/include/ricemath_astroobs.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-0bdd2e51008f4b908910fbddae686ca6.md.
