# Benchmarks of the plain calls

Time per call of the three most used scalar functions with plain f64 numbers (no uncertainty). A later
change that adds uncertainty must keep these numbers for the plain call.

Method: `cargo bench --bench plain_calls` (file `benches/plain_calls.rs`, no dependency). Each case calls the
function 2 000 000 times in a loop with the inputs passed through `std::hint::black_box`, repeats the loop 7
times and reports the median of the nanoseconds per call. Release profile, one thread, compiler 1.100.1.
Numbers depend on the processor; compare only runs on the same machine.

| function | ns per call (head of 2026-12-23) |
|---|---|
| `airmass_plane_parallel` | 17.6 |
| `observed_magnitude` | 4.8 |
| `signal_to_noise` | 18.3 |

## Batch calls and SIMD candidates

The crate has the batch calls `airmass_plane_parallel_batch`, `observed_magnitude_batch` and
`signal_to_noise_batch` (module `batch`). Reason for the choice: these are the plain f64 functions that a
user calls for each row of a table (an airmass for each target, a calibration for each star, a
signal-to-noise for each exposure). The other functions are less often called in a loop. A batch element has
the bits of the plain function: no fused multiply-add, no reordered sum. This run measured no speed of a
batch call, so this page gives none.

| function | SIMD candidate | reason |
|---|---|---|
| `airmass_plane_parallel` | no | the main work is `cos`, which is not a fixed sequence of add, subtract, multiply, divide and square root |
| `observed_magnitude` | yes | one multiply and one add for each element |
| `signal_to_noise` | yes | a fixed sequence of add, multiply, divide and one square root for each element |

No SIMD kernel is written in this task. A SIMD kernel must keep the bits of the scalar function.
