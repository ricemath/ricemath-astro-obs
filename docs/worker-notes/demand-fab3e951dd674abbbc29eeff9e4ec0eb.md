Implement the assigned homogeneous spherical shell refraction functions and inverse.
Read the repository plan and source rules, then write a failing Rust test first.
Generate independent high-precision and vector reference data in the authorized new files.
Validate focused tests and the declared gate; preserve the assigned file scope.
Test-first run failed on missing shell imports; added stable forward formula and bounded inverse bisection. Next: independent oracle and typed conditioning bounds.
Added independent mpmath angle oracle, vector Snell trace, monotonicity grid and typed mirror. Corrected property inputs to keep true zenith within the documented domain; generating both precisions now.
Typed mirror exposed forward-evaluation amplification at the inverse horizon. Return true minus solved apparent zenith instead; this respects the independent condition bound without changing k=32.
First fixture replay passed f64 but found f32 grid crossed the no-ray edge when index rounded. Build the grid from typed indices with a 1e-6 outgoing-sine margin; regenerate rather than edit data.
Both reference files now replay successfully and property tests pass. Added finite-extreme coverage for index/radius multiplication order; next run the complete gate on the final files.
All six shell tests pass in under a second, including both reference precisions and finite extremes. Scope review shows only the six assigned implementation/data files plus this required run note; gate is running.
