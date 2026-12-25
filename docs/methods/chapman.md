# Methods of src/chapman.rs

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source.

## airmass_exponential

What it calculates: the airmass of an isothermal spherical atmosphere whose density falls as exp(-h) (h in scale heights), at the zenith distance z, for r = R / H_scale.

Equation: `X = integral_0^inf exp(-h(s)) ds`, `h(s) = sqrt(r^2 + s^2 + 2 r s c) - r = s (s + 2 r c) / (sqrt(r^2 + s^2 + 2 r s c) + r)`, c = cos z.

Steps in the code: checks `zenith` in [0, pi/2] and `radius_ratio`; returns exactly 1 when zenith <= 0; otherwise sets c = cos z and sin = sqrt((1 - c)(1 + c)) and runs the exp-sinh rule: s = exp((pi/2) sinh u), weight s (pi/2) cosh u; the trapezoid sum with step 1/2 adds terms for u = k/2 upwards and downwards until a term is at most 1e-20 of the sum (at most 8192 terms a side); the step is halved up to 8 times, each level adds only the new odd points, and the loop stops when two levels agree to 4 eps of the sum; the height uses the quotient form with root = hypot(r + s c, s sin); a term that is not finite counts as 0.

Range and errors: zenith in [0, pi/2], radius_ratio in (0, MAX/4]. `InvalidInput` for either; `NoValue` when the result is not finite. An exhausted loop limit returns the last level.

**Derivation**: The vertical column through an exponential atmosphere is the integral of exp(-h) dh from 0 to infinity, which is 1 in scale heights. The slanted column along the straight ray is the integral of the same density along the path length s, and the airmass is the ratio of the two: X = integral exp(-h(s)) ds. The geometry of the point at the path length s is the one of airmass_spherical: its distance from the centre is sqrt(r^2 + s^2 + 2 r s c), so h(s) = that distance minus r; multiplying and dividing by (distance + r) gives the quotient form, which does not cancel. The integral has no closed form for z > 0, so the code evaluates it with the double-exponential substitution s = exp((pi/2) sinh u), ds = s (pi/2) cosh u du, which maps (0, inf) to the whole line, and sums it with the trapezoid rule. At z = 0, h(s) = s and the integral is 1. The paper of Chapman (1931) was not read; the entry is a derivation, not a citation.
