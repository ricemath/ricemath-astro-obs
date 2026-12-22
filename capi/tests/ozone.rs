//! Ozone functions through the C ABI replay the reference rows of `tests/data/` and agree bit for bit
//! with the Rust results; invalid input gives an error code and no output.
#[cfg(test)]
mod tests {
    use core::str::FromStr;
    use ricemath_astro_obs::ozone as o;
    use ricemath_astro_obs_capi::{self as c, RmAstroobsErrorDetail};

    fn list<T: FromStr>(s: &str) -> Vec<T> {
        s.split(',').map(|v| v.parse().ok().unwrap()).collect()
    }

    fn detail() -> RmAstroobsErrorDetail {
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

    macro_rules! replay {
        ($name:ident, $ty:ty, $file:literal, $suffix:ident) => {
            // Given the reference rows, when each runs through C, then C equals Rust bits or errs like Rust.
            #[test]
            fn $name() {
                let data = include_str!($file);
                let mut lines = data.lines().filter(|l| !l.starts_with('#'));
                lines.next();
                let (mut rows, mut errors) = (0, 0);
                for line in lines {
                    let r: Vec<&str> = line.split('\t').collect();
                    let a: Vec<&str> = r[1..5].iter().copied().filter(|s| *s != "-").collect();
                    let one = |i: usize| -> $ty { a[i].parse().ok().unwrap() };
                    let mut out: $ty = 0.0;
                    let mut d = detail();
                    let (po, pd) = (&raw mut out, &raw mut d);
                    let (want, code) = match r[0] {
                        "ozone_column_from_dobson" => {
                            // SAFETY: the output and detail pointers refer to live caller-owned values.
                            (o::ozone_column_from_dobson(one(0)), unsafe {
                                $suffix::column(one(0), po, pd)
                            })
                        }
                        // SAFETY: the output and detail pointers refer to live caller-owned values.
                        "ozone_optical_depth" => (o::ozone_optical_depth(one(0), one(1)), unsafe {
                            $suffix::depth(one(0), one(1), po, pd)
                        }),
                        "ozone_extinction_magnitude" => {
                            // SAFETY: the output and detail pointers refer to live caller-owned values.
                            (o::ozone_extinction_magnitude(one(0), one(1)), unsafe {
                                $suffix::mag(one(0), one(1), po, pd)
                            })
                        }
                        f => {
                            let (w, x) = (list::<$ty>(a[0]), list::<$ty>(a[1]));
                            if f == "ozone_cross_section_interpolated" {
                                (
                                    o::ozone_cross_section_interpolated(&w, &x, one(2)),
                                    // SAFETY: both slices and the caller-owned outputs outlive the call.
                                    unsafe {
                                        $suffix::interp(
                                            w.as_ptr(),
                                            w.len(),
                                            x.as_ptr(),
                                            x.len(),
                                            one(2),
                                            po,
                                            pd,
                                        )
                                    },
                                )
                            } else {
                                (
                                    o::ozone_optical_depth_from_table(&w, &x, one(2), one(3)),
                                    // SAFETY: both slices and the caller-owned outputs outlive the call.
                                    unsafe {
                                        $suffix::table(
                                            w.as_ptr(),
                                            w.len(),
                                            x.as_ptr(),
                                            x.len(),
                                            one(2),
                                            one(3),
                                            po,
                                            pd,
                                        )
                                    },
                                )
                            }
                        }
                    };
                    rows += 1;
                    match want {
                        Ok(v) => {
                            assert_eq!(code, 0, "{line}");
                            assert_eq!(out.to_bits(), v.to_bits(), "{line}");
                        }
                        Err(_) => {
                            errors += 1;
                            assert_ne!(code & 255, 0, "{line}");
                            assert_eq!(out.to_bits(), 0, "{line}");
                        }
                    }
                }
                assert!(rows > 20 && errors > 0);
            }
        };
    }

    mod f64s {
        pub(super) use ricemath_astro_obs_capi::{
            rm_astroobs_ozone_column_from_dobson as column,
            rm_astroobs_ozone_cross_section_interpolated as interp,
            rm_astroobs_ozone_extinction_magnitude as mag,
            rm_astroobs_ozone_optical_depth as depth,
            rm_astroobs_ozone_optical_depth_from_table as table,
        };
    }
    mod f32s {
        pub(super) use ricemath_astro_obs_capi::{
            rm_astroobs_ozone_column_from_dobson_f32 as column,
            rm_astroobs_ozone_cross_section_interpolated_f32 as interp,
            rm_astroobs_ozone_extinction_magnitude_f32 as mag,
            rm_astroobs_ozone_optical_depth_f32 as depth,
            rm_astroobs_ozone_optical_depth_from_table_f32 as table,
        };
    }
    replay!(c_matches_rust_f64, f64, "../../tests/data/ozone.tsv", f64s);
    replay!(
        c_matches_rust_f32,
        f32,
        "../../tests/data/ozone_f32.tsv",
        f32s
    );

    // Given a null table pointer, when called, then the code is a null-pointer error and no output.
    #[test]
    fn null_table_is_an_error() {
        let mut out = 1.0_f64;
        let x = [1.0_f64, 2.0];
        // SAFETY: `out` is live; the null pointer is checked by the callee.
        let code = unsafe {
            c::rm_astroobs_ozone_cross_section_interpolated(
                core::ptr::null(),
                2,
                x.as_ptr(),
                2,
                1.5,
                &raw mut out,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code & 255, c::RM_ASTROOBS_NULL_POINTER);
        assert_eq!(out.to_bits(), 1.0_f64.to_bits());
    }
}
