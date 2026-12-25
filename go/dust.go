package astroobs

import "math"

// CcmCurve holds the coefficients of a Cardelli, Clayton and Mathis type curve.
type CcmCurve struct {
	IrA, IrB, IrPower float64
	OptA, OptB        [9]float64
	UvA, UvB          [7]float64
	FuvA, FuvB        [4]float64
	RV, RVStdDev      float64
}

// CalzettiCurve holds the coefficients of the Calzetti et al. 2000 curve.
type CalzettiCurve struct {
	Scale                            float64
	Red                              [2]float64
	Blue                             [4]float64
	LambdaMin, LambdaJoin, LambdaMax float64
	RV, RVStdDev                     float64
}

// UvCurve holds the coefficients of a far-UV fit with a Drude bump.
type UvCurve struct {
	C1, C2, C3, C4, X0, Gamma float64
	FForm                     [3]float64
	RV, RVStdDev              float64
}

// DustCurve is a curve record: CcmCurve, CalzettiCurve or UvCurve.
type DustCurve interface {
	ratio(wavelengthUm, rV float64) (float64, error)
}

// SmcBarG03 holds the numbers of its source.
//
// cited: Gordon et al. 2003, Table A3 row SMC Bar average, and Section 3.3
var SmcBarG03 = UvCurve{
	C1: -4.959, C2: 2.264, C3: 0.389, C4: 0.461, X0: 4.600, Gamma: 1.000,
	FForm: [3]float64{0.5392, 0.05644, 5.9}, RV: 2.74, RVStdDev: 0.13,
}

// Ccm89 holds the numbers of its source.
//
// cited: Cardelli, Clayton & Mathis 1989, Eq. 1 to 5
var Ccm89 = CcmCurve{
	IrA: 0.574, IrB: -0.527, IrPower: 1.61,
	OptA: [9]float64{1.0, 0.17699, -0.50447, -0.02427, 0.72085, 0.01979, -0.77530, 0.32999, 0.0},
	OptB: [9]float64{0.0, 1.41338, 2.28305, 1.07233, -5.38434, -0.62251, 5.30260, -2.09002, 0.0},
	UvA:  [7]float64{1.752, -0.316, -0.104, 4.67, 0.341, -0.04473, -0.009_779},
	UvB:  [7]float64{-3.090, 1.825, 1.206, 4.62, 0.263, 0.2130, 0.1207},
	FuvA: [4]float64{-1.073, -0.628, 0.137, -0.070},
	FuvB: [4]float64{13.670, 4.257, -0.420, 0.374},
	RV:   3.1, RVStdDev: 0.0,
}

// Ccm89ODonnell94 holds the numbers of its source.
//
// cited: O'Donnell 1994, Section 2, as the doc of the item gives
var Ccm89ODonnell94 = func() CcmCurve {
	c := Ccm89
	c.OptA = [9]float64{1.0, 0.104, -0.609, 0.701, 1.137, -1.718, -0.827, 1.647, -0.505}
	c.OptB = [9]float64{0.0, 1.952, 2.908, -3.989, -7.985, 11.102, 5.491, -10.805, 3.347}
	return c
}()

// Calzetti00 holds the numbers of its source.
//
// cited: Calzetti et al. 2000, Eq. 4 and 5
var Calzetti00 = CalzettiCurve{
	Scale: 2.659, Red: [2]float64{-1.857, 1.040}, Blue: [4]float64{-2.156, 1.509, -0.198, 0.011},
	LambdaMin: 0.12, LambdaJoin: 0.63, LambdaMax: 2.20, RV: 4.05, RVStdDev: 0.80,
}

// StellarToNebularCalzetti00 holds the numbers of its source.
//
// cited: Calzetti et al. 2000, Eq. 3
const StellarToNebularCalzetti00 = 0.44

// StellarToNebularCalzetti00StdDev holds the numbers of its source.
//
// cited: Calzetti et al. 2000, Eq. 3
const StellarToNebularCalzetti00StdDev = 0.03

func horner(c []float64, t float64) float64 {
	acc := 0.0
	for i := len(c) - 1; i >= 0; i-- {
		acc = acc*t + c[i]
	}
	return acc
}

func ccmUvPart(c *[7]float64, x float64) float64 {
	c0, c1, amp, x0, w2, f2, f3 := c[0], c[1], c[2], c[3], c[4], c[5], c[6]
	d := x - x0
	base := c0 + c1*x + amp/(d*d+w2)
	// cited: Cardelli, Clayton & Mathis 1989, Eq. 1 to 5 (as the doc of Ccm89)
	if x >= 5.9 {
		u := x - 5.9 // cited: Cardelli, Clayton & Mathis 1989, Eq. 1 to 5 (as the doc of Ccm89)
		return base + u*u*(f2+f3*u)
	}
	return base
}

func (c CcmCurve) ratio(wavelengthUm, rV float64) (float64, error) {
	x := 1.0 / wavelengthUm
	// cited: Cardelli, Clayton & Mathis 1989, Eq. 1 to 5 (as the doc of Ccm89)
	if !(x >= 0.3 && x <= 10.0) {
		return 0, &InvalidInputError{Name: "wavelength_um", Reason: "must give x = 1/wavelength in 0.3 to 10 per micron"}
	}
	var a, b float64
	switch {
	case x < 1.1:
		p := math.Pow(x, c.IrPower)
		a, b = c.IrA*p, c.IrB*p
	case x <= 3.3:
		y := x - 1.82 // cited: Cardelli, Clayton & Mathis 1989, Eq. 1 to 5 (as the doc of Ccm89)
		a, b = horner(c.OptA[:], y), horner(c.OptB[:], y)
	case x <= 8.0:
		a, b = ccmUvPart(&c.UvA, x), ccmUvPart(&c.UvB, x)
	default:
		u := x - 8.0
		a, b = horner(c.FuvA[:], u), horner(c.FuvB[:], u)
	}
	return a + b/rV, nil
}

