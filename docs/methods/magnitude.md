# Methods of src/magnitude.rs

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source.

## magnitude_from_flux_ratio

- What it calculates: the magnitude difference m1 - m2 from the flux ratio F1 / F2.
- Equation: `dm = -2.5 log10(ratio)`.
- Steps in the code: checks `ratio` > 0; returns -(5 (1/2) log10 ratio).
- Range and errors: the input is finite (a ratio, distance or area also > 0); `InvalidInput` otherwise; `NoValue` when the result is not finite.
- **Definition**: this is the definition of the magnitude scale (Pogson ratio): a flux ratio of 100 is 5 magnitudes.

## flux_ratio_from_magnitude

- What it calculates: the flux ratio F1 / F2 from the magnitude difference.
- Equation: `ratio = 10^(-0.4 dm)`.
- Steps in the code: checks `magnitude_difference` finite; returns exp(-((2/5) ln 10 dm)).
- Range and errors: the input is finite (a ratio, distance or area also > 0); `InvalidInput` otherwise; `NoValue` when the result is not finite.
- **Definition**: the inverse of the magnitude scale definition.

## magnitude_sum

- What it calculates: the magnitude of two unresolved sources.
- Equation: `m = m_lo - 2.5 log10(1 + 10^(-0.4 |m1 - m2|))`, m_lo = min(m1, m2).
- Steps in the code: checks both finite; lo = min, d = |m1 - m2|; returns lo - 2.5 log10(e) ln_1p(exp(-0.4 ln10 d)).
- Range and errors: the input is finite (a ratio, distance or area also > 0); `InvalidInput` otherwise; `NoValue` when the result is not finite.
- **Derivation**: Fluxes add: F = F1 + F2. With m = -2.5 log10 F + const, m = m_lo - 2.5 log10(1 + F_hi / F_lo) and F_hi / F_lo = 10^(-0.4 d). Writing log10(1 + x) = log10(e) ln(1 + x) allows `ln_1p`, which is exact for small x.

## distance_modulus

- What it calculates: m - M from the distance in parsec.
- Equation: `m - M = 5 log10(d / pc) - 5`.
- Steps in the code: checks `distance_pc` > 0; returns 5 log10 d - 5.
- Range and errors: the input is finite (a ratio, distance or area also > 0); `InvalidInput` otherwise; `NoValue` when the result is not finite.
- **Derivation**: The absolute magnitude M is the magnitude at 10 pc. The flux falls as 1 / d^2, so F(10 pc) / F(d) = (d / 10)^2 and m - M = -2.5 log10(F(d) / F(10 pc)) = 2.5 log10((d / 10)^2) = 5 log10(d) - 5.

## distance_from_modulus

- What it calculates: the distance in parsec from m - M.
- Equation: `d = 10 10^(0.2 (m - M))` pc.
- Steps in the code: checks `modulus` finite; returns 10 exp((2/5) ln10 (1/2) mu).
- Range and errors: the input is finite (a ratio, distance or area also > 0); `InvalidInput` otherwise; `NoValue` when the result is not finite.
- **Derivation**: Solve mu = 5 log10(d) - 5 for d.

## absolute_magnitude

- What it calculates: the absolute magnitude from the apparent one and the distance.
- Equation: `M = m - (5 log10 d - 5)`.
- Steps in the code: checks both inputs; returns m minus the modulus.
- Range and errors: the input is finite (a ratio, distance or area also > 0); `InvalidInput` otherwise; `NoValue` when the result is not finite.
- **Derivation**: see distance_modulus: M = m - (m - M).

## magnitude_per_pixel

