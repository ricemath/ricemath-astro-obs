# Methods of src/ozone.rs

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source.

## ozone_column_from_dobson

- What it calculates: the ozone column in molecules for each square centimetre from Dobson units.
- Equation: `N = D 1e-5 m 101325 Pa / (k_B 273.15 K)` per m^2, in cm^-2: `N = D 101325 1e22 / (1380649 27315)`, about 2.687e16 D.
- Steps in the code: checks `dobson` >= 0; `dobson_unit` builds 1e22 by 22 products of 10, the pressure 20265 5, k_B as 138 10000 + 649 (in 1e-29 J/K units) and 27315; returns D times the unit.
- Range and errors: `dobson`, `cross_section`, `optical_depth` >= 0; `InvalidInput` otherwise; `NoValue` when the result is not finite.
- **Definition**: one Dobson unit is a layer of pure gas 0.01 mm thick at 273.15 K and 101325 Pa. The ideal gas law gives the molecules for each area: n = P h / (k_B T) with h = 1e-5 m, k_B = 1.380649e-23 J/K (exact by the SI definition), and 1 m^2 = 1e4 cm^2 gives 2.687e16 cm^-2.

## ozone_optical_depth

- What it calculates: the optical depth of ozone from the cross section (cm^2) and the column in Dobson units.
- Equation: `tau = sigma N`.
- Steps in the code: checks both >= 0; returns sigma (D unit).
- Range and errors: `dobson`, `cross_section`, `optical_depth` >= 0; `InvalidInput` otherwise; `NoValue` when the result is not finite.
- **Definition**: the law of Bouguer for one absorber: the optical depth is the cross section times the column number density.

## ozone_cross_section_interpolated

- What it calculates: the cross section at a wavelength from a table, with a straight line between two table points.
- Equation: `sigma = s0 + (s1 - s0) (w - x0) / (x1 - x0)`.
- Steps in the code: needs at least 2 wavelengths, equal lengths, strictly increasing wavelengths and non-negative cross sections (InvalidInput otherwise); walks the intervals; below the first point stops; at a table point returns that table value exactly; inside an interval returns the line value; else InvalidInput `wavelength`.
- Range and errors: wavelength inside the table (ends included); `InvalidInput` otherwise.
- **Definition**: linear interpolation between two points; the formula above is the definition of the straight line through (x0, s0) and (x1, s1).

## ozone_optical_depth_from_table

- What it calculates: the optical depth of ozone at a wavelength from a table and the column.
- Equation: `tau = sigma(w) N`.
- Steps in the code: calls ozone_cross_section_interpolated and then ozone_optical_depth.
- Range and errors: the errors of both.
- **Definition**: the composition of the two functions named in the steps.

## ozone_extinction_magnitude

- What it calculates: the dimming in magnitudes of an optical depth at an airmass.
- Equation: `A = 2.5 log10(e) tau X`.
- Steps in the code: checks `optical_depth` >= 0 and `airmass` finite and at least 1; returns 5 (1/2) log10(e) (tau X).
- Range and errors: `airmass` in [1, MAX].
- **Derivation**: T = exp(-tau X) and A = -2.5 log10 T = 2.5 log10(e) tau X.
