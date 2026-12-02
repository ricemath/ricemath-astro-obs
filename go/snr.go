package astroobs

func snrNonnegative[T Float](name string, v T) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	return invalidUnless(name, v >= 0, "must be at least 0")
}

func checkSnrNoise[T Float](skyRate, darkRate, readNoise T) error {
	if err := snrNonnegative("sky_rate", skyRate); err != nil {
		return err
	}
	if err := snrNonnegative("dark_rate", darkRate); err != nil {
		return err
	}
	return snrNonnegative("read_noise", readNoise)
}

// SignalToNoise returns S*t/sqrt(S*t+n*((B+D)*t+R*R)). Rates are electrons per
// time unit (sky and dark per pixel), read noise is electrons rms per pixel,
// pixels is the aperture size, and exposure uses the rates' time unit.
// Inputs must be finite; rates and read noise must be nonnegative, pixels and
// exposure positive. It returns InvalidInputError for the first invalid input,
// or NoValueError for zero variance or a nonfinite result.
func SignalToNoise[T Float](sourceRate T, skyRate T, darkRate T, readNoise T, pixels T, exposure T) (T, error) {
	if err := snrNonnegative("source_rate", sourceRate); err != nil {
		return 0, err
	}
	if err := checkSnrNoise(skyRate, darkRate, readNoise); err != nil {
		return 0, err
	}
	if err := checkPositive("pixels", pixels); err != nil {
		return 0, err
	}
	if err := checkPositive("exposure", exposure); err != nil {
		return 0, err
	}
	signal := sourceRate * exposure
	noise := pixels * (T((skyRate+darkRate)*exposure) + T(readNoise*readNoise))
	variance := signal + noise
	if variance == 0 {
		return 0, &NoValueError{Reason: "the variance is zero"}
	}
	return value(signal / sqrt(variance))
}

// ExposureTime returns (a+hypot(a,b))/(2*S*S), with a=q*q*(S+n*(B+D)) and
// b=2*S*q*R*sqrt(n), for ratio q. The result uses the rates' time unit.
// Rates are electrons per time unit (sky and dark per pixel), read noise is
// electrons rms per pixel, and pixels is the aperture size. All inputs must be
// finite; snr, sourceRate and pixels positive, other inputs nonnegative.
// It returns InvalidInputError for the first invalid input or NoValueError
// for a nonfinite result.
func ExposureTime[T Float](snr T, sourceRate T, skyRate T, darkRate T, readNoise T, pixels T) (T, error) {
	if err := checkPositive("snr", snr); err != nil {
		return 0, err
	}
	if err := checkPositive("source_rate", sourceRate); err != nil {
		return 0, err
	}
	if err := checkSnrNoise(skyRate, darkRate, readNoise); err != nil {
		return 0, err
	}
	if err := checkPositive("pixels", pixels); err != nil {
		return 0, err
	}
	a := snr * snr * (sourceRate + T(pixels*(skyRate+darkRate)))
	b := 2 * sourceRate * snr * readNoise * sqrt(pixels)
	return value((a + hypot(a, b)) / (2 * sourceRate * sourceRate))
}

// LimitingSourceRate returns q*(q+hypot(q,2*sqrt(N)))/(2*t), where
// N=n*((B+D)*t+R*R), in electrons per time unit from the whole source.
// Sky and dark rates are electrons per pixel per time unit, read noise is
// electrons rms per pixel, pixels is the aperture size, and exposure is time.
// Inputs must be finite; snr, exposure and pixels positive, others nonnegative.
// It returns InvalidInputError for the first invalid input or NoValueError
// for a nonfinite result.
func LimitingSourceRate[T Float](snr T, exposure T, skyRate T, darkRate T, readNoise T, pixels T) (T, error) {
	if err := checkPositive("snr", snr); err != nil {
		return 0, err
	}
	if err := checkPositive("exposure", exposure); err != nil {
		return 0, err
	}
	if err := checkSnrNoise(skyRate, darkRate, readNoise); err != nil {
		return 0, err
	}
	if err := checkPositive("pixels", pixels); err != nil {
		return 0, err
	}
	noise := pixels * (T((skyRate+darkRate)*exposure) + T(readNoise*readNoise))
	return value(snr * (snr + hypot(snr, 2*sqrt(noise))) / (2 * exposure))
}