- What it calculates: the magnitude in one pixel from the surface brightness in magnitude per square arcsecond and the pixel area in square arcsecond.
- Equation: `m_pix = S - 2.5 log10(A)`.
- Steps in the code: checks `surface_brightness` finite and `pixel_area` > 0; returns S - 5 (1/2) log10 A.
- Range and errors: the input is finite (a ratio, distance or area also > 0); `InvalidInput` otherwise; `NoValue` when the result is not finite.
- **Derivation**: The flux in a pixel is the surface flux times the area A; the magnitude scale gives m_pix = S - 2.5 log10(A).

## count_rate

- What it calculates: the counts for each time unit from the magnitude and the zero point (the magnitude of one count for each time unit).
- Equation: `rate = 10^(-0.4 (m - zp))`.
- Steps in the code: checks both finite; returns exp(-((2/5) ln10 (m - zp))).
- Range and errors: the input is finite (a ratio, distance or area also > 0); `InvalidInput` otherwise; `NoValue` when the result is not finite.
- **Derivation**: The zero point is defined as the magnitude that gives one count for each time unit. By the magnitude scale rate = 10^(-0.4 (m - zp)).

## magnitude_total

- What it calculates: the magnitude of a list of unresolved sources.
- Equation: `m = m_lo - 2.5 log10(1 + sum_(i != lo) 10^(-0.4 (m_i - m_lo)))`.
- Steps in the code: refuses an empty list (InvalidInput `magnitudes`), checks every value finite; finds the smallest value; sums exp(-0.4 ln10 (m - lo)) over all values except one occurrence of the smallest; returns lo - 2.5 log10(e) ln_1p(sum).
- Range and errors: `magnitudes` not empty and finite.
- **Derivation**: As magnitude_sum: the fluxes add, and the brightest flux is factored out.


## magnitude_total_u

- What it calculates: the total magnitude and its first-order standard deviation for independent measured source magnitudes.
- Equation: `dm_total/dm_i = F_i / sum_j F_j`; `s_total = sqrt(sum_i ((F_i / sum_j F_j) s_i)^2)`.
- Steps in the code: copies nominal values to the caller workspace and calls `magnitude_total`; scales fluxes by the brightest source and combines weighted standard deviations with `hypot`.
- Range and errors: nonempty measured magnitudes and a workspace of the same length; the plain function validates nominal values.
- **Derivation**: With `F_i = exp(-c m_i)` and `m_total = -ln(sum_i F_i)/c`, differentiation cancels `c` and gives the flux fraction. Independent variances add.

## surface_brightness

- What it calculates: the surface brightness in magnitude per square arcsecond from the magnitude in a pixel and the pixel area.
- Equation: `S = m + 2.5 log10(A)`.
- Steps in the code: checks `magnitude` finite and `pixel_area` > 0; returns m + 5 (1/2) log10 A.
- Range and errors: the input is finite (a ratio, distance or area also > 0); `InvalidInput` otherwise; `NoValue` when the result is not finite.
- **Derivation**: the inverse of magnitude_per_pixel.

## apparent_magnitude

- What it calculates: the apparent magnitude from the absolute one and the distance.
- Equation: `m = M + 5 log10 d - 5`.
- Steps in the code: checks `absolute`; returns absolute + distance_modulus(d).
- Range and errors: the input is finite (a ratio, distance or area also > 0); `InvalidInput` otherwise; `NoValue` when the result is not finite.
- **Derivation**: see distance_modulus: m = M + (m - M).

## magnitude_error_from_snr

- What it calculates: the standard error of a magnitude from the signal-to-noise ratio.
- Equation: `sigma_m = 2.5 log10(e) / SNR`.
- Steps in the code: checks `snr` > 0; returns 5 (1/2) log10(e) / snr.
- Range and errors: the input is finite (a ratio, distance or area also > 0); `InvalidInput` otherwise; `NoValue` when the result is not finite.
- **Derivation**: m = -2.5 log10 F, so dm/dF = -2.5 / (F ln 10) = -2.5 log10(e) / F. First-order propagation gives sigma_m = 2.5 log10(e) sigma_F / F = 2.5 log10(e) / SNR.
