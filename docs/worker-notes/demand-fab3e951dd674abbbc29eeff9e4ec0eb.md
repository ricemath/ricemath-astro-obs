I will inspect the shell refraction changes and the reported line budget.
I will reduce implementation and generator duplication while keeping the specified behavior.
I will run the shell refraction tests and the declared project gate.
The six focused tests pass; the reported count appears to include Rust tests, so I will keep the combined non-data addition below 400 lines.
Reduced duplicated Rust test setup and retained row/error/route coverage; fixing formatting and regenerating references after generator reuse.
The generator now also reuses the existing oracle bisection solver; regenerated data and focused tests will verify that the reuse preserves numerical bounds.
Regenerated both data files successfully and focused tests passed; the full gate is running, with spec and fixture integrity checks already green.
The first full gate reached all standard and no_std tests successfully; final reductions reuse the root solver in the typed mirror and retain per-row assertions.
Final result: regenerated shell data, focused tests pass, full gate ends GATE GREEN; total non-data additions remain below 400 lines, including this record.
