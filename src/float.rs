//! The float trait of the crate: the constants and operations that the observing relations need,
//! for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so a
//! function gives the same bits on every platform. Small integer constants come from
//! `From<u16>` (exact in both types), for example `T::from(89) / T::from(10)` for 8.90. The
//! other constants of the crate are associated constants here, rounded to nearest in each type,
//! so that no row needs a cast or a long literal.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
///
/// ```
/// use ricemath_astro_obs::Float;
/// fn half<T: Float>() -> T { T::HALF }
/// assert_eq!(half::<f64>(), 0.5);
/// assert_eq!(half::<f32>(), 0.5_f32);
/// ```
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + From<u16>
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    ///
    /// ```
    /// use ricemath_astro_obs::Float;
    /// assert_eq!(<f64 as Float>::ZERO, 0.0);
    /// ```
    const ZERO: Self;
    /// 1.
    ///
    /// ```
    /// use ricemath_astro_obs::Float;
    /// assert_eq!(<f64 as Float>::ONE, 1.0);
    /// ```
    const ONE: Self;
    /// 2.
    ///
    /// ```
    /// use ricemath_astro_obs::Float;
    /// assert_eq!(<f32 as Float>::TWO, 2.0);
    /// ```
    const TWO: Self;
    /// 1/2.
    ///
    /// ```
    /// use ricemath_astro_obs::Float;
    /// assert_eq!(<f64 as Float>::HALF, 0.5);
    /// ```
    const HALF: Self;
    /// The circle constant pi.
    ///
    /// ```
    /// use ricemath_astro_obs::Float;
    /// assert_eq!(<f64 as Float>::PI, core::f64::consts::PI);
    /// ```
    const PI: Self;
    /// pi / 2 (the zenith distance of the horizon).
    ///
    /// ```
    /// use ricemath_astro_obs::Float;
    /// assert_eq!(<f64 as Float>::FRAC_PI_2, core::f64::consts::FRAC_PI_2);
    /// ```
    const FRAC_PI_2: Self;
    /// The natural logarithm of 10.
    ///
    /// ```
    /// use ricemath_astro_obs::Float;
    /// assert_eq!(<f64 as Float>::LN_10, core::f64::consts::LN_10);
    /// ```
    const LN_10: Self;
    /// The decimal logarithm of `e` (`1 / ln 10`).
    ///
    /// ```
    /// use ricemath_astro_obs::Float;
    /// assert_eq!(<f64 as Float>::LOG10_E, core::f64::consts::LOG10_E);
    /// ```
    const LOG10_E: Self;
    /// The first zero of the Bessel function `J1` divided by pi, 1.2196698912665045: the sine of
    /// the angular radius of the first dark ring of the Airy pattern is this value times
    /// `wavelength / aperture`.
    ///
    /// Precision: the nearest value of the type to the decimal given (`f32` rounds it once).
    /// Provenance: a mathematical constant; no source text was read.
    ///
    /// ```
    /// use ricemath_astro_obs::Float;
    /// assert!((<f64 as Float>::AIRY_FIRST_ZERO - 1.2196698912665045).abs() < 1e-15);
    /// assert!((<f32 as Float>::AIRY_FIRST_ZERO - 1.219_67_f32).abs() < 1e-5);
    /// ```
    const AIRY_FIRST_ZERO: Self;
    /// `1e23 / c` with `c` in angstrom per second, 33356.409519815206: the flux density in Jy is
    /// this value times `f_lambda` (erg s^-1 cm^-2 A^-1) times the square of the wavelength in
    /// angstrom.
    ///
    /// Precision: the nearest value of the type to the decimal given (`f32` rounds it once).
    /// Provenance: `1e23 / c` from the defined speed of light; no source text was read.
    ///
    /// ```
    /// use ricemath_astro_obs::Float;
    /// assert!((<f64 as Float>::JY_PER_FLAMBDA_A2 / 33356.409519815206 - 1.0).abs() < 1e-15);
    /// ```
    const JY_PER_FLAMBDA_A2: Self;
    /// A quiet `NaN`.
    ///
    /// ```
    /// use ricemath_astro_obs::Float;
    /// assert!(<f64 as Float>::NAN.is_nan());
    /// ```
    const NAN: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    ///
    /// ```
    /// use ricemath_astro_obs::Float;
    /// assert_eq!(<f64 as Float>::EPSILON, f64::EPSILON);
    /// ```
    const EPSILON: Self;
    /// The largest finite value.
    ///
    /// ```
    /// use ricemath_astro_obs::Float;
    /// assert_eq!(<f32 as Float>::MAX, f32::MAX);
    /// ```
    const MAX: Self;
    /// The smallest positive normal value.
    ///
    /// ```
    /// use ricemath_astro_obs::Float;
    /// assert_eq!(<f64 as Float>::MIN_POSITIVE, f64::MIN_POSITIVE);
    /// ```
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    ///
    /// ```
    /// use ricemath_astro_obs::Float;
    /// assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
    /// assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
    /// ```
    const MANTISSA_DIGITS: u32;

    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value (libm).
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is `NaN`).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is `NaN`).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `sqrt(self^2 + other^2)` without overflow or underflow of the squares (libm).
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// The decimal logarithm (libm).
    #[must_use]
    fn log10(self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// The tangent (libm).
    #[must_use]
    fn tan(self) -> Self;
    /// The arc sine (libm).
    #[must_use]
    fn asin(self) -> Self;
    /// The arc cosine (libm).
    #[must_use]
    fn acos(self) -> Self;
    /// The arc tangent (libm).
    #[must_use]
    fn atan(self) -> Self;
    /// The arc tangent of `self / other` in the quadrant of the point `(other, self)` (libm).
    #[must_use]
    fn atan2(self, other: Self) -> Self;
    /// The hyperbolic sine (libm).
    #[must_use]
    fn sinh(self) -> Self;
    /// The hyperbolic cosine (libm).
    #[must_use]
    fn cosh(self) -> Self;
    /// True for `NaN`.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor `NaN`.
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ident, $to64:expr, $airy:literal, $jy:literal, $abs:path, $sqrt:path, $hypot:path,
     $exp:path, $expm1:path, $ln:path, $ln1p:path, $log10:path, $sin:path, $cos:path,
     $tan:path, $asin:path, $acos:path, $atan:path, $atan2:path, $sinh:path, $cosh:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = core::$t::consts::PI;
            const FRAC_PI_2: Self = core::$t::consts::FRAC_PI_2;
            const LN_10: Self = core::$t::consts::LN_10;
            const LOG10_E: Self = core::$t::consts::LOG10_E;
            const AIRY_FIRST_ZERO: Self = $airy;
            const JY_PER_FLAMBDA_A2: Self = $jy;
            const NAN: Self = $t::NAN;
            const EPSILON: Self = $t::EPSILON;
            const MAX: Self = $t::MAX;
            const MIN_POSITIVE: Self = $t::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = $t::MANTISSA_DIGITS;

            #[inline]
            fn to_f64(self) -> f64 {
                $to64(self)
            }
            #[inline]
            fn abs(self) -> Self {
                $abs(self)
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn hypot(self, other: Self) -> Self {
                $hypot(self, other)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn exp_m1(self) -> Self {
                $expm1(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn log10(self) -> Self {
                $log10(self)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn tan(self) -> Self {
                $tan(self)
            }
            #[inline]
            fn asin(self) -> Self {
                $asin(self)
            }
            #[inline]
            fn acos(self) -> Self {
                $acos(self)
            }
            #[inline]
            fn atan(self) -> Self {
                $atan(self)
            }
            #[inline]
            fn atan2(self, other: Self) -> Self {
                $atan2(self, other)
            }
            #[inline]
            fn sinh(self) -> Self {
                $sinh(self)
            }
            #[inline]
            fn cosh(self) -> Self {
                $cosh(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                $t::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                $t::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    f64::from,
    1.219_669_9,
    33_356.41,
    libm::fabsf,
    libm::sqrtf,
    libm::hypotf,
    libm::expf,
    libm::expm1f,
    libm::logf,
    libm::log1pf,
    libm::log10f,
    libm::sinf,
    libm::cosf,
    libm::tanf,
    libm::asinf,
    libm::acosf,
    libm::atanf,
    libm::atan2f,
    libm::sinhf,
    libm::coshf
);
impl_float!(
    f64,
    core::convert::identity,
    1.219_669_891_266_504_5,
    33_356.409_519_815_206,
    libm::fabs,
    libm::sqrt,
    libm::hypot,
    libm::exp,
    libm::expm1,
    libm::log,
    libm::log1p,
    libm::log10,
    libm::sin,
    libm::cos,
    libm::tan,
    libm::asin,
    libm::acos,
    libm::atan,
    libm::atan2,
    libm::sinh,
    libm::cosh
);

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(9.0_f32), 3.0));
        assert!(same(Float::hypot(3.0_f32, 4.0), 5.0));
        assert!(same(Float::ln(1.0_f64), 0.0));
        assert!(same(Float::log10(100.0_f64), 2.0));
        assert!(same(Float::log10(1000.0_f32), 3.0));
        assert!(same(Float::exp(0.0_f32), 1.0));
        assert!(same(Float::exp_m1(0.0_f64), 0.0));
        assert!(same(Float::ln_1p(0.0_f64), 0.0));
        assert!(same(Float::sin(0.0_f64), 0.0));
        assert!(same(Float::cos(0.0_f32), 1.0));
        assert!(same(Float::tan(0.0_f64), 0.0));
    }

    #[test]
    fn inverse_and_hyperbolic_functions_use_libm() {
        assert!(same(Float::asin(1.0_f64), core::f64::consts::FRAC_PI_2));
        assert!(same(Float::acos(1.0_f32), 0.0));
        assert!(same(Float::atan(0.0_f64), 0.0));
        assert!(same(
            Float::atan2(1.0_f64, 0.0),
            core::f64::consts::FRAC_PI_2
        ));
        assert!(same(Float::sinh(0.0_f32), 0.0));
        assert!(same(Float::cosh(0.0_f64), 1.0));
        assert!(same(Float::abs(-2.5_f32), 2.5));
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as From<u16>>::from(120), 120.0));
        assert_eq!(Float::to_f64(0.5_f32).to_bits(), 0.5_f64.to_bits());
        assert!(Float::is_nan(f64::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0));
        assert!(same(<f64 as Float>::FRAC_PI_2 * 2.0, <f64 as Float>::PI));
        assert!(same(<f32 as Float>::MAX, f32::MAX));
        assert!(same(<f64 as Float>::MIN_POSITIVE, f64::MIN_POSITIVE));
        assert!(same(<f64 as Float>::EPSILON, f64::EPSILON));
        assert!(same(<f32 as Float>::ZERO + <f32 as Float>::ONE, 1.0));
        assert!(same(Float::min(1.0_f64, 2.0), 1.0));
        assert!(same(Float::max(1.0_f32, 2.0), 2.0));
        assert!(Float::abs(<f64 as Float>::LN_10 * <f64 as Float>::LOG10_E - 1.0) < 1e-15);
    }

    /// The f32 constants are the f64 constants rounded to nearest.
    #[test]
    fn f32_constants_round_the_f64_constants() {
        let pairs = [
            (
                <f32 as Float>::AIRY_FIRST_ZERO,
                <f64 as Float>::AIRY_FIRST_ZERO,
            ),
            (
                <f32 as Float>::JY_PER_FLAMBDA_A2,
                <f64 as Float>::JY_PER_FLAMBDA_A2,
            ),
        ];
        for (a, b) in pairs {
            let ulp = f64::from(f32::EPSILON) * b;
            assert!(Float::abs(f64::from(a) - b) <= ulp / 2.0, "{a} {b}");
        }
        // 1e13 / 299792458 and j_{1,1} / pi to the digits of f64.
        assert!(Float::abs(<f64 as Float>::JY_PER_FLAMBDA_A2 * 299_792_458.0 - 1e13) < 4e-3);
        let j11 = <f64 as Float>::AIRY_FIRST_ZERO * core::f64::consts::PI;
        assert!(Float::abs(j11 - 3.831_705_970_207_512) < 1e-15);
    }
}
