package astroobs

import "math"

// PlateScale returns 1/focalLength in radians per length unit.
// InvalidInputError means focal_length is not finite and positive; NoValueError means overflow.
func PlateScale[T Float](focalLength T) (T, error) {
	if err := checkPositive("focal_length", focalLength); err != nil {
		return 0, err
	}
	return value(T(1) / focalLength)
}

// AngularSize returns 2 atan(size/(focalLength+focalLength)) radians for a centred length.
// InvalidInputError checks finite nonnegative size, then finite positive focal_length in the same unit;
// NoValueError means a nonfinite result.
func AngularSize[T Float](size T, focalLength T) (T, error) {
	if err := checkClosed("size", size, T(0), largestFloat[T](), "must be nonnegative"); err != nil {
		return 0, err
	}
	if err := checkPositive("focal_length", focalLength); err != nil {
		return 0, err
	}
	return value(T(2) * atan(size/(focalLength+focalLength)))
}

// SizeFromAngle returns 2 focalLength tan(angle/2), in the focal length unit.
// InvalidInputError checks finite angle in [0, pi) radians, then finite positive focal_length;
// NoValueError means a nonfinite result.
func SizeFromAngle[T Float](angle T, focalLength T) (T, error) {
	if err := checkHalfOpen("angle", angle, T(0), T(math.Pi), "must be in [0, pi)"); err != nil {
		return 0, err
	}
	if err := checkPositive("focal_length", focalLength); err != nil {
		return 0, err
	}
	return value(T(2) * focalLength * tan(angle*T(0.5)))
}

// FocalPlaneAngle returns atan2(offset,focalLength) radians for lengths in one unit.
// InvalidInputError checks finite offset, then finite positive focal_length;
// NoValueError means a nonfinite result.
func FocalPlaneAngle[T Float](offset T, focalLength T) (T, error) {
	if err := checkFinite("offset", offset); err != nil {
		return 0, err
	}
	if err := checkPositive("focal_length", focalLength); err != nil {
		return 0, err
	}
	return value(atan2(offset, focalLength))
}

// FocalPlaneOffset returns focalLength tan(angle), in the focal length unit.
// InvalidInputError checks finite angle with |angle| < pi/2 radians, then finite positive focal_length;
// NoValueError means a nonfinite result.
func FocalPlaneOffset[T Float](angle T, focalLength T) (T, error) {
	if err := invalidUnless("angle", isFinite(angle) && abs(angle) < T(math.Pi/2), "must be finite and less than pi/2 in size"); err != nil {
		return 0, err
	}
	if err := checkPositive("focal_length", focalLength); err != nil {
		return 0, err
	}
	return value(focalLength * tan(angle))
}

// DiffractionLimit returns asin(1.2196698912665045*(wavelength/aperture)) radians,
// the first Airy dark-ring radius, with both lengths in one unit.
// InvalidInputError checks finite positive wavelength then aperture;
// NoValueError means the sine exceeds one or the result is nonfinite.
func DiffractionLimit[T Float](wavelength T, aperture T) (T, error) {
	if err := checkPositive("wavelength", wavelength); err != nil {
		return 0, err
	}
	if err := checkPositive("aperture", aperture); err != nil {
		return 0, err
	}
	sine := T(1.2196698912665045) * (wavelength / aperture)
	if sine > 1 {
		return 0, &NoValueError{Reason: "the sine of the diffraction angle exceeds one"}
	}
	return value(asin(sine))
}
