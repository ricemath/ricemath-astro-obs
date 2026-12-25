package astroobs

import "math"

// SpeedOfLightKmS is the speed of light in km/s.
const SpeedOfLightKmS = 299_792_458.0 / 1000.0

const (
	cMS           = 299_792_458.0
	auM           = 149_597_870_700.0
	minWavelength = 2000.0
	maxSteps      = 20
)

// AirFormula is the form of a refractivity set: VacuumTwoTerm or AirInversePowers.
type AirFormula interface {
	refractivity(lUm float64) float64
}

// VacuumTwoTerm gives n-1 = a + b1/(c1-s) + b2/(c2-s) from the vacuum wavelength, s = 1/lambda^2 (micron).
type VacuumTwoTerm struct{ A, B1, C1, B2, C2 float64 }

// AirInversePowers gives n-1 = a0 + a2 s + a4 s^2 from the air wavelength.
type AirInversePowers struct{ A0, A2, A4 float64 }

func (f VacuumTwoTerm) refractivity(lUm float64) float64 {
	s := 1.0 / (lUm * lUm)
	return f.A + f.B1/(f.C1-s) + f.B2/(f.C2-s)
}

func (f AirInversePowers) refractivity(lUm float64) float64 {
	s := 1.0 / (lUm * lUm)
	return f.A0 + f.A2*s + f.A4*s*s
}

// AirIndexSet is a set of refractivity constants with its limits in angstrom.
type AirIndexSet struct {
	Key, Citation      string
	ValidMin, ValidMax float64
	Formula            AirFormula
}

// AirCiddor1996 holds the numbers of its source.
//
// cited: Shetrone et al. 2015, Table 10 (Ciddor 1996), as the doc of the item gives
var AirCiddor1996 = AirIndexSet{
	Key:      "ciddor1996",
	Citation: "Shetrone et al. 2015, arXiv:1502.04080, Appendix A, Eq. A1, Table 10 (Ciddor 1996)",
	ValidMin: 2300.0, ValidMax: 17000.0,
	Formula: VacuumTwoTerm{A: 0.0, B1: 5.792_105e-2, C1: 238.0185, B2: 1.67917e-3, C2: 57.362},
}

// AirPeckReeder holds the numbers of its source.
//
// cited: Shetrone et al. 2015, Table 10 (Peck & Reeder 1972), as the doc of the item gives
var AirPeckReeder = AirIndexSet{
	Key:      "peck_reeder1972",
	Citation: "Shetrone et al. 2015, arXiv:1502.04080, Appendix A, Eq. A1, Table 10 (Peck & Reeder 1972)",
	ValidMin: 2300.0, ValidMax: 17000.0,
	Formula: VacuumTwoTerm{A: 0.0, B1: 5.791_817e-2, C1: 238.0185, B2: 1.67909e-3, C2: 57.362},
}

// AirEdlen1953 holds the numbers of its source.
//
// cited: Shetrone et al. 2015, Table 10 (Edlen 1953), as the doc of the item gives
var AirEdlen1953 = AirIndexSet{
	Key:      "edlen1953",
	Citation: "Shetrone et al. 2015, arXiv:1502.04080, Appendix A, Eq. A1, Table 10 (Edlen 1953)",
	ValidMin: math.Inf(-1), ValidMax: math.Inf(1),
	Formula: VacuumTwoTerm{A: 6.4328e-5, B1: 2.94981e-2, C1: 146.0, B2: 2.5540e-4, C2: 41.0},
}

// AirIugg1999 holds the numbers of its source.
//
// cited: Greisen et al. 2006, Eq. 65 (IUGG 1999), as the doc of the item gives
var AirIugg1999 = AirIndexSet{
	Key:      "iugg1999",
	Citation: "Greisen et al. 2006, arXiv:astro-ph/0507293, Eq. 65 (IUGG 1999)",
	ValidMin: 2000.0, ValidMax: math.Inf(1),
	Formula: AirInversePowers{A0: 287.6155e-6, A2: 1.62887e-6, A4: 0.01360e-6},
}

// VelocityConvention names the Doppler convention of a velocity.
type VelocityConvention int

// The three conventions.
const (
	Radio VelocityConvention = iota
	Optical
	Relativistic
)

func checkConvention(c VelocityConvention) error {
	return invalidUnless("convention", c >= Radio && c <= Relativistic, "must be Radio, Optical or Relativistic")
}

func checkAirWavelength(name string, w float64) error {
	return firstExtinctionError(checkFinite(name, w), invalidUnless(name, w >= minWavelength, "must be at least 2000 angstrom"))
}

func checkedRefractivity(set *AirIndexSet, lAngstrom float64) (float64, error) {
	r := set.Formula.refractivity(lAngstrom / 1e4)
	if isFinite(r) && r >= 0.0 {
		return r, nil
	}
	return 0, &NoValueError{Reason: "the refractivity of the set is not finite or is below 0"}
}

