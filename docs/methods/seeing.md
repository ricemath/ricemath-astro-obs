# Methods of src/seeing.rs

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the source. Results are in radians. The three plain functions use fixed numbers in the code (116 arcsec mm, 49/50, the exponent 1/5); the `_with` forms take them from the settings (`dawes_coefficient`, `seeing_fried_factor`, `seeing_wavelength_exponent`).

## dawes_limit

- What it calculates: the empirical resolving limit of a telescope for a double star, in radians, from the aperture in millimetres.
- Equation: `theta = (116 / D) arcsec`, D in mm, then converted with pi / (180 3600).
- Steps in the code: checks `aperture` finite and > 0; arcsec = 116 / aperture; returns arcsec pi / (180 3600).
- Range and errors: `InvalidInput` for an aperture that is not finite or not above 0; `NoValue` when the result is not finite.
- Source: the rule 116 / D arcsec is named in spec/seeing.yaml as the rule of Dawes (1867). That source was not read, and it has no entry in works.toml because its publication data were not checked. The coefficient 116 is an empirical number, so it cannot be derived. The function stays in the gap list.

## seeing_fwhm_fried

- What it calculates: the full width at half maximum of the long-exposure image of a star through turbulent air, in radians, from the wavelength and the Fried parameter r0 (the same length unit for both).
- Equation: `FWHM = 0.98 lambda / r0`.
- Steps in the code: checks `wavelength` and `r0` finite and > 0; returns (49 / 50) (wavelength / r0).
- Range and errors: `InvalidInput` for a bad wavelength or r0; `NoValue` when the result is not finite.
- Source: spec/seeing.yaml names Fried (1966), the paper that is in works.toml as fried1966, for the factor 0.98 lambda / r0. The publication data of that paper were checked in the Crossref register on 2026-12-25. The paper was not read here (`read: none`), so the locator is `missing` and no equation or page is named. The function stays in the gap list.

## seeing_fwhm_power

- What it calculates: the seeing FWHM at one wavelength from the FWHM at a reference wavelength, in the unit of `fwhm_ref` (radians when that is radians).
- Equation: `FWHM = FWHM_ref (lambda / lambda_ref)^(-1/5)`.
- Steps in the code: checks the three inputs finite and > 0; exponent = -ln(lambda / lambda_ref) / 5; returns fwhm_ref exp(exponent). The plain function has the exponent -1/5 fixed in the code; `seeing_fwhm_power_with` takes it from the setting `seeing_wavelength_exponent` (default -1/5).
- Range and errors: `InvalidInput` for an input that is not finite or not above 0; `NoValue` when the result is not finite.
- Source: spec/seeing.yaml names the scaling of the seeing with the wavelength for Kolmogorov turbulence (exponent -1/5, a textbook form; Roddier 1981) and says that the source text was not read. Roddier 1981 has no entry in works.toml because its publication data were not checked. The step from FWHM proportional to lambda / r0 to the exponent -1/5 needs r0 proportional to lambda^(6/5), which is a published result of the theory of turbulence; it is not derived here, so the function stays in the gap list.