func (c UvCurve) ratio(wavelengthUm, rV float64) (float64, error) {
	x := 1.0 / wavelengthUm
	// cited: lower limit 3.3 is a choice of this library; upper limit 8.4 Gordon et al. 2003, Section 3.3
	if !(x >= 3.3 && x < 8.4) {
		return 0, &InvalidInputError{Name: "wavelength_um", Reason: "must give x = 1/wavelength in 3.3 to 8.4 per micron"}
	}
	f2, f3, start := c.FForm[0], c.FForm[1], c.FForm[2]
	x2 := x * x
	d := x2 / ((x2-c.X0*c.X0)*(x2-c.X0*c.X0) + x2*c.Gamma*c.Gamma)
	f := 0.0
	if x >= start {
		u := x - start
		f = u * u * (f2 + f3*u)
	}
	e := c.C1 + c.C2*x + c.C3*d + c.C4*f
	return 1.0 + e/rV, nil
}

func (c CalzettiCurve) ratio(wl, rV float64) (float64, error) {
	if !(wl >= c.LambdaMin && wl <= c.LambdaMax) {
		return 0, &InvalidInputError{Name: "wavelength_um", Reason: "must be in 0.12 to 2.20 micron"}
	}
	inv := 1.0 / wl
	var poly float64
	if wl >= c.LambdaJoin {
		poly = horner(c.Red[:], inv)
	} else {
		poly = horner(c.Blue[:], inv)
	}
	return (c.Scale*poly + rV) / rV, nil
}

// DustExtinctionRatio returns A(lambda)/A(V), dimensionless, for a curve at a wavelength in micron and ratio rV.
// InvalidInputError names wavelength_um or r_v (not finite and above 0) or a wavelength outside the curve;
// NoValueError means a nonfinite result.
func DustExtinctionRatio[T Float](curve DustCurve, wavelengthUm, rV T) (T, error) {
	if err := firstExtinctionError(checkPositive("wavelength_um", wavelengthUm), checkPositive("r_v", rV)); err != nil {
		return 0, err
	}
	r, err := curve.ratio(float64(wavelengthUm), float64(rV))
	if err != nil {
		return 0, err
	}
	return value(T(r))
}

// DustExtinctionCoefficient returns k = R_V A(lambda)/A(V), the extinction per unit E(B-V), with the errors of DustExtinctionRatio.
func DustExtinctionCoefficient[T Float](curve DustCurve, wavelengthUm, rV T) (T, error) {
	r, err := DustExtinctionRatio(curve, wavelengthUm, rV)
	if err != nil {
		return 0, err
	}
	return value(rV * r)
}

// DustExtinctionMagnitude returns k E(B-V) in mag; colourExcess is in mag.
// Errors are those of DustExtinctionRatio, then InvalidInputError for a nonfinite colour_excess.
func DustExtinctionMagnitude[T Float](curve DustCurve, wavelengthUm, rV, colourExcess T) (T, error) {
	k, err := DustExtinctionCoefficient(curve, wavelengthUm, rV)
	if err != nil {
		return 0, err
	}
	if err := checkFinite("colour_excess", colourExcess); err != nil {
		return 0, err
	}
	return value(k * colourExcess)
}

// FluxCorrectedForExtinction returns flux 10^(2/5 extinctionMagnitude); the magnitude is in mag.
// InvalidInputError names the first nonfinite input; NoValueError means a nonfinite result.
func FluxCorrectedForExtinction[T Float](flux, extinctionMagnitude T) (T, error) {
	if err := firstExtinctionError(checkFinite("flux", flux), checkFinite("extinction_magnitude", extinctionMagnitude)); err != nil {
		return 0, err
	}
	return value(T(float64(flux) * math.Pow(10.0, (2.0/5.0)*float64(extinctionMagnitude))))
}

// ColourExcessFromLineRatio returns 5/2 log10(observed/intrinsic) / (kDenominator - kNumerator) in mag.
// InvalidInputError names the first bad input; NoValueError means equal k values or a nonfinite result.
func ColourExcessFromLineRatio[T Float](observedRatio, intrinsicRatio, kNumerator, kDenominator T) (T, error) {
	if err := firstExtinctionError(
		checkPositive("observed_ratio", observedRatio), checkPositive("intrinsic_ratio", intrinsicRatio),
		checkFinite("k_numerator", kNumerator), checkFinite("k_denominator", kDenominator)); err != nil {
		return 0, err
	}
	dk := float64(kDenominator) - float64(kNumerator)
	if dk == 0.0 {
		return 0, &NoValueError{Reason: "k_numerator equals k_denominator"}
	}
	return value(T(2.5 * math.Log10(float64(observedRatio)/float64(intrinsicRatio)) / dk))
}

// StellarColourExcess returns the nebular colour excess times stellarToNebular, in mag.
// InvalidInputError names nonfinite nebular_colour_excess or a stellar_to_nebular that is not above 0.
func StellarColourExcess[T Float](nebularColourExcess, stellarToNebular T) (T, error) {
	if err := firstExtinctionError(checkFinite("nebular_colour_excess", nebularColourExcess), checkPositive("stellar_to_nebular", stellarToNebular)); err != nil {
		return 0, err
	}
	return value(nebularColourExcess * stellarToNebular)
}
