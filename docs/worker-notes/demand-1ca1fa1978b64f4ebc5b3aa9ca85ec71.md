I will inspect the existing number-form implementation and the retained bibliography review failure.
I will update only readers that incorrectly treat generated forms as independently documented functions.
I will run focused checks and tests through mw-test, preserving plain functions and fixtures.
The full gate is reserved for merge tests by the current run instructions.
Reproduced missing-entry failures in the bibliography reader; added a focused regression covering generated wrappers and handwritten suffixes. Next I will exclude only src/generated and verify the regression.
