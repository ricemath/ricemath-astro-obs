Mutants not caught before this row: 12; killed by this row: 12; listed as equivalent: 0.

`cargo mutants` was not run in the session; mutants were checked by hand where noted in the tests (is_zero to `false` and `<` to `<=` at index 2 were applied and the new tests failed). The others follow from the boundary values in `tests/mutants_1_refraction_horizon.rs`.

| Location | Mutation | Reason it is equal |
|---|---|---|
| none | none | No equivalent mutant was found: each of the 12 has a test with a value at the limit, a signed zero or an index of 2 or more. |
