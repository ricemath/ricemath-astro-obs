Start: read AGENTS.md, cobol/README.md, gen_cobol.py; add 16 dust/spectrum fns to COBOL generator (double-only, COMP-5 int input).
Plan: gen_cobol.py: drop NOT_OFFERED, add DOUBLE_ONLY set; selector arg -> BINARY-LONG BY VALUE; copybook consts RM-CURVE-*/RM-AIR-*/RM-VEL-*; new test cobol/tests/dust_spectrum.cob replays tests/data/spectrum.tsv + dust properties; wire run_tests.sh; README+CHANGELOG.
Wrote gen_cobol.py selector form, cobol/tests/dust_spectrum.cob, run_tests.sh step. Next: build capi, run test, then README/CHANGELOG.
dust_spectrum.cob passes (128 rows + dust + invalid). Next: README sections, docs/cobol.md, CHANGELOG, bibliography/coverage checks.
run_tests green; fixing check_pages plain-words faults
pages ok; running cargo tests cobol_uncertain_coverage readme_for_users fn_docs
done; final
