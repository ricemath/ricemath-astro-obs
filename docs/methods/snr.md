# Methods of src/snr.rs

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation. The model is the signal-to-noise ratio of the sum of the counts (in electrons) of n pixels in an exposure of t seconds. Symbols: S the source rate (electron/s, the total of the n pixels), B the sky rate and D the dark rate (electron/s for each pixel), R the read noise (electron rms for each pixel), n the number of pixels, t the exposure time (s), SNR the ratio. The starting equations: the count of electrons that arrive by chance follows a Poisson law, whose variance is the mean; the variances of independent noise sources add; the read noise adds the variance R^2 for each pixel and each read.

## signal_to_noise

- What it calculates: the signal-to-noise ratio of one exposure.
- Equation: `SNR = S t / sqrt(S t + n ((B + D) t + R^2))`.
- Steps in the code: checks the source rate >= 0, the other rates and the read noise >= 0, `pixels` and `exposure` > 0; signal = S t; noise = n ((B + D) t + R R); variance = signal + noise; `NoValue` when the variance is 0; returns signal / sqrt(variance).
- Range and errors: `InvalidInput` for a value outside the range; `NoValue` when the variance is 0 or the result is not finite.
- **Derivation**: The signal is S t. The variance of the source counts is S t (Poisson). Each pixel adds the variance (B + D) t of the sky and dark counts (Poisson) and R^2 of the read, so n pixels add n ((B + D) t + R^2). The variances add, so the noise is sqrt(S t + n ((B + D) t + R^2)) and the ratio is the quotient of the signal and the noise.

## exposure_time

- What it calculates: the exposure time that gives a wanted SNR.
- Equation: `t = (a + sqrt(a^2 + b^2)) / (2 S^2)`, a = SNR^2 (S + n (B + D)), b = 2 S SNR R sqrt(n).
- Steps in the code: checks snr, source rate > 0, the noise inputs and `pixels`; a and b as in the equation; returns (a + hypot(a, b)) / (2 S S).
- Range and errors: `InvalidInput` for a value outside the range; `NoValue` when the result is not finite.
- **Derivation**: Square SNR = S t / sqrt(S t + n ((B + D) t + R^2)) and multiply by the variance: S^2 t^2 = SNR^2 (S t + n (B + D) t + n R^2). Written as a quadratic in t: S^2 t^2 - a t - SNR^2 n R^2 = 0 with a = SNR^2 (S + n (B + D)). The roots have the product -SNR^2 n R^2 / S^2 <= 0, so exactly one root is >= 0, the larger one: t = (a + sqrt(a^2 + 4 S^2 SNR^2 n R^2)) / (2 S^2). The square root is hypot(a, b) with b = 2 S SNR R sqrt(n).

## limiting_source_rate

- What it calculates: the faintest source rate that gives a wanted SNR in a given exposure.
- Equation: `S = SNR (SNR + sqrt(SNR^2 + 4 N)) / (2 t)`, N = n ((B + D) t + R^2).
- Steps in the code: checks snr, exposure, the noise inputs and `pixels`; N; returns SNR (SNR + hypot(SNR, 2 sqrt(N))) / (2 t).
- Range and errors: `InvalidInput` for a value outside the range; `NoValue` when the result is not finite.
- **Derivation**: Square the SNR equation and multiply by the variance: S^2 t^2 = SNR^2 (S t + N), that is t^2 S^2 - SNR^2 t S - SNR^2 N = 0. The product of the roots is -SNR^2 N / t^2 <= 0, so the larger root is the only one >= 0: S = (SNR^2 t + sqrt(SNR^4 t^2 + 4 t^2 SNR^2 N)) / (2 t^2) = SNR (SNR + sqrt(SNR^2 + 4 N)) / (2 t).

## signal_to_noise_ccd

- What it calculates: the SNR with the noise of the sky estimate and of the digitization added.
- Equation: `SNR = S t / sqrt(S t + n' ((B + D) t + R'^2))`, n' = n (1 + n / n_B), R' = hypot(R, G).
- Steps in the code: checks all the inputs (the digitization noise >= 0, `pixels`, `sky_pixels` and `exposure` > 0); n' = n (1 + n / n_B) and R' = hypot(R, G), each checked finite; calls signal_to_noise with n' as the pixel count and R' as the read noise.
- Range and errors: as signal_to_noise, with the extra checks; `NoValue` when n' or R' is not finite or the variance is 0.
- **Derivation**: G (the digitization noise, electron rms for each pixel) is another independent source, so its variance adds to that of the read: R^2 + G^2 = R'^2. The sky level that is subtracted from each of the n pixels is the mean of n_B sky pixels. Each pixel has the variance sigma^2 = (B + D) t + R^2 + G^2 (the source apart). The estimate has the variance sigma^2 / n_B, and it is the same estimate in all n pixels, so the n subtractions add n^2 sigma^2 / n_B, not n sigma^2 / n_B. The total noise variance from the background is n sigma^2 + n^2 sigma^2 / n_B = n (1 + n / n_B) sigma^2. The assumption is that the sky pixels have the same sigma^2 as the pixels of the source.

## exposure_time_ccd

- What it calculates: the exposure time for a wanted SNR with the noise of the sky estimate and the digitization.
- Equation: the equation of exposure_time with n' in place of n and R' in place of R.
- Steps in the code: checks the inputs; n' and R' as in signal_to_noise_ccd; calls exposure_time.
- Range and errors: as exposure_time with the extra checks.
- **Derivation**: The SNR of signal_to_noise_ccd has the form of the SNR of signal_to_noise with n', R'. The derivation of exposure_time uses only that form, so the solution is the same with n', R'.

## limiting_source_rate_ccd

- What it calculates: the limiting source rate with the noise of the sky estimate and the digitization.
- Equation: the equation of limiting_source_rate with n' in place of n and R' in place of R.
- Steps in the code: checks the inputs; n' and R'; calls limiting_source_rate.
- Range and errors: as limiting_source_rate with the extra checks.
- **Derivation**: As for exposure_time_ccd: the form of the SNR is that of signal_to_noise with n', R', and the derivation of limiting_source_rate uses only that form.
