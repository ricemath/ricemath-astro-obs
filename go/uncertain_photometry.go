package astroobs

import "math"

// The U and Propagate forms of the magnitude, extinction and ozone functions. Value bits are those of the plain
// call; the standard deviation comes from the exact partial derivatives, calculated in float64 (tolerant forms
// leave out a derivative that is not finite when its input is exact).

// uSpec holds what one function needs: the limits of its inputs, the plain call in float64 and the gradient.
type uSpec struct {
	limits   []limit
	tolerant bool
	plain    func(v []float64) (float64, error)
	grad     func(v []float64, x float64) []float64
}

func anyLimit(name string) limit { return limit{name, math.Inf(-1), math.Inf(1)} }

// run is the shared body of every Propagate form here.
func (s *uSpec) run(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	if err := checkLen(value, stdDev, len(s.limits)); err != nil {
		return Propagated[float64]{}, err
	}
	x, err := s.plain(value)
	if err != nil {
		return Propagated[float64]{}, err
	}
	var reasons []string
	if s.tolerant {
		for _, l := range s.limits {
			reasons = append(reasons, "no single finite slope with respect to "+l.name)
		}
	}
	return propagateCore(s.limits, reasons, x, s.grad(value, x), value, stdDev, corr, s.tolerant)
}

// uForm is the shared body of every U form here: x and err come from the plain call in T.
func uForm[T Float](s *uSpec, x T, err error, in ...Measured[T]) (Uncertain[T], error) {
	if err != nil {
		return Uncertain[T]{}, err
	}
	value, stdDev := make([]float64, len(in)), make([]float64, len(in))
	for i, m := range in {
		value[i], stdDev[i] = float64(m.value), float64(m.stdDev)
	}
	p, err := s.run(value, stdDev, nil)
	return finish(x, p, err)
}

const (
	magC  = 0.4 * math.Ln10
	magK  = 2.5 * math.Log10E
	magLn = math.Ln10
)

