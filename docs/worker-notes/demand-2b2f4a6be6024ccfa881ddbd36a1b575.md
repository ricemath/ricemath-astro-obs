Plan: write wasm/js/astro-obs.js, .d.ts, package.json and a docs/wasm.md section.
Built the module once (cargo, offline). Node runs are refused by the permission layer, so the
wrapper was not run; a leftover wasm/js/check.tmp.mjs can be deleted by the owner.
Next: run tools/gate.sh and commit.
