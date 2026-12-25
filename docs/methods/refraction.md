# Methods of src/refraction.rs

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation. The starting equation is Snell's law of refraction, n sin(z_a) = sin(z_t) (the index of the air at the observer n, the apparent zenith distance z_a, the true zenith distance z_t of the ray outside the air). For a plane-parallel atmosphere the angle of the ray to the normal changes only at the boundaries of the layers, so the law holds for the whole stack with the index of the layer at the observer. The refraction is R = z_t - z_a. Angles in radians.

## refraction_from_apparent

- What it calculates: the refraction R from the apparent zenith distance and the index at the observer.
- Equation: `R = asin( s (n - 1)(n + 1) / (n c + sqrt((1 - n s)(1 + n s))) )`, s = sin(z_a), c = cos(z_a).
- Steps in the code: checks the zenith in [0, pi/2] and the index >= 1; computes s and c; returns 0 when s <= 0 or n <= 1; `NoValue` when n s > 1 (no ray); numerator s (n - 1)(n + 1), denominator n c + sqrt((1 - n s)(1 + n s)); returns asin(numerator / denominator).
- Range and errors: `InvalidInput` for a zenith outside [0, pi/2] or an index below 1; `NoValue` when n sin(z_a) > 1.
- **Derivation**: sin(z_t) = n s by Snell's law, so cos(z_t) = sqrt(1 - n^2 s^2). Then sin(R) = sin(z_t - z_a) = sin(z_t) c - cos(z_t) s = s (n c - sqrt(1 - n^2 s^2)). Multiply and divide by (n c + sqrt(1 - n^2 s^2)): the numerator becomes s (n^2 c^2 - 1 + n^2 s^2) = s (n^2 - 1), because c^2 + s^2 = 1. So sin(R) = s (n - 1)(n + 1) / (n c + sqrt(1 - n^2 s^2)), and 1 - n^2 s^2 = (1 - n s)(1 + n s). This form has no cancellation of two close numbers when n is near 1.

## refraction_from_true

- What it calculates: the refraction R from the true zenith distance and the index at the observer.
- Equation: `R = asin( v (n - 1)(n + 1) / (sqrt(n^2 - s^2) + c) )`, s = sin(z_t), c = cos(z_t), v = s / n.
- Steps in the code: checks the zenith and the index; returns 0 when s <= 0 or n <= 1; v = s / n; numerator v (n - 1)(n + 1); the root is sqrt((n - 1)(n + 1) + c^2) for n < 2 and n sqrt((1 - v)(1 + v)) otherwise (no n^2, which could overflow); returns asin(numerator / (root + c)).
- Range and errors: `InvalidInput` for a zenith outside [0, pi/2] or an index below 1. There is no ray error: sin(z_a) = s / n <= 1.
- **Derivation**: Snell's law gives sin(z_a) = v = s / n and cos(z_a) = sqrt(1 - v^2). Then sin(R) = sin(z_t - z_a) = s cos(z_a) - c v = v (n sqrt(1 - v^2) - c), since s = n v. Multiply and divide by (n sqrt(1 - v^2) + c): the numerator is v (n^2 (1 - v^2) - c^2) = v (n^2 - s^2 - c^2) = v (n^2 - 1). With n sqrt(1 - v^2) = sqrt(n^2 - s^2) = sqrt((n - 1)(n + 1) + c^2) the two root forms of the code follow.

## differential_refraction

- What it calculates: the difference of the apparent zenith distances of one true direction seen through two indices, d = z_a(n1) - z_a(n2).
- Equation: `d = asin( s ((n2 - n1) / (n1 n2)) (v1 + v2) / (v1 sqrt(1 - v2^2) + v2 sqrt(1 - v1^2)) )`, s = sin(z_t), v1 = s / n1, v2 = s / n2.
- Steps in the code: checks the zenith and both indices; returns 0 when s <= 0 or the two indices are equal; v1, v2; numerator s ((n2 - n1) / (n1 n2)) (v1 + v2); denominator v1 sqrt((1 - v2)(1 + v2)) + v2 sqrt((1 - v1)(1 + v1)); returns asin of the quotient.
- Range and errors: `InvalidInput` for a zenith outside [0, pi/2] or an index below 1. d is positive when n2 > n1.
- **Derivation**: By Snell's law sin(z_a(n_i)) = v_i. So d = asin(v1) - asin(v2) and sin(d) = v1 sqrt(1 - v2^2) - v2 sqrt(1 - v1^2). Multiply and divide by the sum of the two terms: the numerator is v1^2 (1 - v2^2) - v2^2 (1 - v1^2) = v1^2 - v2^2 = (v1 - v2)(v1 + v2). And v1 - v2 = s (1 / n1 - 1 / n2) = s (n2 - n1) / (n1 n2).