var (
	specMagnitudeFromFluxRatio = &uSpec{
		[]limit{positiveLimit("ratio")},
		true,
		func(v []float64) (float64, error) { return MagnitudeFromFluxRatio(v[0]) },
		func(v []float64, _ float64) []float64 { return []float64{-2.5 / (v[0] * magLn)} },
	}
	specFluxRatioFromMagnitude = &uSpec{
		[]limit{anyLimit("magnitude_difference")},
		true,
		func(v []float64) (float64, error) { return FluxRatioFromMagnitude(v[0]) },
		func(_ []float64, x float64) []float64 { return []float64{-magC * x} },
	}
	specMagnitudeSum = &uSpec{
		[]limit{anyLimit("magnitude_1"), anyLimit("magnitude_2")},
		true,
		func(v []float64) (float64, error) { return MagnitudeSum(v[0], v[1]) },
		func(v []float64, _ float64) []float64 {
			return []float64{1 / (1 + math.Exp(magC*(v[0]-v[1]))), 1 / (1 + math.Exp(magC*(v[1]-v[0])))}
		},
	}
	specDistanceModulus = &uSpec{
		[]limit{positiveLimit("distance_pc")},
		true,
		func(v []float64) (float64, error) { return DistanceModulus(v[0]) },
		func(v []float64, _ float64) []float64 { return []float64{5 / (v[0] * magLn)} },
	}
	specDistanceFromModulus = &uSpec{
		[]limit{anyLimit("modulus")},
		true,
		func(v []float64) (float64, error) { return DistanceFromModulus(v[0]) },
		func(_ []float64, x float64) []float64 { return []float64{0.2 * magLn * x} },
	}
	specAbsoluteMagnitude = &uSpec{
		[]limit{anyLimit("magnitude"), positiveLimit("distance_pc")},
		true,
		func(v []float64) (float64, error) { return AbsoluteMagnitude(v[0], v[1]) },
		func(v []float64, _ float64) []float64 { return []float64{1, -5 / (v[1] * magLn)} },
	}
	specMagnitudePerPixel = &uSpec{
		[]limit{anyLimit("surface_brightness"), positiveLimit("pixel_area")},
		true,
		func(v []float64) (float64, error) { return MagnitudePerPixel(v[0], v[1]) },
		func(v []float64, _ float64) []float64 { return []float64{1, -2.5 / (v[1] * magLn)} },
	}
	specCountRate = &uSpec{
		[]limit{anyLimit("magnitude"), anyLimit("zero_point")},
		true,
		func(v []float64) (float64, error) { return CountRate(v[0], v[1]) },
		func(_ []float64, x float64) []float64 { return []float64{-magC * x, magC * x} },
	}
	specSurfaceBrightness = &uSpec{
		[]limit{anyLimit("magnitude"), positiveLimit("pixel_area")},
		true,
		func(v []float64) (float64, error) { return SurfaceBrightness(v[0], v[1]) },
		func(v []float64, _ float64) []float64 { return []float64{1, 2.5 / (v[1] * magLn)} },
	}
	specApparentMagnitude = &uSpec{
		[]limit{anyLimit("absolute"), positiveLimit("distance_pc")},
		true,
		func(v []float64) (float64, error) { return ApparentMagnitude(v[0], v[1]) },
		func(v []float64, _ float64) []float64 { return []float64{1, 5 / (v[1] * magLn)} },
	}
	specMagnitudeErrorFromSnr = &uSpec{
		[]limit{positiveLimit("snr")},
		true,
		func(v []float64) (float64, error) { return MagnitudeErrorFromSnr(v[0]) },
		func(v []float64, _ float64) []float64 { return []float64{-magK / (v[0] * v[0])} },
	}

	specObservedMagnitude = &uSpec{
		[]limit{anyLimit("magnitude"), anyLimit("coefficient"), positiveLimit("airmass")},
		false,
		func(v []float64) (float64, error) { return ObservedMagnitude(v[0], v[1], v[2]) },
		func(v []float64, _ float64) []float64 { return []float64{1, v[2], v[1]} },
	}
	specExtraAtmosphericMagnitude = &uSpec{
		[]limit{anyLimit("magnitude"), anyLimit("coefficient"), positiveLimit("airmass")},
		false,
		func(v []float64) (float64, error) { return ExtraAtmosphericMagnitude(v[0], v[1], v[2]) },
		func(v []float64, _ float64) []float64 { return []float64{1, -v[2], -v[1]} },
	}
	specTransmission = &uSpec{
		[]limit{positiveLimit("optical_depth"), positiveLimit("airmass")},
		false,
		func(v []float64) (float64, error) { return Transmission(v[0], v[1]) },
		func(v []float64, x float64) []float64 { return []float64{-v[1] * x, -v[0] * x} },
	}
	specExtinctionFromOpticalDepth = &uSpec{
		[]limit{anyLimit("optical_depth")},
		false,
		func(v []float64) (float64, error) { return ExtinctionFromOpticalDepth(v[0]) },
		func([]float64, float64) []float64 { return []float64{magK} },
	}
	specOpticalDepthFromExtinction = &uSpec{
		[]limit{anyLimit("coefficient")},
		false,
		func(v []float64) (float64, error) { return OpticalDepthFromExtinction(v[0]) },
		func([]float64, float64) []float64 { return []float64{magC} },
	}
	specOpticalDepthPowerLaw = &uSpec{
		[]limit{positiveLimit("tau_ref"), positiveLimit("wavelength"), positiveLimit("wavelength_ref"), anyLimit("exponent")},
		false,
		func(v []float64) (float64, error) { return OpticalDepthPowerLaw(v[0], v[1], v[2], v[3]) },
		func(v []float64, x float64) []float64 {
			l := math.Log(v[1] / v[2])
			return []float64{math.Exp(-(v[3] * l)), -v[3] * x / v[1], v[3] * x / v[2], -l * x}
		},
	}
	specAngstromExponent = &uSpec{
		[]limit{positiveLimit("tau_1"), positiveLimit("wavelength_1"), positiveLimit("tau_2"), positiveLimit("wavelength_2")},
		false,
		func(v []float64) (float64, error) { return AngstromExponent(v[0], v[1], v[2], v[3]) },
		func(v []float64, x float64) []float64 {
			l := math.Log(v[3] / v[1])
			return []float64{1 / (v[0] * l), x / (l * v[1]), -1 / (v[2] * l), -x / (l * v[3])}
		},
	}
	specRayleighOpticalDepth = &uSpec{
		[]limit{positiveLimit("tau_ref"), positiveLimit("wavelength"), positiveLimit("wavelength_ref"), positiveLimit("pressure"), positiveLimit("pressure_ref")},
		false,
		func(v []float64) (float64, error) { return RayleighOpticalDepth(v[0], v[1], v[2], v[3], v[4]) },
		func(v []float64, x float64) []float64 {
			r := v[2] / v[1]
			r4 := (r * r) * (r * r)
			return []float64{(v[3] / v[4]) * r4, -4 * x / v[1], 4 * x / v[2], v[0] * r4 / v[4], -x / v[4]}
		},
	}

	specOzoneColumnFromDobson = &uSpec{
		[]limit{positiveLimit("dobson")},
		true,
		func(v []float64) (float64, error) { return OzoneColumnFromDobson(v[0]) },
		func([]float64, float64) []float64 { return []float64{ozoneDobsonUnit[float64]()} },
	}
	specOzoneOpticalDepth = &uSpec{
		[]limit{positiveLimit("cross_section"), positiveLimit("dobson")},
		true,
		func(v []float64) (float64, error) { return OzoneOpticalDepth(v[0], v[1]) },
		func(v []float64, _ float64) []float64 {
			du := ozoneDobsonUnit[float64]()
			return []float64{v[1] * du, v[0] * du}
		},
	}
	specOzoneExtinctionMagnitude = &uSpec{
		[]limit{positiveLimit("optical_depth"), {name: "airmass", lo: 1, hi: math.Inf(1)}},
		true,
		func(v []float64) (float64, error) { return OzoneExtinctionMagnitude(v[0], v[1]) },
		func(v []float64, _ float64) []float64 { return []float64{magK * v[1], magK * v[0]} },
	}
)

