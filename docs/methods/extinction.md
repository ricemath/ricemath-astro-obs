# Methods of src/extinction.rs

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source.

## observed_magnitude

- What it calculates: the magnitude seen from the ground from the magnitude above the air.
- Equation: `m = m0 + k X` (k in mag per airmass).
- Steps in the code: checks the three inputs; returns magnitude + coefficient airmass.
- Range and errors: `magnitude` and `coefficient` finite; `airmass` finite and in [0, MAX]; `InvalidInput` otherwise; `NoValue` when the result is not finite.
- **Definition**: the Bouguer extinction law in magnitudes: the extinction of the air is k magnitudes for each airmass, so the observed magnitude is the one above the air plus k X.

## extra_atmospheric_magnitude

- What it calculates: the magnitude above the air from the one measured on the ground.
- Equation: `m0 = m - k X`.
- Steps in the code: checks the three inputs; returns magnitude - coefficient airmass.
- Range and errors: `magnitude` and `coefficient` finite; `airmass` finite and in [0, MAX]; `InvalidInput` otherwise; `NoValue` when the result is not finite.
- **Definition**: the inverse of observed_magnitude: solve m = m0 + k X for m0.

## transmission

- What it calculates: the fraction of light that gets through the air.
- Equation: `T = exp(-tau X)`.
- Steps in the code: checks `optical_depth` in [0, MAX] and the airmass; returns exp(-(tau X)).
- Range and errors: `optical_depth` >= 0, `airmass` in [0, MAX]; `NoValue` when the result is not finite.
- **Definition**: the law of Bouguer (Beer-Lambert): the light falls by the factor exp(-tau) for each unit of optical depth along the path, and the optical depth along the path is tau X.

## extinction_from_optical_depth

- What it calculates: the extinction in magnitudes for each airmass from the optical depth for each airmass.
- Equation: `k = 2.5 log10(e) tau`.
- Steps in the code: checks `optical_depth` finite; returns 5 (1/2) log10(e) tau.
- Range and errors: `optical_depth` finite.
- **Derivation**: With T = exp(-tau X) and the magnitude scale, the extinction is -2.5 log10(T) = 2.5 log10(e) tau X, so k = 2.5 log10(e) tau.

## optical_depth_from_extinction

- What it calculates: the optical depth for each airmass from the extinction in magnitudes for each airmass.
- Equation: `tau = (2/5) ln(10) k`.
- Steps in the code: checks `coefficient` finite; returns (2 / 5) ln 10 coefficient.
- Range and errors: `coefficient` finite.
- **Derivation**: Solve k = 2.5 log10(e) tau for tau: tau = k ln(10) / 2.5 = (2/5) ln(10) k.

## langley_fit

- What it calculates: the line m = m0 + k X through the measured magnitudes of one star at several airmasses (slope k, intercept m0).
- Equation: `slope = Sxy / Sxx`, `intercept = mean(m) - slope mean(X)`, with Sxx = sum (X - mean X)^2 and Sxy = sum (X - mean X)(m - mean m).
- Steps in the code: checks equal lengths (InvalidInput `magnitude`), at least 2 points (InvalidInput `airmass`), all values finite; one pass sums X, m and the count and notes whether any airmass differs from the first; a second pass sums the centred products; Sxx <= 0 gives NoValue; slope and intercept pass through `value`.
- Range and errors: `InvalidInput` for a length or a count or a value that is not finite; `NoValue` when all airmasses are equal or the result is not finite.
- **Derivation**: Minimise S(a, b) = sum (m_i - a - b X_i)^2. Setting dS/da = 0 gives a = mean(m) - b mean(X). Setting dS/db = 0 and inserting a gives b sum (X_i - mean X)^2 = sum (X_i - mean X)(m_i - mean m), so b = Sxy / Sxx. The fit is defined when Sxx > 0.

## optical_depth_power_law

- What it calculates: the optical depth at a wavelength from the one at a reference wavelength, with the Angstrom exponent.
- Equation: `tau = tau_ref (lambda / lambda_ref)^(-alpha)`.
- Steps in the code: checks `tau_ref` >= 0, both wavelengths > 0, the exponent finite; returns tau_ref exp(-alpha ln(lambda / lambda_ref)).
- Range and errors: as the checks; `NoValue` when the result is not finite.
- **Definition**: this is the definition of the Angstrom exponent alpha: the optical depth of the haze follows a power law of the wavelength.

## angstrom_exponent

- What it calculates: the Angstrom exponent from two optical depths at two wavelengths.
- Equation: `alpha = ln(tau_1 / tau_2) / ln(lambda_2 / lambda_1)`.
- Steps in the code: checks that the four inputs are > 0; returns ln(tau_1 / tau_2) / ln(lambda_2 / lambda_1).
- Range and errors: all four inputs > 0; `NoValue` when the result is not finite (for example equal wavelengths).
- **Derivation**: From tau_1 = tau_ref (lambda_1 / lambda_ref)^-alpha and the same for 2, divide: tau_1 / tau_2 = (lambda_1 / lambda_2)^-alpha = (lambda_2 / lambda_1)^alpha. Take the logarithm and divide by ln(lambda_2 / lambda_1).

## rayleigh_optical_depth

- What it calculates: the optical depth of the air molecules at a wavelength, scaled from a reference value.
- Equation: `tau = tau_ref (P / P_ref) (lambda_ref / lambda)^4`.
- Steps in the code: checks `tau_ref` >= 0, wavelengths > 0, `pressure` >= 0, `pressure_ref` > 0; r = lambda_ref / lambda; returns tau_ref (P / P_ref) r^4 with r^4 as (r r)(r r).
- Range and errors: as the checks; `NoValue` when the result is not finite.
- **Source**: no source text was read for the two scaling laws; the entry stays in the gap list.
