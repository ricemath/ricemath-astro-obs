package astroobs

import "math"

// DawesLimit returns the Dawes limit 116/aperture arcseconds converted to radians; aperture is the diameter in millimeters.
// InvalidInputError means aperture is not finite and positive; NoValueError means a nonfinite result.
func DawesLimit[T Float](aperture T) (T, error) {
	return opticsValue(checkPositive("aperture", aperture), func() T {
		return T(116) / aperture * T(math.Pi) / T(648000)
	})
}

// SeeingFWHMFried returns the long-exposure seeing FWHM 0.98 wavelength/r0 in radians (Fried 1966); lengths share one unit.
// InvalidInputError checks finite positive wavelength, then finite positive r0; NoValueError means a nonfinite result.
func SeeingFWHMFried[T Float](wavelength, r0 T) (T, error) {
	return opticsValue(firstInputError(checkPositive("wavelength", wavelength), checkPositive("r0", r0)), func() T {
		return T(49) / T(50) * (wavelength / r0)
	})
}

// SeeingFWHMPower returns fwhmRef*(wavelength/referenceWavelength)^(-1/5) in radians (Kolmogorov scaling with wavelength).
// InvalidInputError checks finite positive fwhmRef, then wavelength, then referenceWavelength; NoValueError means a nonfinite result.
func SeeingFWHMPower[T Float](fwhmRef, wavelength, referenceWavelength T) (T, error) {
	return opticsValue(firstInputError(checkPositive("fwhm_ref", fwhmRef), checkPositive("wavelength", wavelength), checkPositive("reference_wavelength", referenceWavelength)), func() T {
		exponent := -ln(wavelength/referenceWavelength) / T(5)
		return fwhmRef * exp(exponent)
	})
}
