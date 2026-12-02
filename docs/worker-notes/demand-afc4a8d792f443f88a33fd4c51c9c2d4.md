Port Chapman and extinction functions to Go within the four assigned Go files.
Write replay and property tests first, preserving Rust validation and arithmetic order.
Run focused Go tests and the declared project gate; report any blocker.
Existing ports and property tests were already present; audited validation order and fixture coverage. Focused race tests are compiling.
Focused race tests passed: 259/258 main fixture rows and 74 wavelength rows per type. Reviewing the 400-line limit and exact replay counts next.
Tightened wavelength replay checks to exact per-function row, error-row and route-X counts. Full project gate is running.
