I will resolve the retained merge conflicts while preserving the base language coverage changes and the batch exclusions.
I will check the existing Rust, C and Python batch implementation against the three acceptance criteria.
I will fix missing registrations, documentation or generated lists, then run focused tests and affected gate checks.
The full gate is reserved for the factory by the session instructions.
Resolved language-list conflicts using the base number-form lists plus the three batch exclusions; rebuilt wasm gaps from the current header. Found the C symbol gate omitted the separate batch header and added it to the comparison.
Bibliography and user-page checks pass. Updated the Kotlin, PHP and Swift generators to retain batch exclusions when regenerating their lists; the language parity checker now passes.
The first mw-test invocation selected unrelated Python paths and failed before collecting Rust tests. Retried with MW_TEST_SELECT=0 to run only the four named Rust test files. Generator checks and language coverage pass.
Ran header, number-form and language-wrapper generation checks together to find all stale outputs. Focused Rust compilation is still running; next I will add a benchmark-page acceptance test and check native batch boundaries.
All 17 focused Rust tests passed, including the prior rustdoc, page and validation-report failures. Found two further integration gaps: the number-form index treated batch calls as new scalar functions, and the wheel export keeper did not scan the batch module. Fixed both generators.
Added a runtime benchmark-page test with a package-safe skip and a batch spec checked alongside the other public modules. Valid-length tests now exercise entirely valid tables, while separate tests retain isolated invalid-element coverage.
Added a small-helper C ABI test for all three calls at every requested length, with NaN/infinity/domain errors and null pointers. Added its own gate part so the factory runs this evidence on every head.
