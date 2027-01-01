//! Batch calls give the bits of the plain functions.
use ricemath_astro_obs::batch::{
    airmass_plane_parallel_batch, observed_magnitude_batch, signal_to_noise_batch,
};
use ricemath_astro_obs::{Error, airmass_plane_parallel, observed_magnitude, signal_to_noise};

const LENGTHS: [usize; 6] = [0, 1, 63, 64, 65, 200];

fn ramp(n: usize, lo: f64, step: f64) -> Vec<f64> {
    (0..n)
        .map(|i| lo + step * f64::from(u16::try_from(i).unwrap()))
        .collect()
}

#[test]
fn airmass_matches_plain() {
    for n in LENGTHS {
        let z = ramp(n, 0.0, 0.007);
        let mut out = vec![0.0; n];
        assert_eq!(airmass_plane_parallel_batch(&z, &mut out), Ok(None));
        for (zi, oi) in z.iter().zip(&out) {
            assert_eq!(oi.to_bits(), airmass_plane_parallel(*zi).unwrap().to_bits());
        }
    }
}

#[test]
fn airmass_bad_elements_only() {
    for bad in [f64::NAN, f64::INFINITY, -1.0, 2.0] {
        let mut z = ramp(65, 0.1, 0.01);
        z[40] = bad;
        let mut out = vec![0.0; 65];
        let r = airmass_plane_parallel_batch(&z, &mut out).unwrap();
        let (i, e) = r.unwrap();
        assert_eq!(i, 40);
        assert_eq!(Err(e), airmass_plane_parallel(bad));
        for (k, (zi, oi)) in z.iter().zip(&out).enumerate() {
            if k == 40 {
                assert!(oi.is_nan());
            } else {
                assert_eq!(oi.to_bits(), airmass_plane_parallel(*zi).unwrap().to_bits());
            }
        }
    }
}

#[test]
fn airmass_first_bad_index_wins() {
    let z = [0.1, f64::NAN, 5.0];
    let mut out = [0.0; 3];
    let r = airmass_plane_parallel_batch(&z, &mut out).unwrap();
    assert_eq!(r.map(|(i, _)| i), Some(1));
}

#[test]
fn observed_magnitude_matches_plain() {
    for n in LENGTHS {
        let m = ramp(n, 10.0, 0.03);
        let k = ramp(n, 0.1, 0.001);
        let x = ramp(n, 1.0, 0.01);
        let mut out = vec![0.0; n];
        let r = observed_magnitude_batch(&m, &k, &x, &mut out).unwrap();
        assert_eq!(r.map(|(i, _)| i), None);
        for i in 0..n {
            match observed_magnitude(m[i], k[i], x[i]) {
                Ok(v) => assert_eq!(out[i].to_bits(), v.to_bits()),
                Err(_) => assert!(out[i].is_nan()),
            }
        }
    }
}

#[test]
fn signal_to_noise_matches_plain() {
    for n in LENGTHS {
        let a = ramp(n, 5.0, 0.5);
        let b = ramp(n, 1.0, 0.01);
        let c = ramp(n, 0.1, 0.001);
        let d = ramp(n, 3.0, 0.01);
        let e = ramp(n, 1.0, 1.0);
        let f = ramp(n, 30.0, 0.5);
        let mut out = vec![0.0; n];
        let r = signal_to_noise_batch(&a, &b, &c, &d, &e, &f, &mut out).unwrap();
        assert_eq!(r.map(|(i, _)| i), None);
        for i in 0..n {
            match signal_to_noise(a[i], b[i], c[i], d[i], e[i], f[i]) {
                Ok(v) => assert_eq!(out[i].to_bits(), v.to_bits()),
                Err(_) => assert!(out[i].is_nan()),
            }
        }
    }
}

#[test]
fn length_errors() {
    let mut out = [7.0; 3];
    let err = |r: Result<_, Error>| matches!(r, Err(Error::InvalidInput { name: "length", .. }));
    assert!(err(airmass_plane_parallel_batch(&[0.1, 0.2], &mut out)));
    assert_eq!(out, [7.0; 3]);
    let s = [1.0; 3];
    for wrong in [&s[..2], &[1.0; 4][..]] {
        for position in 0..3 {
            let mut inputs = [&s[..]; 3];
            inputs[position] = wrong;
            let [m, k, x] = inputs;
            assert!(err(observed_magnitude_batch(m, k, x, &mut out)));
            assert_eq!(out, [7.0; 3], "nothing is written on a length error");
        }
        for position in 0..6 {
            let mut inputs = [&s[..]; 6];
            inputs[position] = wrong;
            let [a, b, c, d, e, f] = inputs;
            assert!(err(signal_to_noise_batch(a, b, c, d, e, f, &mut out)));
            assert_eq!(out, [7.0; 3], "nothing is written on a length error");
        }
    }
}

#[test]
fn observed_magnitude_bad_elements_only() {
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let m = [12.0; 65];
        let k = [0.1; 65];
        let mut x = [1.0; 65];
        x[40] = bad;
        let mut out = [0.0; 65];
        let (index, error) = observed_magnitude_batch(&m, &k, &x, &mut out)
            .unwrap()
            .unwrap();
        assert_eq!(index, 40);
        assert_eq!(Err(error), observed_magnitude(m[40], k[40], bad));
        for i in 0..65 {
            if i == 40 {
                assert!(out[i].is_nan());
            } else {
                assert_eq!(
                    out[i].to_bits(),
                    observed_magnitude(m[i], k[i], x[i]).unwrap().to_bits()
                );
            }
        }
    }
}

#[test]
fn signal_to_noise_bad_elements_only() {
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let s = [1.0; 65];
        let mut source = s;
        source[40] = bad;
        let mut out = [0.0; 65];
        let (index, error) = signal_to_noise_batch(&source, &s, &s, &s, &s, &s, &mut out)
            .unwrap()
            .unwrap();
        assert_eq!(index, 40);
        assert_eq!(Err(error), signal_to_noise(bad, 1.0, 1.0, 1.0, 1.0, 1.0));
        for i in 0..65 {
            if i == 40 {
                assert!(out[i].is_nan());
            } else {
                assert_eq!(
                    out[i].to_bits(),
                    signal_to_noise(source[i], 1.0, 1.0, 1.0, 1.0, 1.0)
                        .unwrap()
                        .to_bits()
                );
            }
        }
    }
}

#[test]
fn benchmark_page_explains_each_simd_decision() {
    // Given the benchmark page, when read, then every chosen function has a SIMD decision and reason.
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/benchmarks.md");
    if !path.is_file() {
        println!("skipped: docs/benchmarks.md is absent from this package");
        return;
    }
    let page = std::fs::read_to_string(path).unwrap();
    for (name, decision, operation) in [
        ("airmass_plane_parallel", "no", "cos"),
        ("observed_magnitude", "yes", "multiply"),
        ("signal_to_noise", "yes", "square root"),
    ] {
        let prefix = format!("| `{name}` | {decision} | ");
        let row = page.lines().find_map(|line| line.strip_prefix(&prefix));
        assert!(
            row.is_some_and(|reason| reason.contains(operation)),
            "{name}"
        );
        assert!(page.contains(&format!("`{name}_batch`")));
    }
    assert!(page.contains("This run measured no speed of a"));
}
