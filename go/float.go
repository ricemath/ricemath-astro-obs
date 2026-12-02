// Package astroobs provides observational astronomy.
//
// abs is exact and sqrt is correctly rounded, also after conversion to float32.
// Other math wrappers use algorithms that need not give libm's bits; float32
// evaluates them in float64 before rounding. Fixture bounds allow these errors.
// expM1 and ln1p correspond to the Rust Float methods exp_m1 and ln_1p.
package astroobs

import "math"

func is32[T Float]() bool { return T(1+0x1p-24) == T(1) }
func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}
func isFinite[T Float](x T) bool { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func hypot[T Float](x, y T) T    { return T(math.Hypot(float64(x), float64(y))) }
func exp[T Float](x T) T         { return T(math.Exp(float64(x))) }
func expM1[T Float](x T) T       { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T          { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T        { return T(math.Log1p(float64(x))) }
func log10[T Float](x T) T       { return T(math.Log10(float64(x))) }
func sin[T Float](x T) T         { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T         { return T(math.Cos(float64(x))) }
func tan[T Float](x T) T         { return T(math.Tan(float64(x))) }
func asin[T Float](x T) T        { return T(math.Asin(float64(x))) }
func acos[T Float](x T) T        { return T(math.Acos(float64(x))) }
func atan[T Float](x T) T        { return T(math.Atan(float64(x))) }
func atan2[T Float](x, y T) T    { return T(math.Atan2(float64(x), float64(y))) }
func sinh[T Float](x T) T        { return T(math.Sinh(float64(x))) }
func cosh[T Float](x T) T        { return T(math.Cosh(float64(x))) }
func invalidUnless(name string, valid bool, reason string) error {
	if valid {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: reason}
}

func checkFinite[T Float](name string, v T) error {
	return invalidUnless(name, isFinite(v), "must be finite")
}

func checkPositive[T Float](name string, v T) error {
	return invalidUnless(name, isFinite(v) && v > 0, "must be finite and greater than 0")
}

func checkClosed[T Float](name string, v, lo, hi T, reason string) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	return invalidUnless(name, v >= lo && v <= hi, reason)
}

func checkHalfOpen[T Float](name string, v, lo, hi T, reason string) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	return invalidUnless(name, v >= lo && v < hi, reason)
}

func checkRadiusRatio[T Float](v T) error {
	if err := checkPositive("radius_ratio", v); err != nil {
		return err
	}
	limit := math.MaxFloat64 / 4
	if is32[T]() {
		limit = math.MaxFloat32 / 4
	}
	if float64(v) > limit {
		return &InvalidInputError{Name: "radius_ratio", Reason: "must be at most a quarter of the largest value"}
	}
	return nil
}

func value[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return v, nil
}
