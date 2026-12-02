package astroobs

import "math"

// AirmassPlaneParallel returns dimensionless sec(zenith), with zenith in radians.
// InvalidInputError names zenith unless it is finite in [0, pi/2), rounded to T.
// NoValueError reports a result outside the finite range of T.
func AirmassPlaneParallel[T Float](zenith T) (T, error) {
	if err := checkHalfOpen("zenith", zenith, 0, fromF64[T](math.Pi/2), "must be finite, at least 0 and less than pi/2"); err != nil {
		return 0, err
	}
	return value(1 / cos(zenith))
}

// AirmassSpherical returns the dimensionless chord sqrt((r*cos(z))^2+2*r+1)-r*cos(z),
// using its stable quotient form for nonnegative cos(z). Zenith is radians and
// radiusRatio is planet radius / shell height, using the same length unit.
// InvalidInputError names zenith first (finite in [0, pi/2], rounded to T), then
// radius_ratio (finite in (0, max(T)/4]). NoValueError reports nonfinite results.
func AirmassSpherical[T Float](zenith, radiusRatio T) (T, error) {
	if err := checkClosed("zenith", zenith, 0, fromF64[T](math.Pi/2), "must be finite and in [0, pi/2]"); err != nil {
		return 0, err
	}
	if err := checkRadiusRatio(radiusRatio); err != nil {
		return 0, err
	}
	c := cos(zenith)
	rc := radiusRatio * c
	top := T(2*radiusRatio) + 1
	root := hypot(rc, sqrt(top))
	if c >= 0 {
		return value(top / (root + rc))
	}
	return value(root - rc)
}
