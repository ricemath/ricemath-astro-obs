# Worker notes: ASTROOBS-CAPI-MUTANTS-13-MUTANTS-2-RUN
- The 3 mutants are in private test helpers of capi/tests/mutants_2_run.rs (an existing file this row may not edit).
- No other test can call those private helpers, so they stay equivalent, as in rows capi-11 and capi-12.
- Plan: write docs/mutants/capi-13-mutants-2.md with the table, add capi/tests/mutants_13_mutants_2.rs with
  caller-visible checks that support the reasons (another export than rows 11/12), run cargo mutants and the gate.
- First mutants run failed (no target/ for the log); rerun in background. Wrote capi/tests/mutants_13_mutants_2.rs (transmission export); next: run it.
- Tests pass (3), clippy clean, mutants run: 3 MISSED 1 unviable; doc written; running gate next.
- 2026-12-08T00:49:59Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: capi/tests/mutants_13_mutants_2.rs, docs/mutants/capi-13-mutants-2.md, docs/worker-notes/demand-9e5d3e142cad47d5bbb96f4972fcbae4.md.
- 2026-12-08T00:51:00Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: capi/tests/mutants_13_mutants_2.rs, docs/mutants/capi-13-mutants-2.md, docs/worker-notes/demand-9e5d3e142cad47d5bbb96f4972fcbae4.md.
- 2026-12-08T00:52:01Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: capi/tests/mutants_13_mutants_2.rs, docs/mutants/capi-13-mutants-2.md, docs/worker-notes/demand-9e5d3e142cad47d5bbb96f4972fcbae4.md.
- 2026-12-08T00:53:02Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: capi/tests/mutants_13_mutants_2.rs, docs/mutants/capi-13-mutants-2.md, docs/worker-notes/demand-9e5d3e142cad47d5bbb96f4972fcbae4.md.
- 2026-12-08T00:54:04Z launcher: no commit for 60 s; 395 s elapsed. Files changed so far: capi/tests/mutants_13_mutants_2.rs, docs/mutants/capi-13-mutants-2.md, docs/worker-notes/demand-9e5d3e142cad47d5bbb96f4972fcbae4.md.
- 2026-12-08T00:55:05Z launcher: no commit for 60 s; 456 s elapsed. Files changed so far: capi/tests/mutants_13_mutants_2.rs, docs/mutants/capi-13-mutants-2.md, docs/worker-notes/demand-9e5d3e142cad47d5bbb96f4972fcbae4.md.
- 2026-12-08T00:56:07Z launcher: no commit for 60 s; 518 s elapsed. Files changed so far: capi/tests/mutants_13_mutants_2.rs, docs/mutants/capi-13-mutants-2.md, docs/worker-notes/demand-9e5d3e142cad47d5bbb96f4972fcbae4.md.
- 2026-12-08T00:57:08Z launcher: no commit for 61 s; 580 s elapsed. Files changed so far: capi/tests/mutants_13_mutants_2.rs, docs/mutants/capi-13-mutants-2.md, docs/worker-notes/demand-9e5d3e142cad47d5bbb96f4972fcbae4.md.
- 2026-12-08T00:58:09Z launcher: no commit for 60 s; 641 s elapsed. Files changed so far: capi/tests/mutants_13_mutants_2.rs, docs/mutants/capi-13-mutants-2.md, docs/worker-notes/demand-9e5d3e142cad47d5bbb96f4972fcbae4.md.
- Gate green after rustfmt. Done: 0 killed, 3 equivalent (private helpers of an existing test file this row may not edit).