## refraction_tan_series

- What it calculates: the two-term series of the refraction in tan(z_a) with coefficients that the caller gives.
- Equation: `R = a tan(z) + b tan(z)^3`.
- Steps in the code: checks the zenith in [0, pi/2) and `a`, `b` finite; t = tan(z); returns t (a + b t t).
- Range and errors: `InvalidInput` for a zenith outside [0, pi/2) or a coefficient that is not finite; `NoValue` when the result is not finite.
- **Definition**: the function is the odd polynomial a t + b t^3 in t = tan(z) with the coefficients of the caller. It does not choose a, b. No claim is made that a particular pair of coefficients is the refraction of the real air; the caller takes the coefficients from a source of the caller.

## refraction_shell_from_apparent

- What it calculates: the refraction R of a homogeneous spherical shell of index n that ends at a vacuum boundary, from the apparent zenith distance of the ray at the observer.
- Equation: `R = asin(n v) - asin(v)`, v = sin(z_a) r / (r + 1), with r = radius_ratio = R_observer / H (the shell thickness H).
- Steps in the code: checks the zenith in [0, pi/2], the index >= 1 and the radius ratio; ratio = r / (r + 1); v = s ratio; returns 0 when s <= 0 or n <= 1; `NoValue` when n ratio s > 1; numerator ((n - 1) ratio) s (1 + 1 / n); denominator sqrt((1 - v)(1 + v)) + sqrt((1 - u)(1 + u)) / n with u = n ratio s; returns asin(min(numerator / denominator, 1)).
- Range and errors: `InvalidInput` for a bad zenith, index or radius ratio; `NoValue` when the sine of the ray at the top of the shell is above 1.
- **Derivation**: Let a be the radius at the observer and a + H the radius of the top of the shell. In the triangle of the centre, the observer and the point where the ray meets the top, the sine rule gives sin(theta_in) / a = sin(pi - z_a) / (a + H), so sin(theta_in) = v with v = sin(z_a) a / (a + H) = sin(z_a) r / (r + 1) for r = a / H. Snell's law at the top, into the vacuum, gives sin(theta_out) = n v. The angle at the centre is phi = z_a - theta_in (the angles of the triangle add to pi). The true zenith distance is z_t = theta_out + phi, so R = z_t - z_a = theta_out - theta_in = asin(n v) - asin(v). For the code: sin(R) = n v sqrt(1 - v^2) - v sqrt(1 - n^2 v^2) = v (n sqrt(1 - v^2) - sqrt(1 - u^2)) with u = n v; multiply and divide by (n sqrt(1 - v^2) + sqrt(1 - u^2)); the numerator is v (n^2 - 1). Divide numerator and denominator by n to get the form of the code, which does not form n^2. The `min(., 1)` guards the rounding of the quotient. In the limit r to infinity this gives the plane-parallel result of refraction_from_apparent.

## refraction_shell_from_true

- What it calculates: the refraction of the same shell from the true zenith distance.
- Equation: find the apparent zenith distance z with z + R(z) = z_t, R of refraction_shell_from_apparent; the result is z_t - z.
- Steps in the code: checks the inputs; returns 0 when z_t <= 0 or n <= 1; sets lo = 0 and hi = z_t; at most 200 times: mid = lo + (hi - lo) / 2; stops when mid is not between lo and hi; calls refraction_shell_from_apparent at mid; when it returns a value r with mid + r <= z_t the lower end moves to mid, else (also on an error) the upper end moves to mid; returns z_t - lo.
- Range and errors: as the input checks. The routine holds the rounding error of the last step; it does not change the result bits of other functions.
- Gap: the equation comes from the derivation above, but the bisection assumes that z + R(z) rises with z. This repository does not prove that, and no source was read for it, so the function stays in the gap list. The tests check that the forward and the inverse functions agree (spec/shellrefraction.yaml, route P).
