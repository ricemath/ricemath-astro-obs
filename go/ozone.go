package astroobs

import "math"

// ozoneDobsonUnit is the number of molecules per cm^2 in one Dobson unit: 101325e22 / (1380649 * 27315).
func ozoneDobsonUnit[T Float]() T {
	scale := T(1)
	for range 22 {
		scale *= 10
	}
	return T(101325) / (T(1380649) * T(27315)) * scale
}

func maxFloat[T Float]() T {
	limit := math.MaxFloat64
	if is32[T]() {
		limit = math.MaxFloat32
	}
	return T(limit)
}

func checkOzoneNonNegative[T Float](name string, v T) error {
	return checkClosed(name, v, 0, maxFloat[T](), "must be finite and at least 0")
}

// OzoneColumnFromDobson returns the ozone column in molecules per cm^2 from a column in Dobson units.
// dobson is finite and at least 0. InvalidInputError names "dobson"; NoValueError means a nonfinite result.
func OzoneColumnFromDobson[T Float](dobson T) (T, error) {
	if err := checkOzoneNonNegative("dobson", dobson); err != nil {
		return 0, err
	}
	return value(dobson * ozoneDobsonUnit[T]())
}

// OzoneOpticalDepth returns the dimensionless vertical optical depth sigma*N of ozone, for a cross
// section in cm^2 per molecule and a column in Dobson units (both finite and at least 0).
// InvalidInputError names "cross_section" or "dobson"; NoValueError means a nonfinite result.
func OzoneOpticalDepth[T Float](crossSection, dobson T) (T, error) {
	if err := firstExtinctionError(checkOzoneNonNegative("cross_section", crossSection), checkOzoneNonNegative("dobson", dobson)); err != nil {
		return 0, err
	}
	return value(crossSection * (dobson * ozoneDobsonUnit[T]()))
}

// OzoneCrossSectionInterpolated reads the cross section (cm^2 per molecule) at wavelength from a table
// by linear interpolation, without extrapolation. The wavelengths are finite and strictly increasing
// (at least two); the wavelength is in the same unit. InvalidInputError names "wavelengths",
// "cross_sections" or "wavelength"; NoValueError means a nonfinite result.
func OzoneCrossSectionInterpolated[T Float](wavelengths, crossSections []T, wavelength T) (T, error) {
	if len(wavelengths) < 2 {
		return 0, &InvalidInputError{Name: "wavelengths", Reason: "needs at least 2 values"}
	}
	if len(crossSections) != len(wavelengths) {
		return 0, &InvalidInputError{Name: "cross_sections", Reason: "must have the length of wavelengths"}
	}
	for i := 1; i < len(wavelengths); i++ {
		if err := firstExtinctionError(checkFinite("wavelengths", wavelengths[i-1]), checkFinite("wavelengths", wavelengths[i])); err != nil {
			return 0, err
		}
		if wavelengths[i-1] >= wavelengths[i] {
			return 0, &InvalidInputError{Name: "wavelengths", Reason: "must be strictly increasing"}
		}
	}
	for _, s := range crossSections {
		if err := checkOzoneNonNegative("cross_sections", s); err != nil {
			return 0, err
		}
	}
	if err := checkFinite("wavelength", wavelength); err != nil {
		return 0, err
	}
	for i := 1; i < len(wavelengths); i++ {
		x0, x1, s0, s1 := wavelengths[i-1], wavelengths[i], crossSections[i-1], crossSections[i]
		if wavelength < x0 {
			break
		}
		if wavelength <= x1 {
			switch wavelength {
			case x0:
				return s0, nil
			case x1:
				return s1, nil
			}
			return value(s0 + (s1-s0)*((wavelength-x0)/(x1-x0)))
		}
	}
	return 0, &InvalidInputError{Name: "wavelength", Reason: "must be inside the table"}
}

// OzoneOpticalDepthFromTable interpolates the cross section at wavelength, then returns OzoneOpticalDepth.
// Errors are those of OzoneCrossSectionInterpolated and OzoneOpticalDepth.
func OzoneOpticalDepthFromTable[T Float](wavelengths, crossSections []T, wavelength, dobson T) (T, error) {
	sigma, err := OzoneCrossSectionInterpolated(wavelengths, crossSections, wavelength)
	if err != nil {
		return 0, err
	}
	return OzoneOpticalDepth(sigma, dobson)
}

// OzoneExtinctionMagnitude returns 2.5 log10(e) tau X in mag. opticalDepth is finite and at least 0,
// airmass is finite and at least 1. InvalidInputError names "optical_depth" or "airmass";
// NoValueError means a nonfinite result.
func OzoneExtinctionMagnitude[T Float](opticalDepth, airmass T) (T, error) {
	if err := checkOzoneNonNegative("optical_depth", opticalDepth); err != nil {
		return 0, err
	}
	if err := checkClosed("airmass", airmass, 1, maxFloat[T](), "must be finite and at least 1"); err != nil {
		return 0, err
	}
	return value(T(5) * T(0.5) * T(math.Log10E) * (opticalDepth * airmass))
}
