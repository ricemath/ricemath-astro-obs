Plan: add tests/tool_present/mod.rs helper, guard tests that start external programs, keep gate env.
- helper + capi tests done; doing java/perl, then python3/cobol/fortran/ada/lint/fn_docs/bash tests
- java/perl done; now python3/bash users
- 2026-12-25T19:09:44Z launcher: no commit for 60 s; 153 s elapsed. Files changed so far: capi/tests/page_examples.rs, capi/tests/tool_present/mod.rs, capi/tests/uncertain_c99.rs, docs/worker-notes/demand-5daa39705b1f438faaee184dcea37125.md, tests/ada_epsilon_gate.rs, tests/cobol_uncertain.rs, tests/cobol_uncertain_coverage.rs, tests/fn_docs.rs, tests/fortran_uncertain.rs, tests/java_measured.rs, tests/java_plain_compat.rs, tests/lint_gate.rs.
- proof run found grep/sort/cc needs in ada_epsilon, lint_gate, mutants_15, uncertain_abi; guarded; rerunning proof
- 2026-12-25T19:11:45Z launcher: no commit for 60 s; 274 s elapsed. Files changed so far: capi/tests/mutants_15_mutants_2.rs, capi/tests/page_examples.rs, capi/tests/tool_present/mod.rs, capi/tests/uncertain_abi.rs, capi/tests/uncertain_c99.rs, docs/worker-notes/demand-5daa39705b1f438faaee184dcea37125.md, tests/ada_epsilon_gate.rs, tests/cobol_uncertain.rs, tests/cobol_uncertain_coverage.rs, tests/fn_docs.rs, tests/fortran_uncertain.rs, tests/java_measured.rs.
- proof: exit 0, 752 passed, 33 SKIP: lines. done.
