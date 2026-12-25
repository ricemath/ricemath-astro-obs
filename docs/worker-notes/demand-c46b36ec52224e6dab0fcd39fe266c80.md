Start: read AGENTS.md + expansion notes, then port dust/spectra fns to go, ada, wasm, excel.
Plan: Go port first (go/dust.go, go/spectrum.go + tests vs tests/data/spectrum.tsv), commit, then ada/wasm/excel as time allows.
Go port done+tests pass (go/dust.go, go/spectrum.go, go/dust_spectrum_test.go). Next: commit, Go docs, then Ada.
wasm/src/lib.rs fns 61-76 compile (selector numbers). Next: JS TABLE, d.ts, README, tests.
wasm done: JS table, d.ts, README, tests/spectrum.mjs, gate line. Next: excel, then ada, docs pages, changelog.
excel src/register/json done; next excel tests+docs, then pages, changelog, ada if time.
excel done+tests pass. Next: docs (functions.md, go.md, wasm.md), changelog, expansion notes, then ada.
docs+changelog+notes done; running rust doc tests, then ada.
Ada not done (time/turns). Final: all other langs pass; ada remains.
