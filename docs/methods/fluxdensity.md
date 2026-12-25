# Methods of src/fluxdensity.rs

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source.

## ab_magnitude

- What it calculates: the AB magnitude from a flux density in jansky.
- Equation: `m_AB = 8.90 - 2.5 log10(f_nu / Jy)`.
- Steps in the code: checks `flux_density` > 0; returns 89/10 - (5/2) log10(f).
- Range and errors: `flux_density` > 0; `NoValue` when the result is not finite.
- **Source**: 8.90 is 48.60 less 2.5 log10(1e-23) = 57.50 for the jansky; the value 48.60 was not read in a source, so the entry stays in the gap list.

## flux_density_from_ab

- What it calculates: the flux density in jansky from an AB magnitude.
- Equation: `f_nu = 10^(0.4 (8.90 - m_AB))` Jy.
- Steps in the code: checks `magnitude` finite; returns exp((2/5) ln 10 (89/10 - m)).
- Range and errors: `magnitude` finite; `NoValue` when the result is not finite.
- **Source**: the inverse of ab_magnitude; it has the same open zero point.

## st_magnitude

- What it calculates: the ST magnitude from a flux density per unit wavelength (erg s^-1 cm^-2 A^-1).
- Equation: `m_ST = -2.5 log10(f_lambda) - 21.10`.
- Steps in the code: checks `flux_density` > 0; returns -((5/2) log10 f + 211/10).
- Range and errors: `flux_density` > 0; `NoValue` when the result is not finite.
- **Source**: no source was read for 21.10; the entry stays in the gap list.

## flux_density_from_st

- What it calculates: the flux density per unit wavelength from an ST magnitude.
- Equation: `f_lambda = 10^(-0.4 (m_ST + 21.10))`.
- Steps in the code: checks `magnitude` finite; forms the sum m + 21.10 once, then exp(-(((sum ln 10) 2) / 5)); one sum keeps the inverse bound at 1e-17.
- Range and errors: `magnitude` finite; `NoValue` when the result is not finite.
- **Source**: the inverse of st_magnitude; same open zero point.

## flux_nu_from_lambda

- What it calculates: the flux density in jansky from a flux density per angstrom (erg s^-1 cm^-2 A^-1) at a wavelength in angstrom.
- Equation: `f_nu = f_lambda lambda^2 C`, `C = 1e5 / 2.99792458 = 33356.4095...` (JY_PER_FLAMBDA_A2).
- Steps in the code: checks `flux_density` finite and `wavelength` > 0; returns f lambda lambda C.
- Range and errors: `wavelength` > 0, `flux_density` finite; `NoValue` when the result is not finite.
- **Derivation**: From f_nu |d nu| = f_lambda |d lambda| and nu = c / lambda, |d nu| = c d lambda / lambda^2, so f_nu = f_lambda lambda^2 / c. Convert the units: f_lambda per angstrom is f_lambda 1e8 per cm, lambda in angstrom is lambda 1e-8 cm, c = 2.99792458e10 cm/s (exact by the SI definition of the metre), and 1 Jy = 1e-23 erg s^-1 cm^-2 Hz^-1. So f_nu[Jy] = f_lambda lambda^2 1e8 1e-16 1e23 / 2.99792458e10 = f_lambda lambda^2 1e5 / 2.99792458.

## flux_lambda_from_nu

- What it calculates: the flux density per angstrom from a flux density in jansky at a wavelength in angstrom.
- Equation: `f_lambda = f_nu / (lambda^2 C)`.
- Steps in the code: checks `flux_density` finite and `wavelength` > 0; returns f / lambda / lambda / C.
- Range and errors: as flux_nu_from_lambda.
- **Derivation**: the inverse of flux_nu_from_lambda: solve f_nu = f_lambda lambda^2 C for f_lambda.
