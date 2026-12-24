Start: reading cobol/ layout and the Fortran -U pilot (ASTROOBS-UNCERTAIN-06-...-2) to mirror for COBOL.
Plan: extend cobol/tools/gen_cobol.py to emit RMUNC.cob (a -U dispatcher by name: value[], std_dev[], optional corr, out value/std/note/grad), a conformance COBOL test reading uncertain_reference.tsv-like data, a note-handling example, Rust test tests/cobol_uncertain.rs, docs pages. Mirror fortran/test/uncertain_conformance.f90.
Reading done; writing generator additions (RMUNC64 dispatcher + RMASTROU.cpy) now.
Committed edc7e58f. Gate running in background (target/gate.out). Other-language pages not re-audited.
- 2026-12-24T09:00:30Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: CHANGELOG.md, cobol/README.md, cobol/copy/RMASTROU.cpy, cobol/src/RMUNC64.cob, cobol/tests/note_example.cob, cobol/tests/uncertain_conformance.cob, cobol/tools/gen_cobol.py, docs/worker-notes/demand-ce8b0e7f522c46ceb47ef6166cd95f4a.md, tests/cobol_uncertain.rs.
