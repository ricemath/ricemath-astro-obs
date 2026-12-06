Inspect the Chapman integrand and its existing tests within the authorized file set.
Check the reported logical-operator mutation against observable behavior.
Add a regression test if distinguishable, or document the code fact proving equivalence.
Run focused tests, mutation validation when available, and the repository gate.
The reported guard mutation appears equivalent because later finite-result checks also return zero; added private overflow-tail checks for both precisions and started the full mutation run with two workers.
Documented the equivalent guard mutation with separate arguments for each nonfinite operand; focused tests and lint checks are running while cargo-mutants establishes its baseline.
