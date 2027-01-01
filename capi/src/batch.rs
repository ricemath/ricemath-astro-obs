//! Batch C calls: one plain function over the rows of a table (header `ricemath_astroobs_batch.h`).
//!
//! This file is not read by `tools/gen_capi.py`: the plain header stays unchanged and the batch header
//! declares these exports by hand. An element with an invalid input gets NaN; the call returns the
//! code of the first such element and sets `index` in the detail struct.

use crate::{
    Fault, RM_ASTROOBS_DETAIL_INDEX, RM_ASTROOBS_NULL_POINTER, RM_ASTROOBS_OK, RM_ASTROOBS_PANIC,
    RmAstroobsErrorDetail, at, fault_of, run,
};
use core::slice;
use ricemath_astro_obs::Error;
use ricemath_astro_obs::batch;

/// Writes the detail struct once if `detail` is not null; returns the code.
///
/// # Safety
///
/// `detail` is null, or aligned and valid for one write.
unsafe fn finish(
    result: Result<(), (Fault, Option<usize>)>,
    detail: *mut RmAstroobsErrorDetail,
) -> i32 {
    let (code, d) = match result {
        Ok(()) => {
            let ok = Fault {
                code: 0,
                field: "",
                reason: "",
            };
            (RM_ASTROOBS_OK, ok.detail())
        }
        Err((f, index)) => {
            let mut d = f.detail();
            if let Some(i) = index {
                d.index = u64::try_from(i).unwrap_or(u64::MAX);
                d.set |= RM_ASTROOBS_DETAIL_INDEX;
            }
            (d.code, d)
        }
    };
    if !detail.is_null() {
        // SAFETY: `detail` is not null and the caller guarantees it is valid for one write.
        unsafe { detail.write(d) };
    }
    code
}

/// A slice of `n` doubles.
///
/// # Safety
///
/// `p` is not null and valid for `n` reads during `'a`.
unsafe fn input<'a>(p: *const f64, n: usize) -> &'a [f64] {
    // SAFETY: the caller guarantees `p` is valid for `n` reads.
    unsafe { slice::from_raw_parts(p, n) }
}

/// A mutable slice of `n` doubles.
///
/// # Safety
///
/// `p` is not null and valid for `n` writes during `'a`, and overlaps no other slice.
unsafe fn output<'a>(p: *mut f64, n: usize) -> &'a mut [f64] {
    // SAFETY: the caller guarantees `p` is valid for `n` writes.
    unsafe { slice::from_raw_parts_mut(p, n) }
}

fn null(name: &'static str, params: &[&str]) -> (Fault, Option<usize>) {
    (
        Fault {
            code: at(RM_ASTROOBS_NULL_POINTER, name, params),
            field: name,
            reason: "the pointer is null",
        },
        None,
    )
}

type Outcome = Result<Result<Option<(usize, Error)>, Error>, ()>;

fn convert(r: Outcome, params: &[&str]) -> Result<(), (Fault, Option<usize>)> {
    match r {
        Err(()) => Err((
            Fault {
                code: RM_ASTROOBS_PANIC,
                field: "",
                reason: "the library had an internal error",
            },
            None,
        )),
        Ok(Err(e)) => Err((fault_of(&e, params), None)),
        Ok(Ok(None)) => Ok(()),
        Ok(Ok(Some((i, e)))) => Err((fault_of(&e, params), Some(i))),
    }
}

/// Batch of `airmass_plane_parallel` over `n` elements.
///
/// Returns 0, or the code of the first invalid element (its index is in `detail`).
///
/// # Safety
///
/// `zenith` and `out` are null or valid for `n` doubles, and do not overlap. `detail` is null, or
/// aligned and valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_astroobs_airmass_plane_parallel_batch(
    zenith: *const f64,
    n: usize,
    out: *mut f64,
    detail: *mut RmAstroobsErrorDetail,
) -> i32 {
    const P: [&str; 3] = ["zenith", "n", "out"];
    let result = if zenith.is_null() {
        Err(null("zenith", &P))
    } else if out.is_null() {
        Err(null("out", &P))
    } else {
        // SAFETY: the pointer is not null and the caller guarantees `n` valid elements.
        let z = unsafe { input(zenith, n) };
        // SAFETY: the pointer is not null and the caller guarantees `n` valid elements.
        let o = unsafe { output(out, n) };
        convert(run(|| batch::airmass_plane_parallel_batch(z, o)), &P)
    };
    // SAFETY: the caller guarantees `detail` is null or valid for one write.
    unsafe { finish(result, detail) }
}

