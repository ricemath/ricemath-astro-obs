package astroobs

import "math"

// ObservedMagnitude returns m + k X in magnitudes; coefficient is mag per unit
// airmass. InvalidInputError names the first nonfinite magnitude or coefficient,
// or nonfinite/negative airmass. NoValueError means a nonfinite result.
func ObservedMagnitude[T Float](magnitude T, coefficient T, airmass T) (T, error) {
	if err := checkMagnitude(magnitude, coefficient, airmass); err != nil {
		return 0, err
	}
	return value(magnitude + T(coefficient*airmass))
}

// ExtraAtmosphericMagnitude returns m - k X in magnitudes; coefficient is mag
// per unit airmass. InvalidInputError names the first nonfinite magnitude or
// coefficient, or nonfinite/negative airmass. NoValueError means a nonfinite result.
func ExtraAtmosphericMagnitude[T Float](magnitude T, coefficient T, airmass T) (T, error) {
	if err := checkMagnitude(magnitude, coefficient, airmass); err != nil {
		return 0, err
	}
	return value(magnitude - T(coefficient*airmass))
}

func checkMagnitude[T Float](magnitude, coefficient, airmass T) error {
	if err := checkFinite("magnitude", magnitude); err != nil {
		return err
	}
	if err := checkFinite("coefficient", coefficient); err != nil {
		return err
	}
	return checkTau("airmass", airmass)
}

func checkTau[T Float](name string, v T) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	return invalidUnless(name, v >= 0, "must be at least 0")
}

// Transmission returns exp(-opticalDepth*airmass), a dimensionless flux fraction.
// InvalidInputError names the first nonfinite or negative input. NoValueError
// means a nonfinite result; underflow returns zero without error.
func Transmission[T Float](opticalDepth T, airmass T) (T, error) {
	if err := checkTau("optical_depth", opticalDepth); err != nil {
		return 0, err
	}
	if err := checkTau("airmass", airmass); err != nil {
		return 0, err
	}
	return value(exp(-(opticalDepth * airmass)))
}

// ExtinctionFromOpticalDepth returns 2.5 log10(e) opticalDepth in mag per unit
// airmass, from dimensionless optical depth of either sign. InvalidInputError
// names nonfinite optical_depth; NoValueError means a nonfinite result.
func ExtinctionFromOpticalDepth[T Float](opticalDepth T) (T, error) {
	if err := checkFinite("optical_depth", opticalDepth); err != nil {
		return 0, err
	}
	return value(T(5) * T(0.5) * T(math.Log10E) * opticalDepth)
}

// OpticalDepthFromExtinction returns (2/5) ln(10) coefficient, a dimensionless
// optical depth from mag per unit airmass, accepting either sign.
// InvalidInputError names nonfinite coefficient; NoValueError means a nonfinite result.
func OpticalDepthFromExtinction[T Float](coefficient T) (T, error) {
	if err := checkFinite("coefficient", coefficient); err != nil {
		return 0, err
	}
	return value(T(T(2)/T(5)) * T(math.Ln10) * coefficient)
}

// LangleyFit fits m = intercept + slope X by two-pass centered least squares.
// Magnitudes are in mag, airmass is dimensionless and may have either sign.
// InvalidInputError names magnitude for unequal lengths, airmass for fewer than
// two points, or the first nonfinite slice (all airmass checked first).
// NoValueError means zero variance or a nonfinite slope or intercept.
func LangleyFit[T Float](airmass []T, magnitude []T) (LineFit[T], error) {
	if len(airmass) != len(magnitude) {
		return LineFit[T]{}, &InvalidInputError{Name: "magnitude", Reason: "must have the same length as airmass"}
	}
	if len(airmass) < 2 {
		return LineFit[T]{}, &InvalidInputError{Name: "airmass", Reason: "must contain at least two points"}
	}
	for _, x := range airmass {
		if err := checkFinite("airmass", x); err != nil {
			return LineFit[T]{}, err
		}
	}
	for _, y := range magnitude {
		if err := checkFinite("magnitude", y); err != nil {
			return LineFit[T]{}, err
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
		sxx = sxx + T(dx*dx)
		sxy = sxy + T(dx*(magnitude[i]-my))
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

// OpticalDepthPowerLaw returns tauRef exp(-exponent ln(wavelength/wavelengthRef)).
// Depth and exponent are dimensionless; wavelengths share one unit.
// InvalidInputError names the first nonfinite/negative tau_ref, nonpositive or
// nonfinite wavelength or wavelength_ref, or nonfinite exponent, in argument order.
// NoValueError means a nonfinite result.
func OpticalDepthPowerLaw[T Float](tauRef T, wavelength T, wavelengthRef T, exponent T) (T, error) {
	if err := checkTau("tau_ref", tauRef); err != nil {
		return 0, err
	}
	if err := checkPositive("wavelength", wavelength); err != nil {
		return 0, err
	}
	if err := checkPositive("wavelength_ref", wavelengthRef); err != nil {
		return 0, err
	}
	if err := checkFinite("exponent", exponent); err != nil {
		return 0, err
	}
	return value(tauRef * exp(-(exponent * ln(wavelength/wavelengthRef))))
}

// AngstromExponent returns ln(tau1/tau2)/ln(wavelength2/wavelength1), dimensionless.
// Wavelengths share one unit. InvalidInputError names the first nonfinite or
// nonpositive input as tau_1, wavelength_1, tau_2, wavelength_2, in that order.
// NoValueError means equal wavelengths or another nonfinite result.
func AngstromExponent[T Float](tau1 T, wavelength1 T, tau2 T, wavelength2 T) (T, error) {
	if err := checkPositive("tau_1", tau1); err != nil {
		return 0, err
	}
	if err := checkPositive("wavelength_1", wavelength1); err != nil {
		return 0, err
	}
	if err := checkPositive("tau_2", tau2); err != nil {
		return 0, err
	}
	if err := checkPositive("wavelength_2", wavelength2); err != nil {
		return 0, err
	}
	return value(ln(tau1/tau2) / ln(wavelength2/wavelength1))
}

// RayleighOpticalDepth returns tauRef (pressure/pressureRef) (wavelengthRef/wavelength)^4.
// Depth is dimensionless; wavelengths and pressures each share one unit.
// InvalidInputError names the first nonfinite/negative tau_ref, nonpositive or
// nonfinite wavelength or wavelength_ref, nonfinite/negative pressure, or
// nonpositive/nonfinite pressure_ref, in argument order. NoValueError means a nonfinite result.
func RayleighOpticalDepth[T Float](tauRef T, wavelength T, wavelengthRef T, pressure T, pressureRef T) (T, error) {
	if err := checkTau("tau_ref", tauRef); err != nil {
		return 0, err
	}
	if err := checkPositive("wavelength", wavelength); err != nil {
		return 0, err
	}
	if err := checkPositive("wavelength_ref", wavelengthRef); err != nil {
		return 0, err
	}
	if err := checkTau("pressure", pressure); err != nil {
		return 0, err
	}
	if err := checkPositive("pressure_ref", pressureRef); err != nil {
		return 0, err
	}
	r := wavelengthRef / wavelength
	return value((tauRef * (pressure / pressureRef)) * ((r * r) * (r * r)))
}
