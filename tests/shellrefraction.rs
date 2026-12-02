//! Homogeneous shell refraction: independent reference routes O and X, and properties P.

use ricemath_astro_obs::refraction::{
    refraction_from_apparent, refraction_shell_from_apparent, refraction_shell_from_true,
};
use ricemath_astro_obs::Float;

fn properties<T: Float>() {
    for n in [T::ONE, T::ONE + T::ONE / T::from(3000), T::from(13) / T::from(10)] {
        for r in [T::from(10), T::from(800), T::from(1000) * T::from(1000)] {
            assert_eq!(refraction_shell_from_apparent(T::ZERO, n, r).unwrap().to_f64().to_bits(), 0);
            assert_eq!(refraction_shell_from_true(T::ZERO, n, r).unwrap().to_f64().to_bits(), 0);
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
