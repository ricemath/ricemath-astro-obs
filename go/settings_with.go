package astroobs

import "math"

// The functions below are the `_with` forms: the settings give the numbers that the plain
// function holds as constants. With DefaultSettings each gives the result of the plain function.

// DustExtinctionRatioWith is DustExtinctionRatio with the curve and R_V of the settings.
func DustExtinctionRatioWith[T Float](s *Settings, wavelengthUm T) (T, error) {
	return DustExtinctionRatio(s.DustCurve, wavelengthUm, T(s.RV()))
}

// DustExtinctionCoefficientWith is DustExtinctionCoefficient with the curve and R_V of the settings.
func DustExtinctionCoefficientWith[T Float](s *Settings, wavelengthUm T) (T, error) {
	return DustExtinctionCoefficient(s.DustCurve, wavelengthUm, T(s.RV()))
}

// DustExtinctionMagnitudeWith is DustExtinctionMagnitude with the curve and R_V of the settings.
func DustExtinctionMagnitudeWith[T Float](s *Settings, wavelengthUm, colourExcess T) (T, error) {
	return DustExtinctionMagnitude(s.DustCurve, wavelengthUm, T(s.RV()), colourExcess)
}

// StellarColourExcessWith is StellarColourExcess with the ratio of the settings.
func StellarColourExcessWith[T Float](s *Settings, nebularColourExcess T) (T, error) {
	return StellarColourExcess(nebularColourExcess, T(s.StellarToNebular))
}

// AirRefractivityWith is AirRefractivity with the air index set of the settings.
func AirRefractivityWith[T Float](s *Settings, vacuumWavelength T) (T, error) {
	return AirRefractivity(&s.AirIndex, vacuumWavelength)
}

// AirWavelengthFromVacuumWith is AirWavelengthFromVacuum with the air index set of the settings.
func AirWavelengthFromVacuumWith[T Float](s *Settings, vacuumWavelength T) (T, error) {
	return AirWavelengthFromVacuum(&s.AirIndex, vacuumWavelength)
}

// VacuumWavelengthFromAirWith is VacuumWavelengthFromAir with the air index set of the settings.
func VacuumWavelengthFromAirWith[T Float](s *Settings, airWavelength T) (T, error) {
	return VacuumWavelengthFromAir(&s.AirIndex, airWavelength)
}

// VelocityFromRedshiftWith is VelocityFromRedshift with the convention of the settings.
func VelocityFromRedshiftWith[T Float](s *Settings, redshift T) (T, error) {
	return VelocityFromRedshift(s.VelocityConvention, redshift)
}

// RedshiftFromVelocityWith is RedshiftFromVelocity with the convention of the settings.
func RedshiftFromVelocityWith[T Float](s *Settings, velocityKmS T) (T, error) {
	return RedshiftFromVelocity(s.VelocityConvention, velocityKmS)
}

// VelocityFromWavelengthWith is VelocityFromWavelength with the convention of the settings.
func VelocityFromWavelengthWith[T Float](s *Settings, wavelength, restWavelength T) (T, error) {
	return VelocityFromWavelength(s.VelocityConvention, wavelength, restWavelength)
}

func abOffset[T Float](s *Settings) T {
	return T(89)/T(10) + T(abZeroPoint-s.AbZeroPoint)
}

// AbMagnitudeWith is AbMagnitude with the AB zero point of the settings.
func AbMagnitudeWith[T Float](s *Settings, fluxDensity T) (T, error) {
	if err := checkPositive("flux_density", fluxDensity); err != nil {
		return 0, err
	}
	g := T(5) * T(0.5)
	return value(abOffset[T](s) - T(g*log10(fluxDensity)))
}

// FluxDensityFromAbWith is FluxDensityFromAb with the AB zero point of the settings.
func FluxDensityFromAbWith[T Float](s *Settings, magnitude T) (T, error) {
	if err := checkFinite("magnitude", magnitude); err != nil {
		return 0, err
	}
	c := T(T(2)/T(5)) * T(math.Ln10)
	return value(exp(c * (abOffset[T](s) - magnitude)))
}

// StMagnitudeWith is StMagnitude with the ST zero point of the settings.
func StMagnitudeWith[T Float](s *Settings, fluxDensity T) (T, error) {
	if err := checkPositive("flux_density", fluxDensity); err != nil {
		return 0, err
	}
	g := T(5) * T(0.5)
	return value(-(T(g*log10(fluxDensity)) + T(s.StZeroPoint)))
}

// FluxDensityFromStWith is FluxDensityFromSt with the ST zero point of the settings.
func FluxDensityFromStWith[T Float](s *Settings, magnitude T) (T, error) {
	if err := checkFinite("magnitude", magnitude); err != nil {
		return 0, err
	}
	sum := magnitude + T(s.StZeroPoint)
	return value(exp(-(sum * T(math.Ln10) * T(2) / T(5))))
}

// DawesLimitWith is DawesLimit with the coefficient of the settings.
func DawesLimitWith[T Float](s *Settings, aperture T) (T, error) {
	return opticsValue(checkPositive("aperture", aperture), func() T {
		return T(s.DawesCoefficient) / aperture * T(math.Pi) / T(648000)
	})
}

// SeeingFWHMFriedWith is SeeingFWHMFried with the factor of the settings.
func SeeingFWHMFriedWith[T Float](s *Settings, wavelength, r0 T) (T, error) {
	return opticsValue(firstInputError(checkPositive("wavelength", wavelength), checkPositive("r0", r0)), func() T {
		return T(s.SeeingFriedFactor) * (wavelength / r0)
	})
}

// SeeingFWHMPowerWith is SeeingFWHMPower with the exponent of the settings. With the default
// exponent it uses the expression of the plain function, so the bits are the same.
func SeeingFWHMPowerWith[T Float](s *Settings, fwhmRef, wavelength, referenceWavelength T) (T, error) {
	return opticsValue(firstInputError(checkPositive("fwhm_ref", fwhmRef), checkPositive("wavelength", wavelength), checkPositive("reference_wavelength", referenceWavelength)), func() T {
		l := ln(wavelength / referenceWavelength)
		exponent := T(s.SeeingWavelengthExponent) * l
		if s.SeeingWavelengthExponent == seeingExponent {
			exponent = -l / T(5)
		}
		return fwhmRef * exp(exponent)
	})
}

// RayleighOpticalDepthWith is RayleighOpticalDepth with the exponent of the settings.
func RayleighOpticalDepthWith[T Float](s *Settings, tauRef, wavelength, wavelengthRef, pressure, pressureRef T) (T, error) {
	if err := firstExtinctionError(checkTau("tau_ref", tauRef), checkPositive("wavelength", wavelength), checkPositive("wavelength_ref", wavelengthRef), checkTau("pressure", pressure), checkPositive("pressure_ref", pressureRef)); err != nil {
		return 0, err
	}
	r := wavelengthRef / wavelength
	shape := (r * r) * (r * r)
	if s.RayleighExponent != 4.0 {
		shape = T(math.Pow(float64(r), s.RayleighExponent))
	}
	return value((tauRef * (pressure / pressureRef)) * shape)
}
