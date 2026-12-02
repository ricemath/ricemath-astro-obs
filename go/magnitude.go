package astroobs

import "math"

// MagnitudeFromFluxRatio returns -2.5 log10(ratio), a magnitude difference for a unitless flux ratio.
// It returns InvalidInputError for a nonfinite or nonpositive ratio, or NoValueError for a nonfinite result.
func MagnitudeFromFluxRatio[T Float](ratio T) (T, error) {
	if err := checkPositive("ratio", ratio); err != nil {
		return 0, err
	}
	return value(-(T(5) * T(0.5) * log10(ratio)))
}

// FluxRatioFromMagnitude returns exp(-(0.4 ln 10) magnitudeDifference), a unitless flux ratio.
// It returns InvalidInputError for nonfinite magnitude_difference, or NoValueError for overflow; underflow may give zero.
func FluxRatioFromMagnitude[T Float](magnitudeDifference T) (T, error) {
	if err := checkFinite("magnitude_difference", magnitudeDifference); err != nil {
		return 0, err
	}
	c := T(T(2)/T(5)) * T(math.Ln10)
	return value(exp(-(c * magnitudeDifference)))
}

// MagnitudeSum returns min(m1,m2) - 2.5 log10(e) ln(1+exp(-0.4 ln(10) |m1-m2|)), in magnitudes.
// It checks finite magnitude_1 then magnitude_2, returning InvalidInputError; a nonfinite result returns NoValueError.
func MagnitudeSum[T Float](magnitude1 T, magnitude2 T) (T, error) {
	if err := checkFinite("magnitude_1", magnitude1); err != nil {
		return 0, err
	}
	if err := checkFinite("magnitude_2", magnitude2); err != nil {
		return 0, err
	}
	lo, d := fmin(magnitude1, magnitude2), abs(magnitude1-magnitude2)
	c, g := T(T(2)/T(5))*T(math.Ln10), T(5)*T(0.5)
	return value(lo - T(T(g*T(math.Log10E))*ln1p(exp(-(c*d)))))
}

// DistanceModulus returns 5 log10(distancePc) - 5 in magnitudes for a distance in parsecs.
// It returns InvalidInputError for nonfinite or nonpositive distance_pc, or NoValueError for a nonfinite result.
func DistanceModulus[T Float](distancePc T) (T, error) {
	if err := checkPositive("distance_pc", distancePc); err != nil {
		return 0, err
	}
	return value(T(T(5)*log10(distancePc)) - T(5))
}

// DistanceFromModulus returns 10 exp((0.2 ln 10) modulus) in parsecs for a modulus in magnitudes.
// It returns InvalidInputError for nonfinite modulus, or NoValueError for overflow; underflow may give zero.
func DistanceFromModulus[T Float](modulus T) (T, error) {
	if err := checkFinite("modulus", modulus); err != nil {
		return 0, err
	}
	c := T(T(2)/T(5)) * T(math.Ln10)
	return value(T(10) * exp(c*T(0.5)*modulus))
}

// AbsoluteMagnitude returns magnitude - (5 log10(distancePc) - 5), in magnitudes; distancePc is in parsecs.
// InvalidInputError checks finite magnitude then finite positive distance_pc; NoValueError means a nonfinite result.
func AbsoluteMagnitude[T Float](magnitude T, distancePc T) (T, error) {
	if err := checkFinite("magnitude", magnitude); err != nil {
		return 0, err
	}
	if err := checkPositive("distance_pc", distancePc); err != nil {
		return 0, err
	}
	return value(magnitude - (T(T(5)*log10(distancePc)) - T(5)))
}

