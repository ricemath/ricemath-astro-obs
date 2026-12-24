//! Given the plain C calls, When they run next to the optional uncertainty exports, Then a plain call
//! costs about the same as the core call (the C layer adds only a pointer check) and gives the same bits.
//! The bound is loose on purpose: it finds a gross slowdown of the plain path, not noise.

use core::hint::black_box;
use core::ptr::null_mut;
use std::time::Instant;

use ricemath_astro_obs::airmass::airmass_plane_parallel;
use ricemath_astro_obs_capi::rm_astroobs_airmass_plane_parallel;

const CALLS: u32 = 300_000;
const ROUNDS: usize = 5;

/// Best (smallest) nanoseconds per call over a few rounds; the minimum is the least noisy.
fn best_ns(mut f: impl FnMut(f64) -> f64) -> f64 {
    let mut best = f64::MAX;
    for _ in 0..ROUNDS {
        let start = Instant::now();
        let mut sink = 0.0_f64;
        for i in 0..CALLS {
            sink += f(black_box(0.1 + f64::from(i % 1000) * 1e-3));
        }
        black_box(sink);
        best = best.min(start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS));
    }
    best
}

#[test]
fn plain_c_call_costs_about_the_core_call_and_keeps_its_bits() {
    let core_ns = best_ns(|z| airmass_plane_parallel(z).unwrap());
    let c = best_ns(|z| {
        let mut out = 0.0_f64;
        // SAFETY: `out` is a live, aligned f64; the detail pointer may be null.
        let status = unsafe { rm_astroobs_airmass_plane_parallel(z, &raw mut out, null_mut()) };
        assert_eq!(status, 0);
        out
    });
    assert!(c < 5_000.0, "plain C call takes {c} ns");
    assert!(
        c < 20.0 * core_ns + 100.0,
        "plain C call {c} ns against core {core_ns} ns"
    );
    let mut out = 0.0_f64;
    // SAFETY: as above.
    let status = unsafe { rm_astroobs_airmass_plane_parallel(0.5, &raw mut out, null_mut()) };
    assert_eq!(status, 0);
    assert_eq!(
        out.to_bits(),
        airmass_plane_parallel(0.5_f64).unwrap().to_bits()
    );
}