// MagnitudeFromFluxRatioPropagate returns -2.5 log10(ratio) with its gradient; the input is ratio.
// Errors: those of the plain call, BadStdDevError, BadCorrelationError, UnavailableError.
func MagnitudeFromFluxRatioPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specMagnitudeFromFluxRatio.run(value, stdDev, corr)
}

// MagnitudeFromFluxRatioU returns the magnitude difference of a flux ratio with its standard deviation.
func MagnitudeFromFluxRatioU[T Float](ratio Measured[T]) (Uncertain[T], error) {
	x, err := MagnitudeFromFluxRatio(ratio.value)
	return uForm(specMagnitudeFromFluxRatio, x, err, ratio)
}

// FluxRatioFromMagnitudePropagate returns the flux ratio of a magnitude difference with its gradient.
func FluxRatioFromMagnitudePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specFluxRatioFromMagnitude.run(value, stdDev, corr)
}

// FluxRatioFromMagnitudeU returns the flux ratio of a magnitude difference with its standard deviation.
func FluxRatioFromMagnitudeU[T Float](magnitudeDifference Measured[T]) (Uncertain[T], error) {
	x, err := FluxRatioFromMagnitude(magnitudeDifference.value)
	return uForm(specFluxRatioFromMagnitude, x, err, magnitudeDifference)
}

// MagnitudeSumPropagate returns the magnitude of two summed fluxes with its gradient; inputs are magnitude_1, magnitude_2.
// At magnitude_1 = magnitude_2 the slopes are equal on both sides (0.5 each): a corner without a kink.
func MagnitudeSumPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specMagnitudeSum.run(value, stdDev, corr)
}

