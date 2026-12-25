# Methods of src/spectrum.rs

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. Speeds are in km/s, wavelengths in angstrom unless the section says otherwise, c = 299792.458 km/s. The redshift is z = lambda / lambda0 - 1 = nu0 / nu - 1, where lambda0 and nu0 are the rest values. The three velocity conventions are Radio, Optical and Relativistic (the enum `VelocityConvention`): v = c (nu0 - nu) / nu0, v = c (lambda - lambda0) / lambda0, and the velocity of the relativistic Doppler formula.

Difference to spec/spectrum.yaml: the spec says that a wavelength must be inside the range of the air index set. The code checks only that the wavelength is finite and at least 2000 angstrom; a wavelength outside `valid_min` to `valid_max` of the set is an extrapolation and gives a value. This section follows the code.

## air_refractivity

- What it calculates: the refractivity n - 1 of standard air, for a vacuum wavelength, with a set of coefficients (`AirIndexSet`).
- Equation: for a `VacuumTwoTerm` set `n - 1 = a + b1 / (c1 - s) + b2 / (c2 - s)`, s = 1 / L^2, L the vacuum wavelength in micrometre; for an `AirInversePowers` set `n - 1 = a0 + a2 s + a4 s^2`, s = 1 / L^2, L the air wavelength in micrometre.
- Steps in the code: checks the wavelength finite and >= 2000; for a two-term set evaluates the formula at the vacuum wavelength; for the other kind first finds the air wavelength with air_wavelength_from_vacuum, then evaluates the formula there; `NoValue` when the result is not finite or is below 0.
- Range and errors: `InvalidInput` for a wavelength that is not finite or is below 2000 angstrom; `NoValue` as above.
- Source: the coefficients and the equations of the sets are the ones that the constants of the code name (Shetrone et al. 2015, arXiv:1502.04080, Appendix A, Table 10, for the sets of Ciddor 1996, Peck and Reeder 1972 and Edlen 1953; Greisen et al. 2006, arXiv:astro-ph/0507293, Eq. 65, for the IUGG 1999 set). None of these texts was read (`read: none`), and they have no entry in works.toml because their publication data were not checked. The coefficients are published numbers and cannot be derived. The function stays in the gap list.

## air_wavelength_from_vacuum

- What it calculates: the wavelength in standard air from the vacuum wavelength.
- Equation: `lambda_air = lambda_vac / n`, n = 1 + (n - 1).
- Steps in the code: checks the wavelength; for a two-term set one step, lambda_vac / (1 + r) with r at the vacuum wavelength; for the other kind a fixed-point iteration x -> lambda_vac / (1 + r(x)) from x = lambda_vac, at most 20 steps, stopped when the change is <= 4 eps of the new value; `NoValue` when it does not converge in 20 steps or a step has no value.
- Range and errors: as air_refractivity.
- Source: as air_refractivity. The relation n = lambda_vac / lambda_air is the definition of the index of refraction of air as the ratio of the two wavelengths; the coefficients are not traced to a source that was read, so the function stays in the gap list.

## vacuum_wavelength_from_air

- What it calculates: the vacuum wavelength from the wavelength in standard air.
- Equation: `lambda_vac = lambda_air n`.
- Steps in the code: checks the wavelength; for an air-inverse-powers set one step, lambda_air (1 + r) with r at the air wavelength; for a two-term set a fixed-point iteration x -> lambda_air (1 + r(x)) from x = lambda_air, at most 20 steps, stop as above.
- Range and errors: as air_wavelength_from_vacuum, with `air_wavelength` for the name of the input.
- Source: as air_wavelength_from_vacuum; the function stays in the gap list.

## velocity_from_redshift

- What it calculates: the velocity of a source from its redshift, in one of the three conventions.
- Equation: Radio `v = c z / (1 + z)`; Optical `v = c z`; Relativistic `v = c ((1 + z)^2 - 1) / ((1 + z)^2 + 1)`.
- Steps in the code: checks z finite and above -1; beta by the convention (for the relativistic one, with u = 1 + z: (1 - w) / (1 + w) with w = 1 / u^2 when u > 2, else z (2 + z) / (u^2 + 1)); returns c beta.
- Range and errors: `InvalidInput` for a redshift that is not finite or is <= -1; `NoValue` when the result is not finite.
- **Derivation**: Radio: 1 + z = nu0 / nu, so (nu0 - nu) / nu0 = 1 - 1 / (1 + z) = z / (1 + z). Optical: (lambda - lambda0) / lambda0 = z. Relativistic: the starting equation is the relativistic Doppler formula nu / nu0 = sqrt((1 - beta) / (1 + beta)) for a source at the speed beta c along the line of sight. With 1 + z = nu0 / nu, (1 + z)^2 = (1 + beta) / (1 - beta), so beta = ((1 + z)^2 - 1) / ((1 + z)^2 + 1). The two forms of the code are equal: (u^2 - 1) = z (2 + z), and dividing by u^2 gives (1 - w) / (1 + w).

## redshift_from_velocity

- What it calculates: the redshift from a velocity in km/s, in one of the conventions.
- Equation: Radio `z = b / (1 - b)`; Optical `z = b`; Relativistic `z = sqrt((1 + b) / (1 - b)) - 1`, b = v / c.
- Steps in the code: checks v finite; b = v / c; Radio needs b < 1; Optical needs b > -1; Relativistic needs |b| < 1 and returns expm1((log1p(b) - log1p(-b)) / 2).
- Range and errors: `InvalidInput` for a velocity outside the limit of the convention; `NoValue` when the result is not finite.
- **Derivation**: Invert the equations of velocity_from_redshift. Radio: b = z / (1 + z) gives z = b / (1 - b). Optical: z = b. Relativistic: (1 + z)^2 = (1 + b) / (1 - b), so 1 + z = sqrt((1 + b) / (1 - b)) = exp((ln(1 + b) - ln(1 - b)) / 2); the code writes z = expm1 of that exponent, which is exact near b = 0.

