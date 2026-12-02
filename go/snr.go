package astroobs

func snrNonnegative[T Float](name string, v T) error {
	return firstInputError(checkFinite(name, v), invalidUnless(name, v >= 0, "must be at least 0"))
}

func checkSnrNoise[T Float](skyRate, darkRate, readNoise T) error {
	return firstInputError(snrNonnegative("sky_rate", skyRate), snrNonnegative("dark_rate", darkRate), snrNonnegative("read_noise", readNoise))
}

// SignalToNoise returns S*t/sqrt(S*t+n*((B+D)*t+R*R)); rates are electrons/time
// (sky and dark per pixel), noise electrons rms/pixel, and exposure time.
// InvalidInputError: first nonfinite input, negative rate/noise or nonpositive pixels/time; NoValueError: zero variance or nonfinite result.
func SignalToNoise[T Float](sourceRate T, skyRate T, darkRate T, readNoise T, pixels T, exposure T) (T, error) {
	if err := firstInputError(snrNonnegative("source_rate", sourceRate), checkSnrNoise(skyRate, darkRate, readNoise), checkPositive("pixels", pixels), checkPositive("exposure", exposure)); err != nil {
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

// ExposureTime returns (a+hypot(a,b))/(2*S*S) time units, a=q*q*(S+n*(B+D)),
// b=2*S*q*R*sqrt(n). Rate/noise units follow SignalToNoise.
// InvalidInputError: first nonfinite input, nonpositive snr/sourceRate/pixels or negative rate/noise; NoValueError: nonfinite result.
func ExposureTime[T Float](snr T, sourceRate T, skyRate T, darkRate T, readNoise T, pixels T) (T, error) {
	if err := firstInputError(checkPositive("snr", snr), checkPositive("source_rate", sourceRate), checkSnrNoise(skyRate, darkRate, readNoise), checkPositive("pixels", pixels)); err != nil {
		return 0, err
	}
	a := snr * snr * (sourceRate + T(pixels*(skyRate+darkRate)))
	b := 2 * sourceRate * snr * readNoise * sqrt(pixels)
	return value((a + hypot(a, b)) / (2 * sourceRate * sourceRate))
}

// LimitingSourceRate returns q*(q+hypot(q,2*sqrt(N)))/(2*t) electrons/time,
// N=n*((B+D)*t+R*R). Input units follow SignalToNoise.
// InvalidInputError: first nonfinite input, nonpositive snr/exposure/pixels or negative rate/noise; NoValueError: nonfinite result.
func LimitingSourceRate[T Float](snr T, exposure T, skyRate T, darkRate T, readNoise T, pixels T) (T, error) {
	if err := firstInputError(checkPositive("snr", snr), checkPositive("exposure", exposure), checkSnrNoise(skyRate, darkRate, readNoise), checkPositive("pixels", pixels)); err != nil {
		return 0, err
	}
	noise := pixels * (T((skyRate+darkRate)*exposure) + T(readNoise*readNoise))
	return value(snr * (snr + hypot(snr, 2*sqrt(noise))) / (2 * exposure))
}

func checkCcdNoise[T Float](skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels T) error {
	return firstInputError(checkSnrNoise(skyRate, darkRate, readNoise), snrNonnegative("digitization_noise", digitizationNoise), checkPositive("pixels", pixels), checkPositive("sky_pixels", skyPixels))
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
// Units follow SignalToNoise; G is electrons rms/pixel, nB is sky-estimate pixels.
// InvalidInputError: first nonfinite input, negative rate/noise or nonpositive pixel count/time; NoValueError: zero variance or nonfinite effective noise/result.
func SignalToNoiseCcd[T Float](sourceRate T, skyRate T, darkRate T, readNoise T, digitizationNoise T, pixels T, skyPixels T, exposure T) (T, error) {
	if err := firstInputError(snrNonnegative("source_rate", sourceRate), checkCcdNoise(skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels), checkPositive("exposure", exposure)); err != nil {
		return 0, err
	}
	n, r, err := ccdNoise(readNoise, digitizationNoise, pixels, skyPixels)
	if err != nil {
		return 0, err
	}
	return SignalToNoise(sourceRate, skyRate, darkRate, r, n, exposure)
}

// ExposureTimeCcd uses ExposureTime with n*(1+n/nB) and hypot(R,G) for n and R.
// Result: time units; inputs follow SignalToNoiseCcd.
// InvalidInputError: first nonfinite input, nonpositive snr/sourceRate/pixel count or negative rate/noise; NoValueError: nonfinite effective noise/result.
func ExposureTimeCcd[T Float](snr T, sourceRate T, skyRate T, darkRate T, readNoise T, digitizationNoise T, pixels T, skyPixels T) (T, error) {
	if err := firstInputError(checkPositive("snr", snr), checkPositive("source_rate", sourceRate), checkCcdNoise(skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels)); err != nil {
		return 0, err
	}
	n, r, err := ccdNoise(readNoise, digitizationNoise, pixels, skyPixels)
	if err != nil {
		return 0, err
	}
	return ExposureTime(snr, sourceRate, skyRate, darkRate, r, n)
}

// LimitingSourceRateCcd uses LimitingSourceRate with n*(1+n/nB) and hypot(R,G).
// Result: electrons/time from the whole source; inputs follow SignalToNoiseCcd.
// InvalidInputError: first nonfinite input, nonpositive snr/exposure/pixel count or negative rate/noise; NoValueError: nonfinite effective noise/result.
func LimitingSourceRateCcd[T Float](snr T, exposure T, skyRate T, darkRate T, readNoise T, digitizationNoise T, pixels T, skyPixels T) (T, error) {
	if err := firstInputError(checkPositive("snr", snr), checkPositive("exposure", exposure), checkCcdNoise(skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels)); err != nil {
		return 0, err
	}
	n, r, err := ccdNoise(readNoise, digitizationNoise, pixels, skyPixels)
	if err != nil {
		return 0, err
	}
	return LimitingSourceRate(snr, exposure, skyRate, darkRate, r, n)
}
