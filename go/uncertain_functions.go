package astroobs

import "math"

// The U and Propagate forms of the airmass, chapman and seeing functions. Value bits are those of the plain call;
// the standard deviation comes from the exact partial derivatives, calculated in float64.

var (
	zenithLimit = limit{"zenith", 0, math.Pi / 2}
	ratioLimit  = limit{"radius_ratio", 0, math.Inf(1)}
)

func positiveLimit(name string) limit { return limit{name, 0, math.Inf(1)} }

func checkLen(value, stdDev []float64, n int) error {
	if len(value) != n || len(stdDev) != n {
		return &InvalidInputError{Name: "value", Reason: "the slices must have one element per input"}
	}
	return nil
}

// clampZenith keeps a float32 zenith just above pi/2 inside the float64 range, as the plain call accepts it.
func clampZenith[T Float](z T) float64 { return math.Min(float64(z), math.Pi/2) }

// finish runs the plain call in T, the float64 propagation and the one rounding of the standard deviation.
func finish[T Float](x T, p Propagated[float64], err error) (Uncertain[T], error) {
	if err != nil {
		return Uncertain[T]{}, err
	}
	return narrowUncertain(x, p.Output)
}

// AirmassPlaneParallelPropagate returns sec(zenith) with its gradient; value and stdDev have one element, corr is nil or 1x1.
// Errors: those of the plain call, BadStdDevError, BadCorrelationError, UnavailableError.
func AirmassPlaneParallelPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	if err := checkLen(value, stdDev, 1); err != nil {
		return Propagated[float64]{}, err
	}
	x, err := AirmassPlaneParallel(value[0])
	if err != nil {
		return Propagated[float64]{}, err
	}
	c := math.Cos(value[0])
	return propagateCore([]limit{zenithLimit}, nil, x, []float64{math.Sin(value[0]) / (c * c)}, value, stdDev, corr, false)
}

// AirmassPlaneParallelU returns sec(zenith) with its standard deviation.
func AirmassPlaneParallelU[T Float](zenith Measured[T]) (Uncertain[T], error) {
	x, err := AirmassPlaneParallel(zenith.value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	p, err := AirmassPlaneParallelPropagate([]float64{clampZenith(zenith.value)}, []float64{float64(zenith.stdDev)}, nil)
	return finish(x, p, err)
}

// AirmassSphericalPropagate returns the uniform-shell airmass with its gradient; inputs are zenith, radius_ratio.
func AirmassSphericalPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	if err := checkLen(value, stdDev, 2); err != nil {
		return Propagated[float64]{}, err
	}
	x, err := AirmassSpherical(value[0], value[1])
	if err != nil {
		return Propagated[float64]{}, err
	}
	s, c, r := math.Sin(value[0]), math.Cos(value[0]), value[1]
	root := math.Hypot(r*c, math.Sqrt(2*r+1))
	w := r*c*c + 1
	var dr float64
	if c >= 0 {
		dr = s * s / (root * (w + c*root))
	} else {
		dr = w/root - c
	}
	return propagateCore([]limit{zenithLimit, ratioLimit}, nil, x, []float64{r * x * s / root, dr}, value, stdDev, corr, false)
}

// AirmassSphericalU returns the uniform-shell airmass with its standard deviation.
func AirmassSphericalU[T Float](zenith, radiusRatio Measured[T]) (Uncertain[T], error) {
	x, err := AirmassSpherical(zenith.value, radiusRatio.value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	p, err := AirmassSphericalPropagate([]float64{clampZenith(zenith.value), float64(radiusRatio.value)},
		[]float64{float64(zenith.stdDev), float64(radiusRatio.stdDev)}, nil)
	return finish(x, p, err)
}

// chapmanGradient sums the derivative integrals of AirmassExponential on a fixed grid in float64.
func chapmanGradient(zenith, r float64) []float64 {
	c, sn := math.Cos(zenith), math.Sin(zenith)
	halfPi := math.Pi / 2
	var dr, dc float64
	const step = 1.0 / 32.0
	for k := -192; k <= 192; k++ {
		u := float64(k) * step
		s := math.Exp(halfPi * math.Sinh(u))
		w := s * halfPi * math.Cosh(u) * step
		rho := math.Hypot(r+s*c, s*sn)
		h := s * (s + 2*r*c) / (rho + r)
		e := math.Exp(-h) * w
		if !finite64(e) {
			continue
		}
		dr -= e * (-s * s * sn * sn / (rho * (r + s*c + rho)))
		dc -= e * (r * s / rho)
	}
	return []float64{-dc * sn, dr}
}

// AirmassExponentialPropagate returns the exponential-atmosphere airmass with its gradient; inputs are zenith, radius_ratio.
func AirmassExponentialPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	if err := checkLen(value, stdDev, 2); err != nil {
		return Propagated[float64]{}, err
	}
	x, err := AirmassExponential(value[0], value[1])
	if err != nil {
		return Propagated[float64]{}, err
	}
	return propagateCore([]limit{zenithLimit, ratioLimit}, nil, x, chapmanGradient(value[0], value[1]), value, stdDev, corr, false)
}

