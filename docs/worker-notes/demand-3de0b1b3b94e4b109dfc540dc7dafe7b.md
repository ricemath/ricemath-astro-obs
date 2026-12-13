Plan: the one missed mutant (src/chapman.rs integrand `&&` to `||`) is judged equivalent; document it in docs/mutants/9-chapman.md.
Reason: sinh finite with cosh infinite gives s infinite, so the result is zero either way; sinh infinite implies cosh infinite.
Next: run gate.