/// Batch of `observed_magnitude` over `n` rows.
///
/// # Safety
///
/// Each input pointer and `out` are null or valid for `n` doubles; `out` overlaps no input.
/// `detail` is null, or aligned and valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_astroobs_observed_magnitude_batch(
    magnitude: *const f64,
    coefficient: *const f64,
    airmass: *const f64,
    n: usize,
    out: *mut f64,
    detail: *mut RmAstroobsErrorDetail,
) -> i32 {
    const P: [&str; 5] = ["magnitude", "coefficient", "airmass", "n", "out"];
    let ins = [
        ("magnitude", magnitude),
        ("coefficient", coefficient),
        ("airmass", airmass),
    ];
    let result = if let Some((name, _)) = ins.iter().find(|(_, p)| p.is_null()) {
        Err(null(name, &P))
    } else if out.is_null() {
        Err(null("out", &P))
    } else {
        // SAFETY: the pointer is not null and the caller guarantees `n` valid elements.
        let m = unsafe { input(magnitude, n) };
        // SAFETY: the pointer is not null and the caller guarantees `n` valid elements.
        let k = unsafe { input(coefficient, n) };
        // SAFETY: the pointer is not null and the caller guarantees `n` valid elements.
        let x = unsafe { input(airmass, n) };
        // SAFETY: the pointer is not null and the caller guarantees `n` valid elements.
        let o = unsafe { output(out, n) };
        convert(run(|| batch::observed_magnitude_batch(m, k, x, o)), &P)
    };
    // SAFETY: the caller guarantees `detail` is null or valid for one write.
    unsafe { finish(result, detail) }
}

/// Batch of `signal_to_noise` over `n` rows.
///
/// # Safety
///
/// Each input pointer and `out` are null or valid for `n` doubles; `out` overlaps no input.
/// `detail` is null, or aligned and valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_astroobs_signal_to_noise_batch(
    source_rate: *const f64,
    sky_rate: *const f64,
    dark_rate: *const f64,
    read_noise: *const f64,
    pixels: *const f64,
    exposure: *const f64,
    n: usize,
    out: *mut f64,
    detail: *mut RmAstroobsErrorDetail,
) -> i32 {
    const P: [&str; 8] = [
        "source_rate",
        "sky_rate",
        "dark_rate",
        "read_noise",
        "pixels",
        "exposure",
        "n",
        "out",
    ];
    let ins = [
        ("source_rate", source_rate),
        ("sky_rate", sky_rate),
        ("dark_rate", dark_rate),
        ("read_noise", read_noise),
        ("pixels", pixels),
        ("exposure", exposure),
    ];
    let result = if let Some((name, _)) = ins.iter().find(|(_, p)| p.is_null()) {
        Err(null(name, &P))
    } else if out.is_null() {
        Err(null("out", &P))
    } else {
        // SAFETY: the pointer is not null and the caller guarantees `n` valid elements.
        let a = unsafe { input(source_rate, n) };
        // SAFETY: the pointer is not null and the caller guarantees `n` valid elements.
        let b = unsafe { input(sky_rate, n) };
        // SAFETY: the pointer is not null and the caller guarantees `n` valid elements.
        let c = unsafe { input(dark_rate, n) };
        // SAFETY: the pointer is not null and the caller guarantees `n` valid elements.
        let d = unsafe { input(read_noise, n) };
        // SAFETY: the pointer is not null and the caller guarantees `n` valid elements.
        let e = unsafe { input(pixels, n) };
        // SAFETY: the pointer is not null and the caller guarantees `n` valid elements.
        let f = unsafe { input(exposure, n) };
        // SAFETY: the pointer is not null and the caller guarantees `n` valid elements.
        let o = unsafe { output(out, n) };
        convert(
            run(|| batch::signal_to_noise_batch(a, b, c, d, e, f, o)),
            &P,
        )
    };
    // SAFETY: the caller guarantees `detail` is null or valid for one write.
    unsafe { finish(result, detail) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn airmass_batch_gives_bits_and_index() {
        let z = [0.0, 0.5, 2.0, 0.7];
        let mut out = [0.0; 4];
        // SAFETY: the pointers are valid for 4 doubles; detail is null.
        let code = unsafe {
            rm_astroobs_airmass_plane_parallel_batch(
                z.as_ptr(),
                4,
                out.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 1 + 256);
        assert!(out[2].is_nan());
        assert_eq!(
            out[1].to_bits(),
            ricemath_astro_obs::airmass_plane_parallel(0.5_f64)
                .unwrap()
                .to_bits()
        );
    }

    #[test]
    fn null_pointer_gives_code() {
        // SAFETY: a null pointer is allowed and reported.
        let code = unsafe {
            rm_astroobs_observed_magnitude_batch(
                core::ptr::null(),
                core::ptr::null(),
                core::ptr::null(),
                0,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 3 + 256);
    }
}
