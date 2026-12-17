//! Seeing and Dawes-limit functions through the C ABI agree bit for bit with the Rust results.
#[cfg(test)]
mod tests {
    use ricemath_astro_obs::seeing;
    use ricemath_astro_obs_capi::{self as c, RmAstroobsErrorDetail};

    fn blank() -> RmAstroobsErrorDetail {
        RmAstroobsErrorDetail {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }

    // Given valid inputs, when the C functions run, then the result bits equal the Rust bits.
    #[test]
    fn valid_seeing_and_dawes_give_core_bits() {
        let mut out = 0.0_f64;
        let mut d = blank();
        // SAFETY: `out` and `d` are valid, live, caller-owned values for the duration of each call.
        let code = unsafe { c::rm_astroobs_dawes_limit(200.0, &raw mut out, &raw mut d) };
        assert_eq!(code, 0);
        assert_eq!(
            out.to_bits(),
            seeing::dawes_limit(200.0_f64).unwrap().to_bits()
        );

        // SAFETY: as above.
        let code =
            unsafe { c::rm_astroobs_seeing_fwhm_fried(5.0e-7, 0.1, &raw mut out, &raw mut d) };
        assert_eq!(code, 0);
        assert_eq!(
            out.to_bits(),
            seeing::seeing_fwhm_fried(5.0e-7_f64, 0.1)
                .unwrap()
                .to_bits()
        );

        // SAFETY: as above.
        let code = unsafe {
            c::rm_astroobs_seeing_fwhm_power(1.0e-5, 5.0e-7, 5.5e-7, &raw mut out, &raw mut d)
        };
        assert_eq!(code, 0);
        assert_eq!(
            out.to_bits(),
            seeing::seeing_fwhm_power(1.0e-5_f64, 5.0e-7, 5.5e-7)
                .unwrap()
                .to_bits()
        );
    }

    // Given an aperture of zero, when the C function runs, then it reports invalid input at position 0.
    #[test]
    fn zero_aperture_reports_invalid_input() {
        let mut out = 0.0_f64;
        let mut d = blank();
        // SAFETY: `out` and `d` are valid, live, caller-owned values.
        let code = unsafe { c::rm_astroobs_dawes_limit(0.0, &raw mut out, &raw mut d) };
        assert_eq!(code, 257);
    }

    // Given a null output pointer, when the C function runs, then it reports a null pointer.
    #[test]
    fn null_output_is_reported() {
        let mut d = blank();
        // SAFETY: `d` is a valid caller-owned value; the output is null by design of this test.
        let code = unsafe {
            c::rm_astroobs_seeing_fwhm_fried(5.0e-7, 0.1, core::ptr::null_mut(), &raw mut d)
        };
        assert_eq!(code, 3 + 256 * 3);
    }
}