func iterate(start float64, f func(float64) (float64, error)) (float64, error) {
	x := start
	for range maxSteps {
		next, err := f(x)
		if err != nil {
			return 0, err
		}
		done := math.Abs(next-x) <= 4.0*0x1p-52*math.Abs(next)
		x = next
		if done {
			return x, nil
		}
	}
	return 0, &NoValueError{Reason: "the iteration did not converge in 20 steps"}
}

func airFromVacuum(set *AirIndexSet, vac float64) (float64, error) {
	if _, ok := set.Formula.(VacuumTwoTerm); ok {
		r, err := checkedRefractivity(set, vac)
		if err != nil {
			return 0, err
		}
		return vac / (1.0 + r), nil
	}
	return iterate(vac, func(air float64) (float64, error) {
		r, err := checkedRefractivity(set, air)
		return vac / (1.0 + r), err
	})
}

func specValue[T Float](v float64) (T, error) { return value(T(v)) }

// AirRefractivity returns n - 1, dimensionless, of air for a vacuum wavelength in angstrom (at least 2000).
// InvalidInputError names vacuum_wavelength; NoValueError means a refractivity that is nonfinite or below 0.
func AirRefractivity[T Float](set *AirIndexSet, vacuumWavelength T) (T, error) {
	w := float64(vacuumWavelength)
	if err := checkAirWavelength("vacuum_wavelength", w); err != nil {
		return 0, err
	}
	l := w
	if _, ok := set.Formula.(AirInversePowers); ok {
		air, err := airFromVacuum(set, w)
		if err != nil {
			return 0, err
		}
		l = air
	}
	r, err := checkedRefractivity(set, l)
	if err != nil {
		return 0, err
	}
	return specValue[T](r)
}

// AirWavelengthFromVacuum returns the air wavelength in angstrom for a vacuum wavelength in angstrom.
// Errors are those of AirRefractivity; NoValueError also means no convergence in 20 steps.
func AirWavelengthFromVacuum[T Float](set *AirIndexSet, vacuumWavelength T) (T, error) {
	w := float64(vacuumWavelength)
	if err := checkAirWavelength("vacuum_wavelength", w); err != nil {
		return 0, err
	}
	r, err := airFromVacuum(set, w)
	if err != nil {
		return 0, err
	}
	return specValue[T](r)
}

// VacuumWavelengthFromAir returns the vacuum wavelength in angstrom for an air wavelength in angstrom.
// InvalidInputError names air_wavelength; NoValueError as for AirWavelengthFromVacuum.
func VacuumWavelengthFromAir[T Float](set *AirIndexSet, airWavelength T) (T, error) {
	w := float64(airWavelength)
	if err := checkAirWavelength("air_wavelength", w); err != nil {
		return 0, err
	}
	if _, ok := set.Formula.(AirInversePowers); ok {
		r, err := checkedRefractivity(set, w)
		if err != nil {
			return 0, err
		}
		return specValue[T](w * (1.0 + r))
	}
	x, err := iterate(w, func(vac float64) (float64, error) {
		r, err := checkedRefractivity(set, vac)
		return w * (1.0 + r), err
	})
	if err != nil {
		return 0, err
	}
	return specValue[T](x)
}

// VelocityFromRedshift returns the velocity in km/s of a redshift (above -1) in a convention.
// InvalidInputError names redshift; NoValueError means a nonfinite result.
func VelocityFromRedshift[T Float](convention VelocityConvention, redshift T) (T, error) {
	if err := firstExtinctionError(checkConvention(convention), checkFinite("redshift", redshift), invalidUnless("redshift", redshift > -1.0, "must be above -1")); err != nil {
		return 0, err
	}
	z := float64(redshift)
	var beta float64
	switch convention {
	case Radio:
		beta = z / (1.0 + z)
	case Optical:
		beta = z
	case Relativistic:
		u := 1.0 + z
		if u > 2.0 {
			w := 1.0 / (u * u)
			beta = (1.0 - w) / (1.0 + w)
		} else {
			beta = z * (2.0 + z) / (u*u + 1.0)
		}
	}
	return specValue[T](SpeedOfLightKmS * beta)
}

