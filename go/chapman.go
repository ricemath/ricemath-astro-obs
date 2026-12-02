package astroobs

import "math"

// AirmassExponential integrates exp(-height(s)) ds along a straight ray through
// an exponential spherical atmosphere. Zenith is in radians; radiusRatio is the
// planet radius divided by scale height; the result is dimensionless (1 at zenith).
// In scale heights, height(s) = s(s+2 r cos(zenith)) /
// (sqrt(r*r+s*s+2 r s cos(zenith))+r), where r = radiusRatio.
// InvalidInputError names zenith outside [0, pi/2] or radius_ratio outside
// (0, MAX/4], including nonfinite inputs. NoValueError means a nonfinite result.
func AirmassExponential[T Float](zenith T, radiusRatio T) (T, error) {
	if err := checkClosed("zenith", zenith, 0, T(math.Pi/2), "must be finite and in [0, pi/2]"); err != nil {
		return 0, err
	}
	if err := checkRadiusRatio(radiusRatio); err != nil {
		return 0, err
	}
	if zenith <= 0 {
		return 1, nil
	}
	c := cos(zenith)
	ray := chapmanRay[T]{radiusRatio, c, sqrt(fmax(T((1-c)*(1+c)), 0))}
	return value(chapmanQuadrature(ray))
}

type chapmanRay[T Float] struct{ r, c, sinFactor T }

// Exp-sinh trapezoids: s = exp((pi/2) sinh(u)); add odd points at each halving.
func chapmanQuadrature[T Float](ray chapmanRay[T]) T {
	spacing := T(0.5)
	sum := spacing * chapmanIntegrand(0, ray)
	sum = chapmanSides(sum, 1, spacing, ray)
	for range 8 {
		previous := sum
		spacing *= 0.5
		sum = chapmanSides(previous*0.5, 2, spacing, ray)
		if abs(sum-previous) <= 4*epsilon[T]()*abs(sum) {
			return sum
		}
	}
	return sum
}

func chapmanSides[T Float](sum T, stride int, spacing T, ray chapmanRay[T]) T {
	sum = chapmanExtend(sum, stride, 1, spacing, ray)
	return chapmanExtend(sum, stride, -1, spacing, ray)
}

// Stop each tail below 1e-20 of the sum, or at the fixed term limit.
func chapmanExtend[T Float](sum T, stride int, sign, spacing T, ray chapmanRay[T]) T {
	hundred := T(100)
	e4 := hundred * hundred
	e8 := e4 * e4
	e16 := e8 * e8
	ratio := 1 / (e16 * e4)
	index := 1
	for range 1 << 13 {
		u := sign * T(index) * spacing
		term := T(spacing * chapmanIntegrand(u, ray))
		sum += term
		if abs(term) <= ratio*abs(sum) {
			break
		}
		index += stride
	}
	return sum
}

func chapmanIntegrand[T Float](u T, ray chapmanRay[T]) T {
	halfPi := T(math.Pi / 2)
	sh, ch := sinh(u), cosh(u)
	if !isFinite(sh) || !isFinite(ch) {
		return 0
	}
	s := exp(halfPi * sh)
	if !isFinite(s) {
		return 0
	}
	root := hypot(ray.r+T(s*ray.c), s*ray.sinFactor)
	height := s * (s + T(2*ray.r*ray.c)) / (root + ray.r)
	y := exp(-height) * (s * halfPi * ch)
	if isFinite(y) {
		return y
	}
	return 0
}
