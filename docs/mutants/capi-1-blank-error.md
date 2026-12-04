Previously uncaught: 4; killed by this row: 3; equivalent in the requested default-feature run: 1.

The baseline used cargo-mutants 27.1.0 and found the four reported survivors
among 44 candidates (35 caught and 5 unviable). The rerun uses the same package,
file filter and order, with two workers to respect the project CPU limit.

| Location | Mutation | Classification and checkable reason |
|---|---|---|
| `capi/src/lib.rs`, non-`std` `run` (line 62) | Replace body with `Ok(Ok(Default::default()))` | Equivalent only in the requested default-feature run: `#[cfg(not(feature = "std"))]` excludes this function, so its body cannot affect that executable. |
| `capi/src/lib.rs`, `rm_astroobs_error_kind` (line 395) | Return `1` | Killed by `every_kind_decodes_exactly_with_and_without_position`, which requires each low byte, including zero, unchanged through the export. |
| `capi/src/lib.rs`, `tests::blank` (line 762) | Delete the minus sign in `code: -9` | Killed by `blank_keeps_every_dirty_sentinel`, which requires the negative sentinel before any call overwrites it. |
| `capi/src/lib.rs`, `tests::check` (line 786) | Replace the body with `()` | Killed by `check_rejects_each_corrupt_detail_field`, which requires the helper to reject each individually corrupted detail field. |

The first entry is not a claim of equivalence across feature configurations.
Enabling its non-`std` body makes the proposed replacement require `O: Default`,
which the generic function does not require. A normal host integration-test
build with `--no-default-features` also fails because the C static/shared library
has no host panic handler; an rlib-only build checks the real non-`std` body.
No production change is needed or made.

The new integration test is `capi/tests/mutants_1_blank_error.rs`. It checks exact
kind names for all six defined kinds and an unknown kind, using bare and packed
codes, including negative codes. It checks successful output bits against the
core result, an invalid upper-bound input against the core error, null-output
precedence, untouched output on failure, detail fields and zero numeric set bits.
The f32 export is checked at zero, at a nonzero valid input and at the excluded
upper bound; omitting the optional detail must preserve both status and output
bits. Expected results and error text come from the core crate.
Private tests also check exact-capacity, short and empty text buffers and UTF-8
truncation, including the final NUL byte.

Validation: the final cargo-mutants run tested 44 candidates: 38 caught, 5
unviable and 1 missed, with no timeouts. The only MISSED entry is the excluded
non-`std` `run` body listed above. The three other original survivors are caught.
`cargo test --offline --locked -j 2 --workspace` passes, as does the real
non-`std` rlib build (`cargo rustc --offline --locked -j 2 -p
ricemath-astro-obs-capi --lib --no-default-features --crate-type rlib`).
The full gate exits zero with `GATE GREEN`; in a restricted filesystem it uses
`XDG_CACHE_HOME=/tmp/astroobs-mutants-1-cache` so Go staticcheck can write its cache.
