//! The airmass of an exponential (isothermal) spherical atmosphere without refraction: the
//! Chapman grazing-incidence integral.
//!
//! Status: planned. Row `AIRMASS-EXPONENTIAL` writes this module and its test file
//! `tests/chapman.rs`, and sets `status: implemented` in `spec/chapman.yaml`. Nothing else is
//! in this file yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn airmass_exponential<T: Float>(zenith: T, radius_ratio: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `airmass_exponential`, variant `-`.
//!
//! Inputs, checked first in this order: `zenith` finite in `[0, T::FRAC_PI_2]`
//! (`crate::error::check_closed`, name `"zenith"`); `radius_ratio` by
//! `crate::error::check_radius_ratio` (the planet radius over the scale height).
//!
//! Definition (lengths in scale heights, `r = radius_ratio`, `c = cos(zenith)`): the density
//! falls as `exp(-h)` with the height `h`; along the straight ray at the distance `s` the height
//! is `h(s) = sqrt(r^2 + s^2 + 2 r s c) - r`, and
//!
//! ```text
//! X = integral_0^inf exp(-h(s)) ds,     h(s) = s (s + 2 r c) / (sqrt(r^2 + s^2 + 2 r s c) + r)
//! ```
//!
//! (the second form of `h` does not cancel; compute the root as
//! `hypot(r + s c, s sqrt((1 - c) (1 + c)))`). `X = 1` at `zenith = 0` (return 1 there).
//!
//! Method: the exp-sinh (double-exponential) rule. With `s = exp((pi / 2) sinh(u))` and
//! `w(u) = s (pi / 2) cosh(u)`, `X = integral_-inf^inf exp(-h(s)) w(u) du`, summed by the
//! trapezoid rule with the step `h0 = 1/2` over `u = k h0` (`k` from 0 upwards and downwards
//! until a term is below `1e-20` of the sum), then halved up to 8 times, each level adding
//! only the new odd points; stop when two levels agree to `4 eps` of the sum. A float64 mirror
//! of this method met the f64 fixture bound with a factor of 30 to spare (the largest error was
//! 3.4 eps). Loops have fixed limits (no unbounded loop); an exhausted limit gives the last
//! level. `NoValue` only when the result is not finite.
//!
//! Tolerance: `k = 128` times `eps` times the condition scale (a quadrature, not a closed
//! form). Hard cases in the fixtures: `zenith = pi/2` with `r` up to `1e6` (`X` near
//! `sqrt(pi r / 2)`), `r = 0.01` (a thick atmosphere), the f32 `T::FRAC_PI_2` above pi/2.
