package astroobs

import "math"

// AirmassPlaneParallel returns dimensionless sec(zenith), with zenith in radians.
// Errors: InvalidInputError for zenith outside finite [0, pi/2), rounded to T; NoValueError for a nonfinite result.
func AirmassPlaneParallel[T Float](zenith T) (T, error) {
	if err := checkHalfOpen("zenith", zenith, 0, fromF64[T](math.Pi/2), "must be finite, at least 0 and less than pi/2"); err != nil {
		return 0, err
	}
	return value(1 / cos(zenith))
}

// AirmassSpherical returns dimensionless sqrt((r*cos(z))^2+2*r+1)-r*cos(z),
// Zenith is radians; radiusRatio is R/H. The stable quotient is used for cos(z)>=0.
// InvalidInputError names zenith first (finite [0,pi/2], rounded to T), then
// radius_ratio (finite (0,max(T)/4]); NoValueError reports a nonfinite result.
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

// dec builds whole plus the decimal groups of four digits, in T, as the Rust code does.
func dec[T Float](whole uint16, groups ...uint16) T {
	frac := T(0)
	for i := len(groups) - 1; i >= 0; i-- {
		frac = (frac + T(groups[i])) / T(10000)
	}
	return T(whole) + frac
}

func degreesToRad[T Float](deg uint16) T { return T(deg) * T(math.Pi) / T(180) }

// AirmassYoungIrvine returns the dimensionless airmass of Young and Irvine for a true zenith
// angle in radians. InvalidInputError for zenith outside finite [0, 80 degrees]; NoValueError
// for a nonfinite result.
func AirmassYoungIrvine[T Float](zenith T) (T, error) {
	if err := checkClosed("zenith", zenith, 0, degreesToRad[T](80), "must be finite and in [0, 80 degrees]"); err != nil {
		return 0, err
	}
	s := 1 / cos(zenith)
	s2 := s * s
	return value(s * (1 - dec[T](0, 12)*(s2-1)))
}

// AirmassHardie returns the dimensionless airmass of Hardie for an apparent zenith angle in
// radians. InvalidInputError for zenith outside finite [0, 85 degrees]; NoValueError for a
// nonfinite result.
func AirmassHardie[T Float](zenith T) (T, error) {
	if err := checkClosed("zenith", zenith, 0, degreesToRad[T](85), "must be finite and in [0, 85 degrees]"); err != nil {
		return 0, err
	}
	s := 1 / cos(zenith)
	t := s - 1
	return value(s - dec[T](0, 18, 1670)*t - dec[T](0, 28, 7500)*t*t - dec[T](0, 8, 830)*t*t*t)
}

func checkHalfTurn[T Float](zenith T) error {
	return checkClosed("zenith", zenith, 0, fromF64[T](math.Pi/2), "must be finite and in [0, pi/2]")
}

// AirmassRozenberg returns the dimensionless airmass of Rozenberg for an apparent zenith angle
// in radians. InvalidInputError for zenith outside finite [0, pi/2]; NoValueError for a
// nonfinite result.
func AirmassRozenberg[T Float](zenith T) (T, error) {
	if err := checkHalfTurn(zenith); err != nil {
		return 0, err
	}
	c := cos(zenith)
	return value(1 / (c + dec[T](0, 250)*exp(-(T(11) * c))))
}

// AirmassKastenYoung returns the dimensionless airmass of Kasten and Young for an apparent
// zenith angle in radians. InvalidInputError for zenith outside finite [0, pi/2]; NoValueError
// for a nonfinite result.
func AirmassKastenYoung[T Float](zenith T) (T, error) {
	if err := checkHalfTurn(zenith); err != nil {
		return 0, err
	}
	c := cos(zenith)
	zDeg := zenith * T(180) / T(math.Pi)
	base := dec[T](96, 799, 5000) - zDeg
	term := exp(-(dec[T](1, 6364) * ln(base)))
	return value(1 / (c + dec[T](0, 5057, 2000)*term))
}

// AirmassYoung returns the dimensionless airmass of Young for a true zenith angle in radians.
// InvalidInputError for zenith outside finite [0, pi/2]; NoValueError for a nonfinite result.
func AirmassYoung[T Float](zenith T) (T, error) {
	if err := checkHalfTurn(zenith); err != nil {
		return 0, err
	}
	c := cos(zenith)
	c2 := c * c
	c3 := c2 * c
	num := dec[T](1, 24, 3200)*c2 + dec[T](0, 1483, 8600)*c + dec[T](0, 96, 4670)
	den := c3 + dec[T](0, 1498, 6400)*c2 + dec[T](0, 102, 9630)*c + dec[T](0, 3, 397, 8000)
	return value(num / den)
}

// AirmassPickering returns the dimensionless airmass of Pickering for an apparent zenith angle
// in radians. InvalidInputError for zenith outside finite [0, pi/2]; NoValueError for a
// nonfinite result.
func AirmassPickering[T Float](zenith T) (T, error) {
	if err := checkHalfTurn(zenith); err != nil {
		return 0, err
	}
	zDeg := zenith * T(180) / T(math.Pi)
	h := fmax(T(90)-zDeg, 0)
	hPow := exp(dec[T](1, 1000) * ln(h))
	argDeg := h + T(244)/(T(165)+T(47)*hPow)
	return value(1 / sin(argDeg*T(math.Pi)/T(180)))
}
