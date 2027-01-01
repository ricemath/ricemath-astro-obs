I will resolve the retained merge conflicts while preserving the base language coverage changes and the batch exclusions.
I will check the existing Rust, C and Python batch implementation against the three acceptance criteria.
I will fix missing registrations, documentation or generated lists, then run focused tests and affected gate checks.
The full gate is reserved for the factory by the session instructions.
Resolved language-list conflicts using the base number-form lists plus the three batch exclusions; rebuilt wasm gaps from the current header. Found the C symbol gate omitted the separate batch header and added it to the comparison.
