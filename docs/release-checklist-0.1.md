# Release 0.1.0: owner checklist

Release preparation keeps `publish = false`. Nothing has been published or tagged by this row.
The owner performs the first publish. Run these steps from the repository root:

1. Remove `publish = false` from `Cargo.toml`.
2. Run `nice -n 10 tools/gate.sh`; require exit status 0 and final line `GATE GREEN`.
3. Run `cargo package --offline --locked --list` and review the package contents.
4. Run `cargo publish --dry-run` and review the result.
5. Run `cargo publish`.
6. Tag the published release `v0.1.0`.

## Package contents checked before publication

The list below is the output of `cargo package --offline --locked --list --allow-dirty`
with publication still disabled. `--allow-dirty` permits inspection of these release edits.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-9394c7fd55b4432abd4a287ba1628d82.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/airmass.yaml`
- `spec/chapman.yaml`
- `spec/extinction.yaml`
- `spec/fluxdensity.yaml`
- `spec/horizon.yaml`
- `spec/magnitude.yaml`
- `spec/platescale.yaml`
- `spec/refraction.yaml`
- `spec/snr.yaml`
- `src/airmass.rs`
- `src/chapman.rs`
- `src/error.rs`
- `src/extinction.rs`
- `src/float.rs`
- `src/fluxdensity.rs`
- `src/horizon.rs`
- `src/lib.rs`
- `src/magnitude.rs`
- `src/platescale.rs`
- `src/refraction.rs`
- `src/snr.rs`
- `src/types.rs`
- `tests/airmass.rs`
- `tests/chapman.rs`
- `tests/common/mod.rs`
- `tests/extinction.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/fluxdensity.rs`
- `tests/horizon.rs`
- `tests/magnitude.rs`
- `tests/platescale.rs`
- `tests/refraction.rs`
- `tests/replay_guard.rs`
- `tests/snr.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`

`tests/fixtures/` is included; `tools/` is included, as the list shows.
The task estimated fixtures at about 150 KB; this checkout contains 381,871 bytes
(about 382 KB) in `tests/fixtures/`. Use the measured size for the packaging decision.
The owner decides whether the published package should contain fixtures and tools.
The required session note is also included in this inspection; review it before publication.
Re-run the package-list step after any packaging decision.

## crates.io package

The `include` key of `Cargo.toml` selects the package files. The gate step
`crates.io package: file list and size` checks the list and the size. Its output line on
2026-12-07:

    crates.io package: 91 files, archive 231493 bytes

Extra paths (outside `src/`, `tests/`, `examples/` and the release files), each held in the
tuple `EXTRA` of the gate step, and the test that reads each one:

- `spec/**`: `tests/doc_examples.rs` (`include_str!` of each `spec/*.yaml`).
- `docs/guide/**`: `tests/doc_examples.rs` (reads each guide page and `docs/guide/index.md`).
- `docs/metadata.toml`: `tests/doc_examples.rs` (`include_str!`).
- `docs/sverif/report.md`: `tests/sverif.rs` (`include_str!`).
- `tools/gate.sh`: `tests/lint_gate.rs` (`include_str!`).
- `tools/lint/check_fn_docs.py`: `tests/fn_docs.rs` (runs it with `python3 -I`).
- `tools/lint/check_lints.py`: `tests/lint_gate.rs` (runs it with `python3 -I`).

Because `tools/gate.sh` is a package file, the gate-prerequisite test for a disallowed path
uses `tools/check_specs.py` instead.

Owner steps for trusted publishing, after the first publish by hand:

1. Remove `publish = false` from `Cargo.toml` (the release job `check` runs
   `cargo publish --dry-run --locked`, which fails while the guard is set).
2. crates.io: crate `ricemath-astro-obs`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-astro-obs-rust`, workflow `release.yml`, environment `crates-io`.
3. GitHub: Settings, Environments: create `crates-io` with required reviewers.
4. Push a tag `v<version>` equal to the version of `Cargo.toml`. The workflow publishes nothing
   for a version that is on crates.io.

Proof of the packed files (step 7 of the task): not run in the authoring session. The session
could not start `cargo` directly (only through `tools/gate.sh`). Owner: run
`cargo package --allow-dirty --offline`, copy `target/package/ricemath-astro-obs-0.1.0/` to a
new temporary folder outside the repository, run `cargo test --offline` there, and write the
last line of each command here:

- `cargo package --allow-dirty --offline`: not run yet.
- `cargo test --offline` in the copy: not run yet.

## Open points carried from PLAN.md

- No comparison with astropy, astroplan or published tables has been performed.
- MSRV 1.85 is declared and checked by clippy's `incompatible_msrv` lint, but no build with
  the 1.85 toolchain has been performed.
- No CI workflow file exists; adding one is an owner step.
- Speed has not been measured.

The seed's remaining point about Rust stubs is closed: all nine specs are implemented,
and the gate replays all 39 functions for both types, including Chapman quadrature.
The other deferred work in PLAN.md remains outside release 0.1.
