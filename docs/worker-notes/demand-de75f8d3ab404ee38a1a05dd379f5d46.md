# Worker notes: ASTROOBS-X15-SEEING-DAWES-LIMIT-C (demand-de75f8d3)

- Plan: the doc lists dawes_limit, seeing_fwhm_fried, seeing_fwhm_power as built in Rust (and Go).
- Add the C ABI (capi/) and the WASM/JS exports for these three, matching the Rust results.
- Check the gate prerequisites and the failing review findings (check_pages, perl 10-replay.t).
- Run the focused tests, then tools/gate.sh; the last line must be GATE GREEN.
