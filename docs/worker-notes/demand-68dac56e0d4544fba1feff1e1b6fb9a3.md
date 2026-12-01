Implement the plate-scale row in its assigned module, spec, and Rust integration tests.
Read the repository plan and module contract before writing tests.
Confirm the tests fail while functions are missing, then implement the documented mathematics.
Run focused tests in both feature modes and the declared gate; record results here.
Baseline test fails solely on six missing imports after correcting the generic replay bound; implementation and API examples are now written, with focused verification next.
All eight focused tests pass (0.09 s), including every f32/f64 fixture row and the requested route P properties; full gate is running and fixture/spec checks have passed.
Completed: six documented functions and spec status implemented; eight integration tests pass in std and no_std modes. The full gate exited 0 with GATE GREEN, including clippy, doctests, fixture integrity, and the thumbv7em-none-eabihf build. No fixture or shared-code edits were needed; only assigned row files and required worker notes were changed.