// MagnitudeSumU returns the magnitude of two summed fluxes with its standard deviation.
func MagnitudeSumU[T Float](magnitude1, magnitude2 Measured[T]) (Uncertain[T], error) {
	x, err := MagnitudeSum(magnitude1.value, magnitude2.value)
	return uForm(specMagnitudeSum, x, err, magnitude1, magnitude2)
}

// DistanceModulusPropagate returns the distance modulus with its gradient; the input is distance_pc.
func DistanceModulusPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specDistanceModulus.run(value, stdDev, corr)
}

// DistanceModulusU returns the distance modulus with its standard deviation.
func DistanceModulusU[T Float](distancePc Measured[T]) (Uncertain[T], error) {
	x, err := DistanceModulus(distancePc.value)
	return uForm(specDistanceModulus, x, err, distancePc)
}

// DistanceFromModulusPropagate returns the distance in parsecs of a modulus with its gradient.
func DistanceFromModulusPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specDistanceFromModulus.run(value, stdDev, corr)
}

// DistanceFromModulusU returns the distance in parsecs of a modulus with its standard deviation.
func DistanceFromModulusU[T Float](modulus Measured[T]) (Uncertain[T], error) {
	x, err := DistanceFromModulus(modulus.value)
	return uForm(specDistanceFromModulus, x, err, modulus)
}

// AbsoluteMagnitudePropagate returns the absolute magnitude with its gradient; inputs are magnitude, distance_pc.
func AbsoluteMagnitudePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specAbsoluteMagnitude.run(value, stdDev, corr)
}

// AbsoluteMagnitudeU returns the absolute magnitude with its standard deviation.
func AbsoluteMagnitudeU[T Float](magnitude, distancePc Measured[T]) (Uncertain[T], error) {
	x, err := AbsoluteMagnitude(magnitude.value, distancePc.value)
	return uForm(specAbsoluteMagnitude, x, err, magnitude, distancePc)
}

// MagnitudePerPixelPropagate returns the magnitude per pixel with its gradient; inputs are surface_brightness, pixel_area.
func MagnitudePerPixelPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specMagnitudePerPixel.run(value, stdDev, corr)
}

// MagnitudePerPixelU returns the magnitude per pixel with its standard deviation.
func MagnitudePerPixelU[T Float](surfaceBrightness, pixelArea Measured[T]) (Uncertain[T], error) {
	x, err := MagnitudePerPixel(surfaceBrightness.value, pixelArea.value)
	return uForm(specMagnitudePerPixel, x, err, surfaceBrightness, pixelArea)
}

// CountRatePropagate returns the count rate with its gradient; inputs are magnitude, zero_point.
func CountRatePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specCountRate.run(value, stdDev, corr)
}

// CountRateU returns the count rate with its standard deviation.
func CountRateU[T Float](magnitude, zeroPoint Measured[T]) (Uncertain[T], error) {
	x, err := CountRate(magnitude.value, zeroPoint.value)
	return uForm(specCountRate, x, err, magnitude, zeroPoint)
}

// SurfaceBrightnessPropagate returns the surface brightness with its gradient; inputs are magnitude, pixel_area.
func SurfaceBrightnessPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specSurfaceBrightness.run(value, stdDev, corr)
}

// SurfaceBrightnessU returns the surface brightness with its standard deviation.
func SurfaceBrightnessU[T Float](magnitude, pixelArea Measured[T]) (Uncertain[T], error) {
	x, err := SurfaceBrightness(magnitude.value, pixelArea.value)
	return uForm(specSurfaceBrightness, x, err, magnitude, pixelArea)
}

// ApparentMagnitudePropagate returns the apparent magnitude with its gradient; inputs are absolute, distance_pc.
func ApparentMagnitudePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specApparentMagnitude.run(value, stdDev, corr)
}

