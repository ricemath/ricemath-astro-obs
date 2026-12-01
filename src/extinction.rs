//! Atmospheric extinction: Bouguer's law in magnitudes, the transmission, the conversion
//! between the extinction coefficient and the optical depth, and the Langley (Bouguer) line fit
//! of magnitudes against the airmass.
//!
//! Status: planned. Row `EXTINCTION` writes this module and its test file `tests/extinction.rs`,
//! and sets `status: implemented` in `spec/extinction.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn observed_magnitude<T: Float>(magnitude: T, coefficient: T, airmass: T) -> Result<T, Error>
//! pub fn extra_atmospheric_magnitude<T: Float>(magnitude: T, coefficient: T, airmass: T) -> Result<T, Error>
//! pub fn transmission<T: Float>(optical_depth: T, airmass: T) -> Result<T, Error>
//! pub fn extinction_from_optical_depth<T: Float>(optical_depth: T) -> Result<T, Error>
//! pub fn optical_depth_from_extinction<T: Float>(coefficient: T) -> Result<T, Error>
//! pub fn langley_fit<T: Float>(airmass: &[T], magnitude: &[T]) -> Result<LineFit<T>, Error>
//! ```
//!
//! `LineFit` is `crate::LineFit` (seed, `src/types.rs`). Fixture rows:
//! `tests/fixtures/values.tsv` and `values_f32.tsv`; `langley_fit` has the variants `slope`
//! and `intercept`, and its arguments `a1 ..` are the airmass values followed by the same
//! number of magnitudes (the test closure splits the argument list in half).
//!
//! Inputs, checked first in the order of the arguments: `magnitude`, `coefficient` finite;
//! `airmass` (scalar) finite and at least 0; `optical_depth` of `transmission` finite and at
//! least 0, of `extinction_from_optical_depth` finite (any sign); `coefficient` of
//! `optical_depth_from_extinction` finite. `langley_fit`: the slices have the same length (else
//! `InvalidInput` `"magnitude"`), at least 2 points (else `InvalidInput` `"airmass"`), every
//! value finite (the first non-finite value names its slice: `"airmass"` or `"magnitude"`,
//! airmass values checked first); all airmass values equal gives `Error::NoValue`.
//!
//! Methods (`c = 0.4 ln 10 = T::from(2) / T::from(5) * T::LN_10`):
//!
//! ```text
//! observed_magnitude           m + k X
//! extra_atmospheric_magnitude  m - k X
//! transmission                 exp(-(tau X))
//! extinction_from_optical_depth  2.5 log10(e) tau      (T::from(5) * T::HALF * T::LOG10_E * tau)
//! optical_depth_from_extinction  c k
//! langley_fit: two passes (no allocation): the means mx, my; then sxx = sum (x - mx)^2,
//!   sxy = sum (x - mx)(y - my); slope = sxy / sxx; intercept = my - slope mx
//! ```
//!
//! A float64 and a float32 mirror of these methods met the bounds with a factor of 50 to spare.
//! Tolerance: `k = 32` (`langley_fit`: 64) times `eps` times the condition scale. Results
//! below the smallest normal value of the type are left out of the fixtures (`transmission`
//! of a large `tau X` underflows to 0).