## velocity_from_wavelength

- What it calculates: the velocity from an observed wavelength and the rest wavelength, in one of the conventions.
- Equation: Radio `v = c (lambda - lambda0) / lambda`; Optical `v = c (lambda - lambda0) / lambda0`; Relativistic `v = c (lambda^2 - lambda0^2) / (lambda^2 + lambda0^2)`.
- Steps in the code: checks both wavelengths finite and > 0; d = lambda - lambda0; Radio d / lambda; Optical d / lambda0; Relativistic with m = max(lambda, lambda0), a = lambda / m, b = lambda0 / m: (d / m) (a + b) / (a^2 + b^2); returns c beta.
- Range and errors: `InvalidInput` for a wavelength that is not finite or not above 0; `NoValue` when the result is not finite.
- **Derivation**: With nu proportional to 1 / lambda: Radio (nu0 - nu) / nu0 = 1 - lambda0 / lambda = (lambda - lambda0) / lambda. Optical is the definition. Relativistic: 1 + z = lambda / lambda0, so beta = ((1 + z)^2 - 1) / ((1 + z)^2 + 1) = (lambda^2 - lambda0^2) / (lambda^2 + lambda0^2). Dividing the wavelengths by m changes no ratio and keeps the numbers near 1; (lambda^2 - lambda0^2) / m^2 = (d / m) (a + b).

## line_width_km_s

- What it calculates: the width of a line in km/s from its width in wavelength units.
- Equation: `dv = c d_lambda / lambda`.
- Steps in the code: checks the width finite and >= 0 and the wavelength > 0; returns c width / wavelength.
- Range and errors: `InvalidInput` for a negative or non-finite width or a bad wavelength; `NoValue` when the result is not finite.
- **Definition**: the width in velocity is the optical-convention velocity of a displacement d_lambda from the centre wavelength: c d_lambda / lambda. It is the first-order form for a width that is small against the wavelength; the code does not use a higher order.

## line_width_intrinsic

- What it calculates: the intrinsic width of a line from the observed width and the instrumental width (the same unit and the same width measure).
- Equation: `sigma_int = sqrt(sigma_obs^2 - sigma_inst^2)`.
- Steps in the code: checks the observed width > 0, the instrumental width finite and >= 0; `NoValue` when the instrumental width is above the observed one; returns sqrt((obs - inst) (obs + inst)).
- Range and errors: as the checks; `NoValue` for inst > obs.
- **Derivation**: The assumption is a Gaussian intrinsic profile and a Gaussian instrumental profile; the observed profile is their convolution. The convolution of two Gaussians is a Gaussian whose variance is the sum of the two variances, so sigma_obs^2 = sigma_int^2 + sigma_inst^2. The same relation holds for the full width at half maximum, which is a fixed multiple of sigma. Solve for sigma_int. The form (obs - inst)(obs + inst) avoids a cancellation.

## k_correction_power_law

- What it calculates: the K-correction in magnitudes of a source whose luminosity density is a power law, L_nu proportional to nu^alpha, for the same band at rest and observed.
- Equation: `K = -2.5 (1 + alpha) log10(1 + z)`.
- Steps in the code: checks z finite and > -1 and the index finite; returns -2.5 (1 + alpha) log1p(z) log10(e).
- Range and errors: `InvalidInput` for a bad redshift or index; `NoValue` when the result is not finite.
- **Derivation**: The starting equation is the definition of the K-correction in the sense m = M + DM + K: K = -2.5 log10((1 + z) L_nu((1 + z) nu) / L_nu(nu)). For L_nu proportional to nu^alpha the ratio L_nu((1 + z) nu) / L_nu(nu) is (1 + z)^alpha, so K = -2.5 log10((1 + z)^(1 + alpha)) = -2.5 (1 + alpha) log10(1 + z). The code uses ln(1 + z) log10(e) = log10(1 + z).

## log10_nu_l_nu

- What it calculates: log10 of nu L_nu in erg/s from the flux density in jansky, the wavelength in angstrom and the luminosity distance in parsec.
- Equation: `nu L_nu = 4 pi d^2 nu f_nu`, nu = c / lambda, d in cm, f_nu in erg s^-1 cm^-2 Hz^-1.
- Steps in the code: checks the three inputs finite and > 0; pc in cm = 648000 / pi au 100 with au = 149597870700 m; log10 nu = log10(c in m/s) + 10 - log10(lambda); the sum log10(4 pi) + 2 (log10 d + log10 pc) + log10 nu + log10 f - 23.
- Range and errors: `InvalidInput` for an input that is not finite or not above 0; `NoValue` when the result is not finite.
- **Derivation**: A source of luminosity L at the luminosity distance d_L gives the flux F = L / (4 pi d_L^2) by the definition of d_L. So L = 4 pi d_L^2 F. Taking the flux as nu f_nu (nu the frequency of the wavelength given) gives nu L_nu = 4 pi d_L^2 nu f_nu. The units: 1 Jy = 1e-26 W m^-2 Hz^-1 = 1e-23 erg s^-1 cm^-2 Hz^-1 (the definition of the jansky), the parsec is 648000 / pi au (the definition of the parsec), the speed of light is the exact value 299792458 m/s, and 1 angstrom = 1e-10 m. The function does not put in any (1 + z) factor: the caller gives the luminosity distance and the wavelength that goes with the flux density.