// AirmassExponentialU returns the exponential-atmosphere airmass with its standard deviation.
func AirmassExponentialU[T Float](zenith, radiusRatio Measured[T]) (Uncertain[T], error) {
	x, err := AirmassExponential(zenith.value, radiusRatio.value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	p, err := AirmassExponentialPropagate([]float64{clampZenith(zenith.value), float64(radiusRatio.value)},
		[]float64{float64(zenith.stdDev), float64(radiusRatio.stdDev)}, nil)
	return finish(x, p, err)
}

// DawesLimitPropagate returns the Dawes limit with its gradient; the input is aperture.
func DawesLimitPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return dawesCore(value, stdDev, corr, false)
}

func dawesCore(value, stdDev []float64, corr [][]float64, tolerant bool) (Propagated[float64], error) {
	if err := checkLen(value, stdDev, 1); err != nil {
		return Propagated[float64]{}, err
	}
	x, err := DawesLimit(value[0])
	if err != nil {
		return Propagated[float64]{}, err
	}
	return propagateCore([]limit{positiveLimit("aperture")}, []string{"no single finite slope with respect to aperture"},
		x, []float64{-x / value[0]}, value, stdDev, corr, tolerant)
}

// DawesLimitU returns the Dawes limit with its standard deviation.
func DawesLimitU[T Float](aperture Measured[T]) (Uncertain[T], error) {
	x, err := DawesLimit(aperture.value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	p, err := dawesCore([]float64{float64(aperture.value)}, []float64{float64(aperture.stdDev)}, nil, true)
	return finish(x, p, err)
}

// SeeingFWHMFriedPropagate returns the Fried seeing FWHM with its gradient; inputs are wavelength, r0.
func SeeingFWHMFriedPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return friedCore(value, stdDev, corr, false)
}

func friedCore(value, stdDev []float64, corr [][]float64, tolerant bool) (Propagated[float64], error) {
	if err := checkLen(value, stdDev, 2); err != nil {
		return Propagated[float64]{}, err
	}
	x, err := SeeingFWHMFried(value[0], value[1])
	if err != nil {
		return Propagated[float64]{}, err
	}
	l, r0 := value[0], value[1]
	return propagateCore([]limit{positiveLimit("wavelength"), positiveLimit("r0")},
		[]string{"no single finite slope with respect to wavelength", "no single finite slope with respect to r0"},
		x, []float64{0.98 / r0, -0.98 * l / (r0 * r0)}, value, stdDev, corr, tolerant)
}

// SeeingFWHMFriedU returns the Fried seeing FWHM with its standard deviation.
func SeeingFWHMFriedU[T Float](wavelength, r0 Measured[T]) (Uncertain[T], error) {
	x, err := SeeingFWHMFried(wavelength.value, r0.value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	p, err := friedCore([]float64{float64(wavelength.value), float64(r0.value)},
		[]float64{float64(wavelength.stdDev), float64(r0.stdDev)}, nil, true)
	return finish(x, p, err)
}

// SeeingFWHMPowerPropagate returns the scaled seeing FWHM with its gradient; inputs are fwhm_ref, wavelength, reference_wavelength.
func SeeingFWHMPowerPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return powerCore(value, stdDev, corr, false)
}

func powerCore(value, stdDev []float64, corr [][]float64, tolerant bool) (Propagated[float64], error) {
	if err := checkLen(value, stdDev, 3); err != nil {
		return Propagated[float64]{}, err
	}
	x, err := SeeingFWHMPower(value[0], value[1], value[2])
	if err != nil {
		return Propagated[float64]{}, err
	}
	f, l, lr := value[0], value[1], value[2]
	return propagateCore([]limit{positiveLimit("fwhm_ref"), positiveLimit("wavelength"), positiveLimit("reference_wavelength")},
		[]string{"no single finite slope with respect to fwhm_ref", "no single finite slope with respect to wavelength", "no single finite slope with respect to reference_wavelength"},
		x, []float64{x / f, -x / (5 * l), x / (5 * lr)}, value, stdDev, corr, tolerant)
}

// SeeingFWHMPowerU returns the scaled seeing FWHM with its standard deviation.
func SeeingFWHMPowerU[T Float](fwhmRef, wavelength, referenceWavelength Measured[T]) (Uncertain[T], error) {
	x, err := SeeingFWHMPower(fwhmRef.value, wavelength.value, referenceWavelength.value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	p, err := powerCore([]float64{float64(fwhmRef.value), float64(wavelength.value), float64(referenceWavelength.value)},
		[]float64{float64(fwhmRef.stdDev), float64(wavelength.stdDev), float64(referenceWavelength.stdDev)}, nil, true)
	return finish(x, p, err)
}
