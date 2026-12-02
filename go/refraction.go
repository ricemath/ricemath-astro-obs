package astroobs

import "math"

func largestFloat[T Float]() T {
	if is32[T]() {
		return T(math.MaxFloat32)
	}
	return fromF64[T](math.MaxFloat64)
}
func sqrtComplement[T Float](v T) T { return sqrt((T(1) - v) * (T(1) + v)) }
func checkRefractionZenith[T Float](name string, z T) error {
	return checkClosed(name, z, T(0), T(math.Pi/2), "must be finite and in [0, pi/2]")
}

func checkRefractionIndex[T Float](name string, n T) error {
	return checkClosed(name, n, T(1), largestFloat[T](), "must be finite and at least 1")
}

// RefractionFromApparent returns z_true-z_apparent in radians by Snell's law.
// For s=sin(z), u=index*s, it evaluates asin(s*(index-1)*(index+1)/(index*cos(z)+sqrt(1-u²))).
// InvalidInputError checks apparent_zenith in [0, pi/2], then finite index >= 1;
// NoValueError means no outgoing ray (u>1) or a nonfinite result.
func RefractionFromApparent[T Float](apparentZenith T, index T) (T, error) {
	if err := checkRefractionZenith("apparent_zenith", apparentZenith); err != nil {
		return 0, err
	}
	if err := checkRefractionIndex("index", index); err != nil {
		return 0, err
	}
	s, c := sin(apparentZenith), cos(apparentZenith)
	if s <= 0 || index <= 1 {
		return 0, nil
	}
	u := index * s
	if u > 1 {
		return 0, &NoValueError{Reason: "no ray: the index times the sine of the zenith distance is above 1"}
	}
	numer := s * (index - T(1)) * (index + T(1))
	denom := T(index*c) + sqrtComplement(u)
	return value(asin(numer / denom))
}

// RefractionFromTrue returns z_true-z_apparent in radians by Snell's law.
// For v=sin(z)/index, it evaluates asin(v*(index-1)*(index+1)/(index*sqrt(1-v²)+cos(z))).
// InvalidInputError checks finite true_zenith in [0, pi/2], then finite index >= 1;
// NoValueError means a nonfinite result. Small indices use a rationalized square root.
func RefractionFromTrue[T Float](trueZenith T, index T) (T, error) {
	if err := checkRefractionZenith("true_zenith", trueZenith); err != nil {
		return 0, err
	}
	if err := checkRefractionIndex("index", index); err != nil {
		return 0, err
	}
	s := sin(trueZenith)
	if s <= 0 || index <= 1 {
		return 0, nil
	}
	v := s / index
	numer := v * (index - T(1)) * (index + T(1))
	c := cos(trueZenith)
	root := index * sqrtComplement(v)
	if index < 2 {
		root = sqrt(T((index-T(1))*(index+T(1))) + T(c*c))
	}
	return value(asin(numer / (root + c)))
}

// DifferentialRefraction returns z_apparent(index1)-z_apparent(index2) radians.
// For s=sin(z), v1=s/index1, v2=s/index2, it evaluates
// asin(s*((index2-index1)/(index1*index2))*(v1+v2)/(v1*sqrt(1-v2²)+v2*sqrt(1-v1²))).
// InvalidInputError checks true_zenith in [0, pi/2], index_1 then index_2 finite >= 1;
// NoValueError means a nonfinite result.
func DifferentialRefraction[T Float](trueZenith T, index1 T, index2 T) (T, error) {
	if err := checkRefractionZenith("true_zenith", trueZenith); err != nil {
		return 0, err
	}
	if err := checkRefractionIndex("index_1", index1); err != nil {
		return 0, err
	}
	if err := checkRefractionIndex("index_2", index2); err != nil {
		return 0, err
	}
	s, gap := sin(trueZenith), index2-index1
	if s <= 0 || gap == 0 {
		return 0, nil
	}
	v1, v2 := s/index1, s/index2
	numer := s * (gap / (index1 * index2)) * (v1 + v2)
	denom := T(v1*sqrtComplement(v2)) + T(v2*sqrtComplement(v1))
	return value(asin(numer / denom))
}

// RefractionTanSeries returns t*(a+b*t*t) radians, t=tan(apparentZenith).
// InvalidInputError checks finite apparent_zenith in [0, pi/2), then finite a and b
// (coefficients in radians); NoValueError means a nonfinite result.
func RefractionTanSeries[T Float](apparentZenith T, a T, b T) (T, error) {
	if err := checkHalfOpen("apparent_zenith", apparentZenith, T(0), T(math.Pi/2), "must be finite, at least 0 and less than pi/2"); err != nil {
		return 0, err
	}
	if err := checkFinite("a", a); err != nil {
		return 0, err
	}
	if err := checkFinite("b", b); err != nil {
		return 0, err
	}
	t := tan(apparentZenith)
	return value(t * (a + T(b*t*t)))
}

// RefractionShellFromApparent returns asin(index*v)-asin(v) radians through a
// homogeneous shell, v=sin(apparentZenith)*radiusRatio/(radiusRatio+1), evaluated stably.
// InvalidInputError checks apparent_zenith in [0, pi/2], finite index >= 1,
// then radius_ratio in (0, max/4]; NoValueError means no outgoing ray or a nonfinite result.
func RefractionShellFromApparent[T Float](apparentZenith T, index T, radiusRatio T) (T, error) {
	if err := checkRefractionZenith("apparent_zenith", apparentZenith); err != nil {
		return 0, err
	}
	if err := checkRefractionIndex("index", index); err != nil {
		return 0, err
	}
	if err := checkRadiusRatio(radiusRatio); err != nil {
		return 0, err
	}
	s := sin(apparentZenith)
	ratio := radiusRatio / (radiusRatio + T(1))
	v := s * ratio
	if s <= 0 || index <= 1 {
		return 0, nil
	}
	u := (index * ratio) * s
	if u > 1 {
		return 0, &NoValueError{Reason: "no ray: the outgoing sine at the shell top is above 1"}
	}
	numer := ((index - T(1)) * ratio) * s * (T(1) + T(1)/index)
	denom := sqrtComplement(v) + sqrtComplement(u)/index
	return value(asin(fmin(numer/denom, T(1))))
}

// RefractionShellFromTrue returns z_true-z_apparent radians through a homogeneous shell.
// It bisects z_apparent+RefractionShellFromApparent(z_apparent,index,radiusRatio)=trueZenith
// on [0,trueZenith] for at most 200 halvings, treating no-ray trials as upper bounds.
// InvalidInputError checks true_zenith in [0, pi/2], finite index >= 1,
// then radius_ratio in (0, max/4]; NoValueError means a nonfinite result.
func RefractionShellFromTrue[T Float](trueZenith T, index T, radiusRatio T) (T, error) {
	if err := checkRefractionZenith("true_zenith", trueZenith); err != nil {
		return 0, err
	}
	if err := checkRefractionIndex("index", index); err != nil {
		return 0, err
	}
	if err := checkRadiusRatio(radiusRatio); err != nil {
		return 0, err
	}
	if trueZenith <= 0 || index <= 1 {
		return 0, nil
	}
	lo, hi := T(0), trueZenith
	for range 200 {
		mid := lo + T((hi-lo)*T(0.5))
		if mid <= lo || mid >= hi {
			break
		}
		r, err := RefractionShellFromApparent(mid, index, radiusRatio)
		if err == nil && mid+r <= trueZenith {
			lo = mid
		} else {
			hi = mid
		}
	}
	return value(trueZenith - lo)
}
