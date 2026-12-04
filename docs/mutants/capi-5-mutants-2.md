Previously not caught: 3; killed by this row: 0; equivalent: 3.

The target is `capi/src/../tests/mutants_2_run.rs`, an existing test
file, not the implementation of the C library. These mutations leave the
C API unchanged. Equivalence here is relative to the correct implementation
and the existing calls to these private test helpers; removing assertions
can weaken detection of a separate production fault.

| Location | Mutation | Code fact that makes it equivalent |
| --- | --- | --- |
| `capi/tests/mutants_2_run.rs:10:5`, `check_text` | Replace the whole body with `()` | This private helper only asserts that the returned field and reason match the core error text and have a zero-filled tail, so removing its passing assertions changes neither the C call nor any value used later. |
| `capi/tests/mutants_2_run.rs:22:15`, `dirty_detail` | Delete unary `-` from `code: -1` | Both calls that use this helper pass writable detail storage to `finish`, which writes a complete success or error struct without reading the old code, so either initial code (`-1` or `1`) produces the same checked detail. |
| `capi/tests/mutants_2_run.rs:35:5`, `check_numbers` | Replace the whole body with `()` | This private helper only asserts the returned code and zero numeric details, so removing its passing assertions has no side effects and changes no subsequent result. |

No production defect was found. No test is added to inspect the source text
or require a particular initial sentinel: such a test would constrain test
implementation rather than a C caller's observable result. The existing
regressions still compare exported output bits and error text with the core
crate, including the included and excluded zenith bounds.

Validation with cargo-mutants 27.1.0 used the requested command twice:

```sh
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-astro-obs-capi -f capi/src/../tests/mutants_2_run.rs --no-shuffle -j 4 -o target/mutants-capi-5
```

Both runs reported four mutations: the three `MISSED` entries in the table
and one unviable mutation, with no `TIMEOUT` entry. The exit status was 2
because these equivalent mutations remain missed.

The focused `mutants_2_run` integration suite passed all three tests,
including its nested two-test no_std suite.

`cargo test --offline --workspace -j 2` passed.

`nice -n 10 tools/gate.sh` exited 1 at the XLL clang-tidy step:
`excel-xll/src/xll.c:37:50` uses `size_t` without directly including its
providing header (`misc-include-cleaner`, warnings treated as errors).
The gate did not reach `GATE GREEN`. Rust, C, Go, WebAssembly, Perl,
Python, MATLAB/Octave and Excel checks before that step passed. This row
changes no production code, and the XLL file is outside its authorized
file set, so the unrelated lint failure is left for its owner.