// ApparentMagnitudeU returns the apparent magnitude with its standard deviation.
func ApparentMagnitudeU[T Float](absolute, distancePc Measured[T]) (Uncertain[T], error) {
	x, err := ApparentMagnitude(absolute.value, distancePc.value)
	return uForm(specApparentMagnitude, x, err, absolute, distancePc)
}

// MagnitudeErrorFromSnrPropagate returns the magnitude error of an SNR with its gradient; the input is snr.
func MagnitudeErrorFromSnrPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specMagnitudeErrorFromSnr.run(value, stdDev, corr)
}

// MagnitudeErrorFromSnrU returns the magnitude error of an SNR with its standard deviation.
func MagnitudeErrorFromSnrU[T Float](snr Measured[T]) (Uncertain[T], error) {
	x, err := MagnitudeErrorFromSnr(snr.value)
	return uForm(specMagnitudeErrorFromSnr, x, err, snr)
}

// ObservedMagnitudePropagate returns m + k X with its gradient; inputs are magnitude, coefficient, airmass.
func ObservedMagnitudePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specObservedMagnitude.run(value, stdDev, corr)
}

// ObservedMagnitudeU returns m + k X with its standard deviation.
func ObservedMagnitudeU[T Float](magnitude, coefficient, airmass Measured[T]) (Uncertain[T], error) {
	x, err := ObservedMagnitude(magnitude.value, coefficient.value, airmass.value)
	return uForm(specObservedMagnitude, x, err, magnitude, coefficient, airmass)
}

// ExtraAtmosphericMagnitudePropagate returns m - k X with its gradient; inputs are magnitude, coefficient, airmass.
func ExtraAtmosphericMagnitudePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specExtraAtmosphericMagnitude.run(value, stdDev, corr)
}

// ExtraAtmosphericMagnitudeU returns m - k X with its standard deviation.
func ExtraAtmosphericMagnitudeU[T Float](magnitude, coefficient, airmass Measured[T]) (Uncertain[T], error) {
	x, err := ExtraAtmosphericMagnitude(magnitude.value, coefficient.value, airmass.value)
	return uForm(specExtraAtmosphericMagnitude, x, err, magnitude, coefficient, airmass)
}

// TransmissionPropagate returns exp(-tau X) with its gradient; inputs are optical_depth, airmass.
func TransmissionPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specTransmission.run(value, stdDev, corr)
}

// TransmissionU returns exp(-tau X) with its standard deviation.
func TransmissionU[T Float](opticalDepth, airmass Measured[T]) (Uncertain[T], error) {
	x, err := Transmission(opticalDepth.value, airmass.value)
	return uForm(specTransmission, x, err, opticalDepth, airmass)
}

// ExtinctionFromOpticalDepthPropagate returns mag per airmass with its gradient; the input is optical_depth.
func ExtinctionFromOpticalDepthPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specExtinctionFromOpticalDepth.run(value, stdDev, corr)
}

// ExtinctionFromOpticalDepthU returns mag per airmass with its standard deviation.
func ExtinctionFromOpticalDepthU[T Float](opticalDepth Measured[T]) (Uncertain[T], error) {
	x, err := ExtinctionFromOpticalDepth(opticalDepth.value)
	return uForm(specExtinctionFromOpticalDepth, x, err, opticalDepth)
}

// OpticalDepthFromExtinctionPropagate returns the optical depth with its gradient; the input is coefficient.
func OpticalDepthFromExtinctionPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specOpticalDepthFromExtinction.run(value, stdDev, corr)
}

// OpticalDepthFromExtinctionU returns the optical depth with its standard deviation.
func OpticalDepthFromExtinctionU[T Float](coefficient Measured[T]) (Uncertain[T], error) {
	x, err := OpticalDepthFromExtinction(coefficient.value)
	return uForm(specOpticalDepthFromExtinction, x, err, coefficient)
}