func checkCcdNoise[T Float](skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels T) error {
	if err := checkSnrNoise(skyRate, darkRate, readNoise); err != nil {
		return err
	}
	if err := snrNonnegative("digitization_noise", digitizationNoise); err != nil {
		return err
	}
	if err := checkPositive("pixels", pixels); err != nil {
		return err
	}
	return checkPositive("sky_pixels", skyPixels)
}

func ccdNoise[T Float](read, digit, pixels, skyPixels T) (T, T, error) {
	n, err := value(pixels * (1 + pixels/skyPixels))
	if err != nil {
		return 0, 0, err
	}
	r, err := value(hypot(read, digit))
	return n, r, err
}

// SignalToNoiseCcd returns S*t/sqrt(S*t+n*(1+n/nB)*((B+D)*t+R*R+G*G)).
// Units follow SignalToNoise; digitizationNoise is electrons rms per pixel
// and skyPixels is the number of pixels used to estimate sky background.
// Inputs must be finite; rates and noise nonnegative, pixel counts and exposure
// positive. It returns InvalidInputError for the first invalid input, or
// NoValueError for zero variance, nonfinite effective noise, or nonfinite result.
func SignalToNoiseCcd[T Float](sourceRate T, skyRate T, darkRate T, readNoise T, digitizationNoise T, pixels T, skyPixels T, exposure T) (T, error) {
	if err := snrNonnegative("source_rate", sourceRate); err != nil {
		return 0, err
	}
	if err := checkCcdNoise(skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels); err != nil {
		return 0, err
	}
	if err := checkPositive("exposure", exposure); err != nil {
		return 0, err
	}
	n, r, err := ccdNoise(readNoise, digitizationNoise, pixels, skyPixels)
	if err != nil {
		return 0, err
	}
	return SignalToNoise(sourceRate, skyRate, darkRate, r, n, exposure)
}

// ExposureTimeCcd uses the ExposureTime formula with n replaced by n*(1+n/nB)
// and R by hypot(R,G). The result uses the rates' time unit; other units follow
// SignalToNoiseCcd. All inputs must be finite; snr, sourceRate and both pixel
// counts positive, other inputs nonnegative. It returns InvalidInputError for
// the first invalid input or NoValueError for nonfinite effective noise or result.
func ExposureTimeCcd[T Float](snr T, sourceRate T, skyRate T, darkRate T, readNoise T, digitizationNoise T, pixels T, skyPixels T) (T, error) {
	if err := checkPositive("snr", snr); err != nil {
		return 0, err
	}
	if err := checkPositive("source_rate", sourceRate); err != nil {
		return 0, err
	}
	if err := checkCcdNoise(skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels); err != nil {
		return 0, err
	}
	n, r, err := ccdNoise(readNoise, digitizationNoise, pixels, skyPixels)
	if err != nil {
		return 0, err
	}
	return ExposureTime(snr, sourceRate, skyRate, darkRate, r, n)
}

// LimitingSourceRateCcd uses the LimitingSourceRate formula with n replaced by
// n*(1+n/nB) and R by hypot(R,G). It returns electrons per time unit from the
// whole source; other units follow SignalToNoiseCcd. All inputs must be finite;
// snr, exposure and both pixel counts positive, other inputs nonnegative.
// It returns InvalidInputError for the first invalid input or NoValueError
// for nonfinite effective noise or result.
func LimitingSourceRateCcd[T Float](snr T, exposure T, skyRate T, darkRate T, readNoise T, digitizationNoise T, pixels T, skyPixels T) (T, error) {
	if err := checkPositive("snr", snr); err != nil {
		return 0, err
	}
	if err := checkPositive("exposure", exposure); err != nil {
		return 0, err
	}
	if err := checkCcdNoise(skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels); err != nil {
		return 0, err
	}
	n, r, err := ccdNoise(readNoise, digitizationNoise, pixels, skyPixels)
	if err != nil {
		return 0, err
	}
	return LimitingSourceRate(snr, exposure, skyRate, darkRate, r, n)
}
