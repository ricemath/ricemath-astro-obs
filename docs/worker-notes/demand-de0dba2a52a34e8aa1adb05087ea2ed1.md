Implement the C fixture replay tests for the 39 named functions in both float types.
Read the plan and C API first; derive expected codes independently and compare output bits and error details.
Exercise NaN positions and four concurrent callers, then verify both requested mutations are detected.
Run focused tests and the declared gate; record counts, timing, and any limitations here for the launcher commit.
Added the table-generated f64/f32 replay, independent position-code calculation, poisoned detail checks, null-detail retries, NaN coverage, and scoped thread comparison; focused compilation is running.
