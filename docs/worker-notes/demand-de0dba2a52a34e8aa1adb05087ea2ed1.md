Implement the C fixture replay tests for the 39 named functions in both float types.
Read the plan and C API first; derive expected codes independently and compare output bits and error details.
Exercise NaN positions and four concurrent callers, then verify both requested mutations are detected.
Run focused tests and the declared gate; record counts, timing, and any limitations here for the launcher commit.
Added the table-generated f64/f32 replay, independent position-code calculation, poisoned detail checks, null-detail retries, NaN coverage, and scoped thread comparison; focused compilation is running.
Focused tests pass: f64 1821 rows/442 errors, f32 1812 rows/462 errors, 83 NaN inputs per type; all four tests including thread checks finished in 0.29 s. Fixed an initial macro delimiter ambiguity before the passing run.
First mutation detected: apparent refraction routed to true refraction made both replay and NaN tests fail and named refraction_from_apparent; source restored. The second mutation script assumed the wrong input order, so it made no change; checking the actual order before retrying.
Second mutation detected: swapping source_rate and sky_rate in the signal_to_noise export made all four tests fail, including NaN position source_rate; source restored. No C/core discrepancy or named-function removal was found. Both mutations exited 101; full gate now running, with no lint exceptions added.
Gate has passed fixture integrity, specs, rustdoc checks, formatting, clippy, lint checks and release C checks; workspace tests are running. Explicitly verified both mutation targets are restored on disk.
Workspace tests and committed validation-report comparison passed; the gate is compiling host no_std tests before documentation and final C-library checks. Replay source is 269 lines, within the 400-line limit.
