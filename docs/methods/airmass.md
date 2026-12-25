# Methods of src/airmass.rs

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source.

## airmass_plane_parallel

- What it calculates: the airmass of a flat atmosphere at the zenith distance z (radians).
- Equation: `X = 1 / cos z`, X dimensionless, z in radians.
- Steps in the code: checks that `zenith` is finite and in [0, pi/2) with `check_half_open`; returns `1 / cos(zenith)` through `value`, which refuses a result that is not finite.
- Range and errors: `zenith` in [0, pi/2); the horizon is excluded. `InvalidInput` for `zenith`; `NoValue` when the result is above the largest value of the type.
- **Definition**: The airmass is the length of the path through the atmosphere divided by the length of the vertical path. In a flat layer of thickness h the slanted path at the zenith distance z is h / cos z (the right triangle with the vertical side h), the vertical path is h, so X = 1 / cos z.

## airmass_spherical

- What it calculates: the airmass of a homogeneous spherical shell at the zenith distance z, for the ratio r = R / H of the planet radius R to the shell height H.
- Equation: `X = sqrt((r cos z)^2 + 2 r + 1) - r cos z = (2 r + 1) / (sqrt((r cos z)^2 + 2 r + 1) + r cos z)`, dimensionless.
- Steps in the code: checks `zenith` in [0, pi/2] and `radius_ratio` (finite, > 0, <= MAX/4); computes c = cos z, rc = r c, top = 2 r + 1, root = hypot(rc, sqrt(top)); when c >= 0 returns top / (root + rc), otherwise root - rc; `value` refuses a result that is not finite.
- Range and errors: zenith in [0, pi/2], radius_ratio in (0, MAX/4]. `InvalidInput` for `zenith` or `radius_ratio`; `NoValue` when the result is not finite. The quotient form avoids the subtraction of two close numbers for c >= 0.
- **Derivation**: Take lengths in units of H. The observer is at the distance r from the centre and the top of the shell at r + 1. A point on the ray at the path length s has the position r u + s d (u the local vertical, d the ray direction, u . d = cos z), so its squared distance from the centre is r^2 + s^2 + 2 r s cos z. The ray leaves the shell where this equals (r + 1)^2, that is s^2 + 2 r c s - (2 r + 1) = 0 with c = cos z. The positive root is s = -r c + sqrt(r^2 c^2 + 2 r + 1). The vertical path (z = 0, c = 1) is s = 1, so X = s. Multiplying and dividing by sqrt(r^2 c^2 + 2 r + 1) + r c gives (2 r + 1) / (sqrt(r^2 c^2 + 2 r + 1) + r c), the form the code uses for c >= 0.

## airmass_young_irvine

- What it calculates: an interpolative (fitted) airmass formula of the air mass literature.
- Equation: `X = s (1 - 0.0012 (s^2 - 1))`, s = sec z.
- Steps in the code: computes s = 1 / cos z and s2 = s s; returns s (1 - 0.0012 (s2 - 1)) with 0.0012 built as the exact decimal 12 / 10000.
- Range and errors: `zenith` finite and in [0, 80 degrees]; `InvalidInput` outside; `NoValue` when the result is not finite.
- **Source**: the formula is published in the article named in the first work; the equation was read in the section "Interpolative formulas" of the Wikipedia article "Air mass (astronomy)", through the text that asked for this function (read: via). The coefficients are fitted values and cannot be derived. The original paper was not read.

## airmass_hardie

- What it calculates: an interpolative (fitted) airmass formula of the air mass literature.
- Equation: `X = s - 0.0018167 t - 0.002875 t^2 - 0.0008083 t^3`, s = sec z, t = s - 1.
- Steps in the code: computes s = 1 / cos z and t = s - 1; subtracts the three terms with exact decimal coefficients.
- Range and errors: `zenith` finite and in [0, 85 degrees]; `InvalidInput` outside; `NoValue` when the result is not finite.
- **Source**: the formula is published in the article named in the first work; the equation was read in the section "Interpolative formulas" of the Wikipedia article "Air mass (astronomy)", through the text that asked for this function (read: via). The coefficients are fitted values and cannot be derived. The original paper was not read.

## airmass_rozenberg

- What it calculates: an interpolative (fitted) airmass formula of the air mass literature.
- Equation: `X = 1 / (cos z + 0.025 exp(-11 cos z))`.
- Steps in the code: computes c = cos z; returns 1 / (c + 0.025 exp(-11 c)); at the horizon the value is 40.
- Range and errors: `zenith` finite and in [0, pi/2]; `InvalidInput` outside; `NoValue` when the result is not finite.
- **Source**: the formula is published in the article named in the first work; the equation was read in the section "Interpolative formulas" of the Wikipedia article "Air mass (astronomy)", through the text that asked for this function (read: via). The coefficients are fitted values and cannot be derived. The original paper was not read.

## airmass_kasten_young

- What it calculates: an interpolative (fitted) airmass formula of the air mass literature.
- Equation: `X = 1 / (cos z + 0.50572 (96.07995 - z_deg)^-1.6364)`, z_deg in degrees.
- Steps in the code: computes c = cos z and z_deg = z 180 / pi; the power is exp(-1.6364 ln(96.07995 - z_deg)); returns 1 / (c + 0.50572 power); about 38 at the horizon.
- Range and errors: `zenith` finite and in [0, pi/2]; `InvalidInput` outside; `NoValue` when the result is not finite.
- **Source**: the formula is published in the article named in the first work; the equation was read in the section "Interpolative formulas" of the Wikipedia article "Air mass (astronomy)", through the text that asked for this function (read: via). The coefficients are fitted values and cannot be derived. The original paper was not read.

## airmass_young

- What it calculates: an interpolative (fitted) airmass formula of the air mass literature.
- Equation: `X = (1.002432 c^2 + 0.148386 c + 0.0096467) / (c^3 + 0.149864 c^2 + 0.0102963 c + 0.000303978)`, c = cos z.
- Steps in the code: computes c, c^2, c^3; evaluates the numerator and the denominator with exact decimal coefficients and divides; about 32 at the horizon.
- Range and errors: `zenith` finite and in [0, pi/2]; `InvalidInput` outside; `NoValue` when the result is not finite.
- **Source**: the formula is published in the article named in the first work; the equation was read in the section "Interpolative formulas" of the Wikipedia article "Air mass (astronomy)", through the text that asked for this function (read: via). The coefficients are fitted values and cannot be derived. The original paper was not read.

## airmass_pickering

- What it calculates: an interpolative (fitted) airmass formula of the air mass literature.
- Equation: `X = 1 / sin(h + 244 / (165 + 47 h^1.1))`, h = 90 - z_deg, the sine argument in degrees.
- Steps in the code: computes z_deg = z 180 / pi and h = max(90 - z_deg, 0); h^1.1 is exp(1.1 ln h); the argument is converted to radians; returns 1 / sin(argument); about 38.8 at the horizon.
- Range and errors: `zenith` finite and in [0, pi/2]; `InvalidInput` outside; `NoValue` when the result is not finite.
- **Source**: the formula is published in the article named in the first work; the equation was read in the section "Interpolative formulas" of the Wikipedia article "Air mass (astronomy)", through the text that asked for this function (read: via). The coefficients are fitted values and cannot be derived. The original paper was not read.