// RedshiftFromVelocity returns the redshift (dimensionless) of a velocity in km/s in a convention.
// InvalidInputError names velocity_km_s (nonfinite or not below the speed of light); NoValueError means a nonfinite result.
func RedshiftFromVelocity[T Float](convention VelocityConvention, velocityKmS T) (T, error) {
	if err := firstExtinctionError(checkConvention(convention), checkFinite("velocity_km_s", velocityKmS)); err != nil {
		return 0, err
	}
	b := float64(velocityKmS) / SpeedOfLightKmS
	var z float64
	switch convention {
	case Radio:
		if b >= 1.0 {
			return 0, &InvalidInputError{Name: "velocity_km_s", Reason: "must be below the speed of light"}
		}
		z = b / (1.0 - b)
	case Optical:
		if b <= -1.0 {
			return 0, &InvalidInputError{Name: "velocity_km_s", Reason: "must be above minus the speed of light"}
		}
		z = b
	case Relativistic:
		if math.Abs(b) >= 1.0 {
			return 0, &InvalidInputError{Name: "velocity_km_s", Reason: "must be smaller than the speed of light in size"}
		}
		z = math.Expm1((math.Log1p(b) - math.Log1p(-b)) / 2.0)
	}
	return specValue[T](z)
}

// VelocityFromWavelength returns the velocity in km/s of an observed wavelength against a rest wavelength (same unit).
// InvalidInputError names wavelength or rest_wavelength; NoValueError means a nonfinite result.
func VelocityFromWavelength[T Float](convention VelocityConvention, wavelength, restWavelength T) (T, error) {
	if err := firstExtinctionError(checkConvention(convention), checkPositive("wavelength", wavelength), checkPositive("rest_wavelength", restWavelength)); err != nil {
		return 0, err
	}
	w, r := float64(wavelength), float64(restWavelength)
	d := w - r
	var beta float64
	switch convention {
	case Radio:
		beta = d / w
	case Optical:
		beta = d / r
	case Relativistic:
		m := r
		if w > r {
			m = w
		}
		a, b := w/m, r/m
		beta = (d / m) * (a + b) / (a*a + b*b)
	}
	return specValue[T](SpeedOfLightKmS * beta)
}

// LineWidthKmS returns the width of a line in km/s from a width and a wavelength in the same unit.
// InvalidInputError names width (negative or nonfinite) or wavelength; NoValueError means a nonfinite result.
func LineWidthKmS[T Float](width, wavelength T) (T, error) {
	if err := firstExtinctionError(checkFinite("width", width), invalidUnless("width", width >= 0, "must be 0 or above"), checkPositive("wavelength", wavelength)); err != nil {
		return 0, err
	}
	return specValue[T](SpeedOfLightKmS * float64(width) / float64(wavelength))
}

// LineWidthIntrinsic returns sqrt(observed^2 - instrumental^2) in the unit of the widths.
// InvalidInputError names observed_width or instrumental_width; NoValueError means instrumental above observed.
func LineWidthIntrinsic[T Float](observedWidth, instrumentalWidth T) (T, error) {
	if err := firstExtinctionError(checkPositive("observed_width", observedWidth), checkFinite("instrumental_width", instrumentalWidth),
		invalidUnless("instrumental_width", instrumentalWidth >= 0, "must be 0 or above")); err != nil {
		return 0, err
	}
	if instrumentalWidth > observedWidth {
		return 0, &NoValueError{Reason: "the instrumental width is above the observed width"}
	}
	o, i := float64(observedWidth), float64(instrumentalWidth)
	return specValue[T](math.Sqrt((o - i) * (o + i)))
}

// KCorrectionPowerLaw returns the K correction in mag of a power-law spectrum: -5/2 (1+index) log10(1+z).
// InvalidInputError names redshift (above -1) or spectral_index; NoValueError means a nonfinite result.
func KCorrectionPowerLaw[T Float](redshift, spectralIndex T) (T, error) {
	if err := firstExtinctionError(checkFinite("redshift", redshift), invalidUnless("redshift", redshift > -1.0, "must be above -1"), checkFinite("spectral_index", spectralIndex)); err != nil {
		return 0, err
	}
	return specValue[T](-2.5 * (1.0 + float64(spectralIndex)) * math.Log1p(float64(redshift)) * math.Log10E)
}

// Log10NuLNu returns log10 of nu L_nu in erg/s from a flux density in Jy, a wavelength in angstrom and a luminosity distance in pc.
// InvalidInputError names the first input that is not finite and above 0; NoValueError means a nonfinite result.
func Log10NuLNu[T Float](fluxDensityJy, wavelength, luminosityDistancePc T) (T, error) {
	if err := firstExtinctionError(checkPositive("flux_density_jy", fluxDensityJy), checkPositive("wavelength", wavelength), checkPositive("luminosity_distance_pc", luminosityDistancePc)); err != nil {
		return 0, err
	}
	// 1 pc in cm = 648000 / pi * au in m * 100.
	pcCm := 648_000.0 / math.Pi * auM * 100.0
	// nu in Hz from the wavelength in angstrom (1 angstrom = 1e-10 m).
	nuLog := math.Log10(cMS) + 10.0 - math.Log10(float64(wavelength))
	return specValue[T](math.Log10(4.0*math.Pi) +
		2.0*(math.Log10(float64(luminosityDistancePc))+math.Log10(pcCm)) +
		nuLog + math.Log10(float64(fluxDensityJy)) - 23.0)
}
