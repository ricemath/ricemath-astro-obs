Work already on branch (Go, Ada, wasm settings). Plan: run tools/gate.sh, fix failures, finish.
Fixed lint exceptions (go nolint, ruff docstrings); rerunning gate.
- 2026-12-25T11:20:59Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-b89292bbc37d48fa81b3c717b3dca0c1.md, go/config.go, go/settings.go, go/settings_test.go, tools/settings_cases/gen_ada_data.py.
- 2026-12-25T11:22:00Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-b89292bbc37d48fa81b3c717b3dca0c1.md, go/config.go, go/settings.go, go/settings_test.go, tools/settings_cases/gen_ada_data.py.
Refactored go config.go to clear gocyclo/gosec; rerun gate.
- 2026-12-25T11:24:32Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: docs/worker-notes/demand-b89292bbc37d48fa81b3c717b3dca0c1.md, go/config.go, go/settings.go, go/settings_test.go, tools/settings_cases/gen_ada_data.py.
- 2026-12-25T11:25:32Z launcher: no commit for 60 s; 425 s elapsed. Files changed so far: docs/worker-notes/demand-b89292bbc37d48fa81b3c717b3dca0c1.md, go/config.go, go/settings.go, go/settings_test.go, tools/settings_cases/gen_ada_data.py.
- 2026-12-25T11:27:34Z launcher: no commit for 60 s; 546 s elapsed. Files changed so far: docs/worker-notes/demand-b89292bbc37d48fa81b3c717b3dca0c1.md, go/config.go, go/settings.go, go/settings_test.go, tools/settings_cases/gen_ada_data.py.
gnatformat applied to Ada settings files; rerun gate.
- 2026-12-25T11:29:35Z launcher: no commit for 60 s; 667 s elapsed. Files changed so far: ada/src/ricemath_astro_obs-settings.adb, ada/src/ricemath_astro_obs-settings.ads, ada/src/ricemath_astro_obs-settings_data.ads, docs/worker-notes/demand-b89292bbc37d48fa81b3c717b3dca0c1.md, go/config.go, go/settings.go, go/settings_test.go, tools/settings_cases/gen_ada_data.py.
- 2026-12-25T11:30:36Z launcher: no commit for 60 s; 728 s elapsed. Files changed so far: ada/src/ricemath_astro_obs-settings.adb, ada/src/ricemath_astro_obs-settings.ads, ada/src/ricemath_astro_obs-settings_data.ads, docs/worker-notes/demand-b89292bbc37d48fa81b3c717b3dca0c1.md, go/config.go, go/settings.go, go/settings_test.go, tools/settings_cases/gen_ada_data.py.
d.ts: With functions in own interface so readme test passes; rerun gate.