// MagnitudePerPixel returns surfaceBrightness - 2.5 log10(pixelArea), in magnitudes.
// Brightness and area use the same solid-angle unit, for example mag/arcsec^2 and arcsec^2.
// InvalidInputError checks finite surface_brightness then finite positive pixel_area; NoValueError means a nonfinite result.
func MagnitudePerPixel[T Float](surfaceBrightness T, pixelArea T) (T, error) {
	if err := checkFinite("surface_brightness", surfaceBrightness); err != nil {
		return 0, err
	}
	if err := checkPositive("pixel_area", pixelArea); err != nil {
		return 0, err
	}
	return value(surfaceBrightness - T(T(5)*T(0.5)*log10(pixelArea)))
}

// CountRate returns exp(-(0.4 ln 10)(magnitude-zeroPoint)), in counts per zeroPoint's time unit.
// zeroPoint is the magnitude giving one count per time unit. InvalidInputError checks finite magnitude then zero_point.
// NoValueError means overflow; underflow may give zero.
func CountRate[T Float](magnitude T, zeroPoint T) (T, error) {
	if err := checkFinite("magnitude", magnitude); err != nil {
		return 0, err
	}
	if err := checkFinite("zero_point", zeroPoint); err != nil {
		return 0, err
	}
	c := T(T(2)/T(5)) * T(math.Ln10)
	return value(exp(-(c * (magnitude - zeroPoint))))
}

// MagnitudeTotal returns lo - 2.5 log10(e) ln(1+s) in magnitudes, where lo is the minimum
// magnitude and s sums exp(-(0.4 ln 10)(m-lo)), skipping one minimum to retain faint sources.
// InvalidInputError named magnitudes means an empty slice or nonfinite element; NoValueError means a nonfinite result.
func MagnitudeTotal[T Float](magnitudes []T) (T, error) {
	if len(magnitudes) == 0 {
		return 0, &InvalidInputError{Name: "magnitudes", Reason: "must not be empty"}
	}
	lo := magnitudes[0]
	for _, m := range magnitudes {
		if err := checkFinite("magnitudes", m); err != nil {
			return 0, err
		}
		lo = fmin(lo, m)
	}
	c, g := T(T(2)/T(5))*T(math.Ln10), T(5)*T(0.5)
	skipped, sum := false, T(0)
	for _, m := range magnitudes {
		if !skipped && m == lo {
			skipped = true
		} else {
			sum += exp(-(c * (m - lo)))
		}
	}
	return value(lo - T(T(g*T(math.Log10E))*ln1p(sum)))
}

// SurfaceBrightness returns magnitude + 2.5 log10(pixelArea), in magnitudes per solid-angle unit.
// pixelArea uses that solid-angle unit, for example arcsec^2. InvalidInputError checks finite magnitude
// then finite positive pixel_area; NoValueError means a nonfinite result.
func SurfaceBrightness[T Float](magnitude T, pixelArea T) (T, error) {
	if err := checkFinite("magnitude", magnitude); err != nil {
		return 0, err
	}
	if err := checkPositive("pixel_area", pixelArea); err != nil {
		return 0, err
	}
	return value(magnitude + T(T(5)*T(0.5)*log10(pixelArea)))
}

// ApparentMagnitude returns absolute + (5 log10(distancePc) - 5), in magnitudes; distancePc is in parsecs.
// InvalidInputError checks finite absolute then finite positive distance_pc; NoValueError means a nonfinite result.
func ApparentMagnitude[T Float](absolute T, distancePc T) (T, error) {
	if err := checkFinite("absolute", absolute); err != nil {
		return 0, err
	}
	modulus, err := DistanceModulus(distancePc)
	if err != nil {
		return 0, err
	}
	return value(absolute + modulus)
}

// MagnitudeErrorFromSnr returns the first-order error 2.5 log10(e) / snr in magnitudes for a unitless SNR.
// It returns InvalidInputError for nonfinite or nonpositive snr, or NoValueError for overflow.
func MagnitudeErrorFromSnr[T Float](snr T) (T, error) {
	if err := checkPositive("snr", snr); err != nil {
		return 0, err
	}
	return value(T(5) * T(0.5) * T(math.Log10E) / snr)
}