// OpticalDepthPowerLawPropagate returns the power-law optical depth with its gradient;
// inputs are tau_ref, wavelength, wavelength_ref, exponent.
func OpticalDepthPowerLawPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specOpticalDepthPowerLaw.run(value, stdDev, corr)
}

// OpticalDepthPowerLawU returns the power-law optical depth with its standard deviation.
func OpticalDepthPowerLawU[T Float](tauRef, wavelength, wavelengthRef, exponent Measured[T]) (Uncertain[T], error) {
	x, err := OpticalDepthPowerLaw(tauRef.value, wavelength.value, wavelengthRef.value, exponent.value)
	return uForm(specOpticalDepthPowerLaw, x, err, tauRef, wavelength, wavelengthRef, exponent)
}

// AngstromExponentPropagate returns the Angstrom exponent with its gradient;
// inputs are tau_1, wavelength_1, tau_2, wavelength_2.
func AngstromExponentPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specAngstromExponent.run(value, stdDev, corr)
}

// AngstromExponentU returns the Angstrom exponent with its standard deviation.
func AngstromExponentU[T Float](tau1, wavelength1, tau2, wavelength2 Measured[T]) (Uncertain[T], error) {
	x, err := AngstromExponent(tau1.value, wavelength1.value, tau2.value, wavelength2.value)
	return uForm(specAngstromExponent, x, err, tau1, wavelength1, tau2, wavelength2)
}

// RayleighOpticalDepthPropagate returns the Rayleigh optical depth with its gradient;
// inputs are tau_ref, wavelength, wavelength_ref, pressure, pressure_ref.
func RayleighOpticalDepthPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specRayleighOpticalDepth.run(value, stdDev, corr)
}

// RayleighOpticalDepthU returns the Rayleigh optical depth with its standard deviation.
func RayleighOpticalDepthU[T Float](tauRef, wavelength, wavelengthRef, pressure, pressureRef Measured[T]) (Uncertain[T], error) {
	x, err := RayleighOpticalDepth(tauRef.value, wavelength.value, wavelengthRef.value, pressure.value, pressureRef.value)
	return uForm(specRayleighOpticalDepth, x, err, tauRef, wavelength, wavelengthRef, pressure, pressureRef)
}

// OzoneColumnFromDobsonPropagate returns the ozone column in molecules per cm^2 with its gradient; the input is dobson.
func OzoneColumnFromDobsonPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specOzoneColumnFromDobson.run(value, stdDev, corr)
}

// OzoneColumnFromDobsonU returns the ozone column in molecules per cm^2 with its standard deviation.
func OzoneColumnFromDobsonU[T Float](dobson Measured[T]) (Uncertain[T], error) {
	x, err := OzoneColumnFromDobson(dobson.value)
	return uForm(specOzoneColumnFromDobson, x, err, dobson)
}

// OzoneOpticalDepthPropagate returns the ozone optical depth with its gradient; inputs are cross_section, dobson.
func OzoneOpticalDepthPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specOzoneOpticalDepth.run(value, stdDev, corr)
}

// OzoneOpticalDepthU returns the ozone optical depth with its standard deviation.
func OzoneOpticalDepthU[T Float](crossSection, dobson Measured[T]) (Uncertain[T], error) {
	x, err := OzoneOpticalDepth(crossSection.value, dobson.value)
	return uForm(specOzoneOpticalDepth, x, err, crossSection, dobson)
}

// OzoneExtinctionMagnitudePropagate returns the ozone extinction in mag with its gradient; inputs are optical_depth, airmass.
func OzoneExtinctionMagnitudePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specOzoneExtinctionMagnitude.run(value, stdDev, corr)
}

// OzoneExtinctionMagnitudeU returns the ozone extinction in mag with its standard deviation.
func OzoneExtinctionMagnitudeU[T Float](opticalDepth, airmass Measured[T]) (Uncertain[T], error) {
	x, err := OzoneExtinctionMagnitude(opticalDepth.value, airmass.value)
	return uForm(specOzoneExtinctionMagnitude, x, err, opticalDepth, airmass)
}
