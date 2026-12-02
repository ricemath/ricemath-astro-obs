package astroobs

import "math"

// ObservedMagnitude returns m + k X in mag; k is mag per dimensionless airmass.
// InvalidInputError names the first nonfinite m or k, or nonfinite/negative X;
// NoValueError means a nonfinite result.
func ObservedMagnitude[T Float](magnitude T, coefficient T, airmass T) (T, error) {
	return extinctionValue(checkMagnitude(magnitude, coefficient, airmass), func() T { return magnitude + T(coefficient*airmass) })
}

// ExtraAtmosphericMagnitude returns m - k X in mag with the units and errors of ObservedMagnitude.
func ExtraAtmosphericMagnitude[T Float](magnitude T, coefficient T, airmass T) (T, error) {
	return extinctionValue(checkMagnitude(magnitude, coefficient, airmass), func() T { return magnitude - T(coefficient*airmass) })
}

// Evaluate only after validation; keep typed rounding inside the supplied formula.
func extinctionValue[T Float](err error, formula func() T) (T, error) {
	if err != nil {
		return 0, err
	}
	return value(formula())
}

// Validation helpers are pure; return the first error in argument order.
func firstExtinctionError(checks ...error) error {
	for _, err := range checks {
		if err != nil {
			return err
		}
	}
	return nil
}

func checkMagnitude[T Float](magnitude, coefficient, airmass T) error {
	return firstExtinctionError(checkFinite("magnitude", magnitude), checkFinite("coefficient", coefficient), checkTau("airmass", airmass))
}

func checkTau[T Float](name string, v T) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	return invalidUnless(name, v >= 0, "must be at least 0")
}

// Transmission returns exp(-opticalDepth*airmass), dimensionless (underflow is zero).
// InvalidInputError names the first nonfinite/negative input; NoValueError means a nonfinite result.
func Transmission[T Float](opticalDepth T, airmass T) (T, error) {
	return extinctionValue(firstExtinctionError(checkTau("optical_depth", opticalDepth), checkTau("airmass", airmass)), func() T { return exp(-(opticalDepth * airmass)) })
}

// ExtinctionFromOpticalDepth returns 2.5 log10(e) opticalDepth in mag per airmass.
// Either sign is accepted. InvalidInputError names nonfinite optical_depth; NoValueError means overflow.
func ExtinctionFromOpticalDepth[T Float](opticalDepth T) (T, error) {
	return extinctionValue(checkFinite("optical_depth", opticalDepth), func() T { return T(5) * T(0.5) * T(math.Log10E) * opticalDepth })
}

// OpticalDepthFromExtinction returns 0.4 ln(10) coefficient, dimensionless, from mag per airmass.
// Either sign is accepted. InvalidInputError names nonfinite coefficient; NoValueError means overflow.
func OpticalDepthFromExtinction[T Float](coefficient T) (T, error) {
	return extinctionValue(checkFinite("coefficient", coefficient), func() T { return T(T(2)/T(5)) * T(math.Ln10) * coefficient })
}

// LangleyFit fits m = intercept + slope X with two-pass centered least squares (m in mag, X dimensionless).
// InvalidInputError names magnitude for unequal lengths, airmass for fewer than two points,
// or the first nonfinite slice (airmass first). Either sign is accepted; NoValueError means
// zero variance or a nonfinite slope/intercept.
func LangleyFit[T Float](airmass []T, magnitude []T) (LineFit[T], error) {
	if len(airmass) != len(magnitude) {
		return LineFit[T]{}, &InvalidInputError{Name: "magnitude", Reason: "must have the same length as airmass"}
	}
	if len(airmass) < 2 {
		return LineFit[T]{}, &InvalidInputError{Name: "airmass", Reason: "must contain at least two points"}
	}
	for _, input := range []struct {
		name   string
		values []T
	}{{"airmass", airmass}, {"magnitude", magnitude}} {
		for _, v := range input.values {
			if err := checkFinite(input.name, v); err != nil {
				return LineFit[T]{}, err
			}
		}
	}
	var sx, sy, n T
	varying := false
	for i, x := range airmass {
		varying = varying || abs(x-airmass[0]) > 0
		sx += x
		sy += magnitude[i]
		n++
	}
	mx, my := sx/n, sy/n
	var sxx, sxy T
	for i, x := range airmass {
		dx := x - mx
		sxx += T(dx * dx)
		sxy += T(dx * (magnitude[i] - my))
	}
	if !varying || sxx <= 0 {
		return LineFit[T]{}, &NoValueError{Reason: "airmass must have nonzero centered variance"}
	}
	slope, err := value(sxy / sxx)
	if err != nil {
		return LineFit[T]{}, err
	}
	intercept, err := value(my - T(slope*mx))
	if err != nil {
		return LineFit[T]{}, err
	}
	return LineFit[T]{Slope: slope, Intercept: intercept}, nil
}

// OpticalDepthPowerLaw returns tauRef exp(-exponent ln(wavelength/wavelengthRef)), dimensionless.
// Wavelengths share a unit. InvalidInputError names the first nonfinite/negative tau_ref,
// nonpositive/nonfinite wavelength or wavelength_ref, or nonfinite exponent; NoValueError means overflow.
func OpticalDepthPowerLaw[T Float](tauRef T, wavelength T, wavelengthRef T, exponent T) (T, error) {
	return extinctionValue(firstExtinctionError(checkTau("tau_ref", tauRef), checkPositive("wavelength", wavelength), checkPositive("wavelength_ref", wavelengthRef), checkFinite("exponent", exponent)), func() T { return tauRef * exp(-(exponent * ln(wavelength/wavelengthRef))) })
}

// AngstromExponent returns ln(tau1/tau2)/ln(wavelength2/wavelength1), dimensionless.
// Wavelengths share a unit. InvalidInputError names the first nonpositive/nonfinite input
// in argument order; NoValueError means equal wavelengths or a nonfinite result.
func AngstromExponent[T Float](tau1 T, wavelength1 T, tau2 T, wavelength2 T) (T, error) {
	return extinctionValue(firstExtinctionError(checkPositive("tau_1", tau1), checkPositive("wavelength_1", wavelength1), checkPositive("tau_2", tau2), checkPositive("wavelength_2", wavelength2)), func() T { return ln(tau1/tau2) / ln(wavelength2/wavelength1) })
}

// RayleighOpticalDepth returns tauRef (pressure/pressureRef) (wavelengthRef/wavelength)^4, dimensionless.
// Wavelengths and pressures each share a unit. InvalidInputError names the first nonfinite input,
// negative tau_ref or pressure, or nonpositive wavelength, wavelength_ref or pressure_ref;
// NoValueError means a nonfinite result.
func RayleighOpticalDepth[T Float](tauRef T, wavelength T, wavelengthRef T, pressure T, pressureRef T) (T, error) {
	if err := firstExtinctionError(checkTau("tau_ref", tauRef), checkPositive("wavelength", wavelength), checkPositive("wavelength_ref", wavelengthRef), checkTau("pressure", pressure), checkPositive("pressure_ref", pressureRef)); err != nil {
		return 0, err
	}
	r := wavelengthRef / wavelength
	return value((tauRef * (pressure / pressureRef)) * ((r * r) * (r * r)))
}
