I will inspect the existing number-form implementation and the retained bibliography review failure.
I will update only readers that incorrectly treat generated forms as independently documented functions.
I will run focused checks and tests through mw-test, preserving plain functions and fixtures.
The full gate is reserved for merge tests by the current run instructions.
Reproduced missing-entry failures in the bibliography reader; added a focused regression covering generated wrappers and handwritten suffixes. Next I will exclude only src/generated and verify the regression.
The regression failed as expected before the fix. The reader now excludes only src/generated, including nested files; handwritten suffix checks remain intact. Running bibliography, API-bit pins, documentation and name coverage next.
Bibliography check, source-check regressions, documentation/name coverage, and f32/f64 API bit pins pass. Fixture manifest and lint-standard checks pass. Rustfmt requested one layout adjustment in the new test; applied it. Generated-form tests and workspace clippy are running.
