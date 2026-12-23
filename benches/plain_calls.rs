//! Time per call of the three most used scalar functions (plain f64 calls, no uncertainty).
//! Run: `cargo bench --bench plain_calls`. No dependency: `std::time::Instant` and `black_box`.

use core::hint::black_box;
use std::io::Write;
use std::time::Instant;

use ricemath_astro_obs::airmass::airmass_plane_parallel;
use ricemath_astro_obs::extinction::observed_magnitude;
use ricemath_astro_obs::snr::signal_to_noise;

const CALLS: u32 = 2_000_000;
const ROUNDS: usize = 7;

/// Median over `ROUNDS` rounds of the nanoseconds per call of `f`.
fn ns_per_call(mut f: impl FnMut() -> f64) -> f64 {
    let mut rounds = [0.0_f64; ROUNDS];
    for slot in &mut rounds {
        let start = Instant::now();
        let mut sink = 0.0_f64;
        for _ in 0..CALLS {
            sink += f();
        }
        black_box(sink);
        *slot = start.elapsed().as_secs_f64() * 1.0e9 / f64::from(CALLS);
    }
    rounds.sort_by(f64::total_cmp);
    rounds.get(ROUNDS / 2).copied().unwrap_or(f64::NAN)
}

fn main() {
    let mut out = std::io::stdout().lock();
    let cases: [(&str, f64); 3] = [
        (
            "airmass_plane_parallel",
            ns_per_call(|| airmass_plane_parallel(black_box(0.8_f64)).unwrap_or(0.0)),
        ),
        (
            "observed_magnitude",
            ns_per_call(|| {
                observed_magnitude(black_box(12.5_f64), black_box(0.2), black_box(1.3))
                    .unwrap_or(0.0)
            }),
        ),
        (
            "signal_to_noise",
            ns_per_call(|| {
                signal_to_noise(
                    black_box(100.0_f64),
                    black_box(10.0),
                    black_box(0.1),
                    black_box(5.0),
                    black_box(25.0),
                    black_box(60.0),
                )
                .unwrap_or(0.0)
            }),
        ),
    ];
    for (name, ns) in cases {
        writeln!(out, "{name}: {ns:.2} ns per call").ok();
    }
}
