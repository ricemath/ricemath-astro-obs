Implement MATLAB two-output errors and complete fixture replay within the three named MATLAB files.
Read the existing call, generated wrappers, reference result format, and repository rules before editing.
Write error tests first, then implement error formatting and replay coverage.
Run focused Octave tests and the declared gate; record replay counts, timing, and any blockers here.
The first error test fails before reaching the helper: the generated public wrapper rejects two outputs. The protected MEX gateway also rejects more than one output and raises C errors without exporting their numeric status or detail struct. Request owner scope approval for generator/generated wrappers and mex_core.c before implementation; a helper-only change cannot meet the public API requirement.
Stopped at the protected-path boundary after confirming the public two-output test fails with “function called with too many outputs”; full gate and fixture replay were not run. No production files changed. NEEDS_OWNER.json records the required scope decision.
