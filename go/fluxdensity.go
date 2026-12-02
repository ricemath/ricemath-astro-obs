package astroobs

import "math"

// AbMagnitude returns 8.90 - 2.5 log10(fluxDensity) in AB magnitudes, with fluxDensity in Jy.
// It returns InvalidInputError for nonfinite or nonpositive flux_density, or NoValueError for a nonfinite result.
func AbMagnitude[T Float](fluxDensity T) (T, error) {
	if err := checkPositive("flux_density", fluxDensity); err != nil {
		return 0, err
	}
	ab, g := T(89)/T(10), T(5)*T(0.5)
	return value(ab - T(g*log10(fluxDensity)))
}

// FluxDensityFromAb returns exp((2/5 ln 10)(8.90 - magnitude)) in Jy for an AB magnitude.
// It returns InvalidInputError for nonfinite magnitude, or NoValueError for overflow.
func FluxDensityFromAb[T Float](magnitude T) (T, error) {
	if err := checkFinite("magnitude", magnitude); err != nil {
		return 0, err
	}
	c, ab := T(T(2)/T(5))*T(math.Ln10), T(89)/T(10)
	return value(exp(c * (ab - magnitude)))
}

// StMagnitude returns -(2.5 log10(fluxDensity) + 21.10) in ST magnitudes.
// fluxDensity is in erg s^-1 cm^-2 A^-1. It returns InvalidInputError for nonfinite
// or nonpositive flux_density, or NoValueError for a nonfinite result.
func StMagnitude[T Float](fluxDensity T) (T, error) {
	if err := checkPositive("flux_density", fluxDensity); err != nil {
		return 0, err
	}
	g, st := T(5)*T(0.5), T(211)/T(10)
	return value(-(T(g*log10(fluxDensity)) + st))
}

// FluxDensityFromSt returns exp(-(((magnitude + 21.10) ln 10) * 2) / 5)
// in erg s^-1 cm^-2 A^-1 for an ST magnitude. It returns InvalidInputError
// for nonfinite magnitude, or NoValueError for overflow.
func FluxDensityFromSt[T Float](magnitude T) (T, error) {
	if err := checkFinite("magnitude", magnitude); err != nil {
		return 0, err
	}
	st := T(211) / T(10)
	sum := magnitude + st
	return value(exp(-(sum * T(math.Ln10) * T(2) / T(5))))
}

// FluxNuFromLambda returns ((fluxDensity * wavelength) * wavelength) * K in Jy,
// with K = 1e13/299792458, fluxDensity in erg s^-1 cm^-2 A^-1, wavelength in angstrom.
// It returns InvalidInputError for nonfinite flux_density (either sign allowed),
// then for nonfinite or nonpositive wavelength; NoValueError for a nonfinite result.
func FluxNuFromLambda[T Float](fluxDensity T, wavelength T) (T, error) {
	if err := checkFinite("flux_density", fluxDensity); err != nil {
		return 0, err
	}
	if err := checkPositive("wavelength", wavelength); err != nil {
		return 0, err
	}
	return value(fluxDensity * wavelength * wavelength * T(1e13/299792458))
}

// FluxLambdaFromNu returns ((fluxDensity / wavelength) / wavelength) / K
// in erg s^-1 cm^-2 A^-1, with K = 1e13/299792458, fluxDensity in Jy, wavelength in angstrom.
// It returns InvalidInputError for nonfinite flux_density (either sign allowed),
// then for nonfinite or nonpositive wavelength; NoValueError for a nonfinite result.
func FluxLambdaFromNu[T Float](fluxDensity T, wavelength T) (T, error) {
	if err := checkFinite("flux_density", fluxDensity); err != nil {
		return 0, err
	}
	if err := checkPositive("wavelength", wavelength); err != nil {
		return 0, err
	}
	return value(fluxDensity / wavelength / wavelength / T(1e13/299792458))
}
