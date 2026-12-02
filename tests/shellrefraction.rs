//! Homogeneous shell refraction: independent reference routes O and X, and properties P.

use ricemath_astro_obs::Float;
use ricemath_astro_obs::refraction::{
    refraction_from_apparent, refraction_shell_from_apparent, refraction_shell_from_true,
};

fn properties<T: Float>() {
    for n in [
        T::ONE,
        T::ONE + T::ONE / T::from(3000),
        T::from(13) / T::from(10),
    ] {
        for r in [T::from(10), T::from(800), T::from(1000) * T::from(1000)] {
            assert_eq!(
                refraction_shell_from_apparent(T::ZERO, n, r)
                    .unwrap()
                    .to_f64()
                    .to_bits(),
                0
            );
            assert_eq!(
                refraction_shell_from_true(T::ZERO, n, r)
                    .unwrap()
                    .to_f64()
                    .to_bits(),
                0
            );
            for z in [T::ONE / T::from(1000), T::HALF, T::from(3) / T::from(4)] {
                let shell = refraction_shell_from_apparent(z, n, r).unwrap();
                let inverse = refraction_shell_from_true(z + shell, n, r).unwrap();
                let bound = T::from(64) * T::EPSILON * (z + shell);
                assert!((shell - inverse).abs() <= bound);
                let plane = refraction_from_apparent(z, n).unwrap();
                assert!(shell <= plane + T::from(64) * T::EPSILON * plane);
            }
        }
    }
    let r = T::from(1000) * T::from(1000) * T::from(1000) * T::from(1000);
    let n = T::ONE + T::from(3) / T::from(10000);
    let z = T::HALF;
    let shell = refraction_shell_from_apparent(z, n, r).unwrap();
    let plane = refraction_from_apparent(z, n).unwrap();
    let scale = plane + n * z.tan();
    assert!((shell - plane).abs() <= T::from(64) * T::EPSILON * scale);
}

#[test]
fn properties_f64() {
    properties::<f64>();
}

#[test]
fn properties_f32() {
    properties::<f32>();
}

fn replay<T: Float + core::str::FromStr>(text: &str) {
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(
        lines.next().unwrap(),
        concat!(
            "function\tvariant\ta1\ta2\ta3\ta4\ta5\ta6\ta7\ta8\t",
            "error\to\tscale\tk\tx"
        )
    );
    let mut counts = [(0, 0, 0); 2];
    for line in lines {
        let cells: Vec<_> = line.split('\t').collect();
        let [
            name,
            variant,
            a1,
            a2,
            a3,
            "-",
            "-",
            "-",
            "-",
            "-",
            error,
            o,
            scale,
            k,
            x,
        ] = cells.as_slice()
        else {
            panic!("bad fixture: {line}");
        };
        assert_eq!(*variant, "-");
        let [z, n, r] = [a1, a2, a3].map(|a| a.parse::<T>().ok().unwrap());
        let (index, result) = match *name {
            "refraction_shell_from_apparent" => (0, refraction_shell_from_apparent(z, n, r)),
            "refraction_shell_from_true" => (1, refraction_shell_from_true(z, n, r)),
            _ => panic!("unknown function: {line}"),
        };
        let count = counts.get_mut(index).unwrap();
        count.0 += 1;
        if let Some(want) = error.strip_prefix("InvalidInput:") {
            assert_invalid(result, want);
            count.1 += 1;
        } else if *error == "NoValue" {
            assert!(
                matches!(result, Err(ricemath_astro_obs::Error::NoValue { .. })),
                "{line}"
            );
            count.1 += 1;
        } else {
            assert_eq!(*error, "-");
            let got = result.unwrap().to_f64();
            let [o, scale, k] = [o, scale, k].map(|v| v.parse::<f64>().unwrap());
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!(got.is_finite() && o.is_finite() && scale >= 0.0);
            if scale.to_bits() == 0 {
                assert_eq!(got.to_bits(), o.to_bits(), "{line}");
            } else {
                assert!((got - o).abs() <= bound, "{line}: got {got}, bound {bound}");
            }
            if *x != "-" {
                let x = x.parse::<f64>().unwrap();
                assert!((x - o).abs() <= 1e-9 * scale, "{line}");
                assert!((got - x).abs() <= bound + (x - o).abs(), "{line}");
                count.2 += 1;
            }
        }
    }
    for (total, errors, independent) in counts {
        assert!(total >= 40 && errors >= 10 && independent >= 20);
    }
}

fn assert_invalid<T: Float>(got: Result<T, ricemath_astro_obs::Error>, want: &str) {
    assert!(
        matches!(got, Err(ricemath_astro_obs::Error::InvalidInput { name, .. }) if name == want),
        "{got:?}"
    );
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/shellrefraction.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/shellrefraction_f32.tsv"));
}

#[test]
fn validation_order_and_horizon() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 2.0] {
        assert_invalid(
            refraction_shell_from_apparent(bad, 0.0, 0.0),
            "apparent_zenith",
        );
        assert_invalid(refraction_shell_from_true(bad, 0.0, 0.0), "true_zenith");
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0] {
        assert_invalid(refraction_shell_from_apparent(0.0, bad, 0.0), "index");
        assert_invalid(refraction_shell_from_true(0.0, bad, 0.0), "index");
        assert_invalid(
            refraction_shell_from_apparent(0.0, 1.0, bad),
            "radius_ratio",
        );
        assert_invalid(refraction_shell_from_true(0.0, 1.0, bad), "radius_ratio");
    }
    assert_invalid(
        refraction_shell_from_true(0.5, 1.0, f64::MAX),
        "radius_ratio",
    );
    let mut previous = 0.0;
    for i in 1..=32 {
        let true_z = f64::from(i) * core::f64::consts::FRAC_PI_2 / 32.0;
        let r = refraction_shell_from_true(true_z, 1.3, 800.0).unwrap();
        let apparent = true_z - r;
        assert!(apparent > previous);
        let forward = refraction_shell_from_apparent(apparent, 1.3, 800.0).unwrap();
        assert!((forward - r).abs() <= 64.0 * f64::EPSILON * (1.0 + true_z));
        previous = apparent;
    }
}

#[test]
fn extreme_finite_indices_and_radius_ratios() {
    // Grouping n*r before multiplying sin(z) retains a ray for subnormal shell ratios.
    let z = 0.5_f64;
    let r = f64::from_bits(1);
    let n = f64::MAX;
    let got = refraction_shell_from_apparent(z, n, r).unwrap();
    let leading = (n * r) * libm::sin(z);
    assert!((got - leading).abs() <= 64.0 * f64::EPSILON * leading);
    let z = 0.5_f32;
    let r = f32::from_bits(1);
    let n = f32::MAX;
    let got = refraction_shell_from_apparent(z, n, r).unwrap();
    let leading = (n * r) * libm::sinf(z);
    assert!((got - leading).abs() <= 64.0 * f32::EPSILON * leading);
    for r in [f64::from_bits(1), 800.0, f64::MAX / 4.0] {
        let value = refraction_shell_from_true(0.5, f64::MAX, r).unwrap();
        assert!(value.is_finite() && (0.0..=0.5).contains(&value));
    }
}
