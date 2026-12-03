//! Scratch scan.
use ricemath_astro_obs::refraction_from_true;

#[test]
fn scan() {
    let n = 2.0_f64;
    for k in 1..200_u32 {
        let z = f64::from(k) * 0.0078;
        let s = z.sin();
        let v = s / n;
        let numer = v * (n - 1.0) * (n + 1.0);
        let c = z.cos();
        let root = n * ((1.0 - v) * (1.0 + v)).sqrt();
        let want = (numer / (root + c)).asin();
        let got = refraction_from_true(z, n).unwrap();
        if got.to_bits() != want.to_bits() {
            println!("DIFF z={z:?} got={got:?} want={want:?}");
        }
    }
}
