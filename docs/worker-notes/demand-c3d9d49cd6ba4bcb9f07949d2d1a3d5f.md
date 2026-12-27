Review gate failure: inspect Python source packaging and notice-copy logic. Fix scoped manifest issue, then run focused packaging checks.
Focused NOTICE checker, Ruff, shell syntax, and diff whitespace checks pass. maturin is absent, so sdist reproduction cannot run here. Next inspect configuration and finish with focused evidence.
Review: workflow licence copies were staged from wrong cwd, creating python/python paths. Corrected all four copy sites to use root paths before cd. Fixed sdist manifest path in gate, added focused validation next.
Corrected wheel workflow copy paths to run at repository root, and set pyo3 manifest for release, sdist, and free-threaded maturin commands. Check whether all sdist content assertions include new license.
Sdist gate now requires NOTICE. Wheel verification checks every matching archive member, not only the first. Final focused checks next; full gate is explicitly over budget.
Final checks pass: NOTICE generator check, Ruff, bash syntax, and diff whitespace. maturin absent prevents sdist validation; source manifest fix follows package configuration.
