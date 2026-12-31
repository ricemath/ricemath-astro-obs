I will inspect the XLL API, its replay tests, and the language coverage rules.
I will cover the 36 requested names with wrappers or existing documented technical limits.
I will regenerate the language gap list and run focused checks; the factory owns the full gate.
Inspection: the XLL accepts worksheet values and ranges, not opaque settings blocks. I will document pointer-based settings exclusions and expose scalar metadata.
Added metadata tests first. Building the Windows C library to verify that the existing XLL fails for absent metadata exports before adding wrappers.
The Windows archive built. Initial manual link omitted synchronization libraries; corrected the focused build to use Rust’s printed native link libraries. Metadata tests compare C outputs directly because these exports have no numerical fixture rows.
Red test confirmed: the existing XLL had exactly three missing metadata-symbol failures and no numerical replay differences. Added four stateless metadata wrappers, including a ten-cell schema-information row.
Implemented four metadata exports and documented 32 opaque-settings exclusions. Regenerated gaps successfully; running the full XLL harness and both C lint tools now.
The first rebuild exposed a MinGW printf format limitation in the updated harness summary. Replaced the size_t format with a bounded unsigned registration count and rebuilt before rerunning.
Focused harness passed: 144 registrations, 2381 numerical f64 replay rows and 128 spectrum rows, no differences or failures. Both C lint tools passed. Folded metadata into the existing source file to avoid adding a new arithmetic source scope entry.
Verified the gap diff against the assigned base: exactly the 36 requested names removed, no additions, and all other language lists untouched. Language coverage, lint-standard and exact-number checks pass. Removed the temporary focused-build helper; factory gate commands remain unchanged.
Final verification: Wine XLL harness, language coverage, C lint checks, lint-standard check, exact-number check and diff whitespace check pass. All requested code and documentation are complete; the full gate is reserved for the factory as instructed.
