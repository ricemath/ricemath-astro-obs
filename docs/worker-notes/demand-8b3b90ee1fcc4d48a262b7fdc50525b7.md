Continue the existing SVERIF implementation and resolve the retained gate failure.
Read the repository plan and verification files before editing.
Keep protected implementation and oracle files unchanged; correct only authorized verification files.
Run focused SVERIF tests and the configured gate, recording evidence and any remaining limits.
Confirmed the retained generator has 12 Ruff errors and the report/test files are absent; corrected lint issues and started fresh oracle generation with installed packages.
Ruff and lint-standard checks now pass without baseline changes. The first gate reached lint successfully; default Python lacks mpmath, so checking the documented local oracle environment before generation.
Gate passed fixture/spec/doc checks and the previously failing lint stage, and is running tests. Searching only local package locations for mpmath because this session prohibits network.
Focused SVERIF test first failed because its generated TSV is absent, as expected. Found cached mpmath and created a target-local venv; scipy still needs a local cache entry. Added dispatch for all 53 functions and an adjacent-horizon/error-order test.
