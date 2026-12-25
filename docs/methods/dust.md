# Methods of src/dust.rs

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source.

## dust_extinction_ratio

- What it calculates: A(lambda) / A(V) for a chosen dust curve at a wavelength in micron.
- Equation: CCM: `a(x) + b(x) / R_V` with x = 1 / lambda; Calzetti: `(scale poly(1 / lambda) + R_V) / R_V` with a red and a blue polynomial joined at `lambda_join`; UV: `1 + (c1 + c2 x + c3 D(x) + c4 F(x)) / R_V`.
- Steps in the code: checks `wavelength_um` > 0 and `r_v` > 0; picks the curve; CCM: x outside 0.3 to 10 is refused, x < 1.1 uses a power law, 1.1 to 3.3 a polynomial in x - 1.82, 3.3 to 8 a polynomial with a quadratic part above 5.9, above 8 a far-UV polynomial; Calzetti refuses a wavelength outside the curve limits; UV refuses x outside [3.3, 8.4).
- Range and errors: `InvalidInput` for `wavelength_um` or `r_v`, or a wavelength outside the curve; `NoValue` when the result is not finite.
- **Source**: no source text was read for the coefficients; the entry stays in the gap list.

## dust_extinction_coefficient

- What it calculates: k(lambda) = A(lambda) / E(B-V), in magnitudes.
- Equation: `k = R_V A(lambda) / A(V)`.
- Steps in the code: calls dust_extinction_ratio and multiplies by `r_v`; `value` refuses a result that is not finite.
- Range and errors: as dust_extinction_ratio.
- **Definition**: R_V is defined as A(V) / E(B-V), so A(lambda) / E(B-V) = (A(V) / E(B-V)) (A(lambda) / A(V)) = R_V A(lambda) / A(V).

## dust_extinction_magnitude

- What it calculates: the extinction A(lambda) in magnitudes for a colour excess E(B-V).
- Equation: `A = k(lambda) E(B-V)`.
- Steps in the code: calls dust_extinction_coefficient and multiplies by `colour_excess` (any finite number).
- Range and errors: as dust_extinction_ratio, and `colour_excess` finite.
- **Definition**: k(lambda) is defined as A(lambda) / E(B-V), so A = k E(B-V).

## flux_corrected_for_extinction

- What it calculates: the flux before the dust, from the observed flux and the extinction in magnitudes.
- Equation: `F_true = F_obs 10^(0.4 A)`.
- Steps in the code: checks both inputs are finite; returns flux times libm::pow(10, 0.4 A) with 0.4 as 2/5.
- Range and errors: `flux` and `extinction_magnitude` finite; `NoValue` when the result is not finite.
- **Derivation**: A magnitude change A means m_obs - m_true = A. The magnitude scale is m1 - m2 = -2.5 log10(F1 / F2), so F_obs / F_true = 10^(-0.4 A) and F_true = F_obs 10^(0.4 A).

## colour_excess_from_line_ratio

- What it calculates: E(B-V) from an observed and an intrinsic ratio of two lines and the k of both lines.
- Equation: `E(B-V) = 2.5 log10(R_obs / R_int) / (k_den - k_num)`.
- Steps in the code: checks the ratios > 0 and the k values finite; refuses k_num = k_den with NoValue; returns 2.5 log10(R_obs / R_int) / (k_den - k_num).
- Range and errors: ratios > 0, k finite, k_num != k_den.
- **Derivation**: Each line has the flux F = F_int 10^(-0.4 k E) (from the extinction A = k E and the magnitude scale). The ratio of the numerator line to the denominator line is R_obs = R_int 10^(-0.4 (k_num - k_den) E). Take log10: log10(R_obs / R_int) = 0.4 (k_den - k_num) E, so E = 2.5 log10(R_obs / R_int) / (k_den - k_num).

## stellar_colour_excess

- What it calculates: the stellar colour excess from the nebular one.
- Equation: `E_star = E_neb f` with f = `stellar_to_nebular`.
- Steps in the code: checks `nebular_colour_excess` finite and `stellar_to_nebular` > 0; returns the product.
- Range and errors: as the checks; `NoValue` when the product is not finite.
- **Definition**: the factor f is defined here as the ratio of the stellar to the nebular colour excess; the product is that definition.
