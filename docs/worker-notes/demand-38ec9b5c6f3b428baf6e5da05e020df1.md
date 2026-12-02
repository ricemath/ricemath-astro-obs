This task adds the CCD sky-estimate and digitization terms through the existing SNR methods.
I will first add failing Rust replay and property tests, then implement the three wrappers.
A new independent oracle generator will produce both data files and the implemented spec.
Validation will use the focused CCD tests and the declared project gate; only authorized files and this required record will change.

Progress: rules and existing SNR methods reviewed; empty CodeGraph index requires direct reads. Tests will cover both precisions, validation order, inverses, and limits.

Failing CCD test confirmed missing functions and data. Added wrappers with argument-order validation and explicit nonfinite effective-noise handling; next generate independent references.

Generator written with 60-digit quadratic roots, independent bisection, numpy X route, and condition-scaled bounds. Clippy library check passes without lint exceptions.

Both fixture replays and both property suites pass. Spec checker reports 42 implemented functions. First gate found only new-test macro/style issues and generator formatting; correcting those now.

Clippy and spec checks now pass. Correcting one generator line-length lint and keeping the implementation plus generator/spec within the 400-line limit before rerunning the complete gate.

Complete: all four CCD tests pass; full tools/gate.sh ends GATE GREEN, including workspace/no_std tests, documentation and microcontroller build. Scope diff contains only the six requested task files and this required worker record; 388 added lines outside tests before this final note.
