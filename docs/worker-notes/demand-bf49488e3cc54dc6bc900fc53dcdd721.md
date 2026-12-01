Document the 18 public functions in the five assigned modules using repository specifications and implementation checks.
Preserve summary lines, signatures, behavior, tests, and fixtures; add concise Usage, Errors, Examples, and See also sections.
Validate examples with Rust doctests, resolve intra-doc links with cargo doc, and finish with the declared project gate.
Checked specifications and implementation domains; CodeGraph returned no source from its empty checkout index. Existing examples will use root imports; documentation is the only library change.
Added the four required sections to all 18 functions, preserving existing summaries. Refined invalid-input descriptions and realistic flux examples; next run doctests and documentation link checks.
All 41 doctests passed. Section checks cover all 18 functions; executable source and original summary paragraphs match the base. Full gate has passed fixtures, lint, standard tests, and report comparison; no_std and rustdoc checks continue.
The gate passed standard and no_std tests, then rustdoc rejected two redundant local link targets. Removed those targets without changing destinations; rerunning rustdoc before the complete gate.
Finished: all 18 functions have ordered Usage, Errors, Examples, and See also sections. Full tools/gate.sh ended GATE GREEN, including 41 doctests in each feature mode, warning-free rustdoc, unchanged fixtures/report, and the microcontroller no_std build. No implementation, signatures, integration tests, or fixtures changed.
