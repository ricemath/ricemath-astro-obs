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
