package astroobs

import (
	"math"
	"testing"
)

func TestLineFitPlainData(t *testing.T) {
	f := LineFit[float64]{Slope: 0.15, Intercept: 10}
	copied := f
	require(t, !(f != copied), "copy differs")
	g := LineFit[float32]{Slope: 0.15, Intercept: 10}
	require(t, !(g.Slope == g.Intercept), "fields differ")
}

func TestFloatHelpers(t *testing.T) { testFloatHelpers[float32](t); testFloatHelpers[float64](t) }
func testFloatHelpers[T Float](t *testing.T) {
	t.Helper()
	for _, pair := range [][2]T{{abs(T(-2)), 2}, {sqrt(T(4)), 2}, {hypot(T(3), T(4)), 5}, {exp(T(0)), 1}, {expM1(T(0)), 0}, {ln(T(1)), 0}, {ln1p(T(0)), 0}, {log10(T(100)), 2}, {sin(T(0)), 0}, {cos(T(0)), 1}, {tan(T(0)), 0}, {asin(T(0)), 0}, {acos(T(1)), 0}, {atan(T(0)), 0}, {atan2(T(0), T(1)), 0}, {sinh(T(0)), 0}, {cosh(T(0)), 1}} {
		require(t, !(pair[0] != pair[1]), "identity: %v", pair)
	}
	nan := fromF64[T](math.NaN())
	negativeZero := fromF64[T](math.Copysign(0, -1))
	require(t, !(fmin(nan, T(1)) != 1 || fmax(nan, T(1)) != 1 || !isNaN(fmin(T(1), nan)) || !isNaN(fmax(T(1), nan)) || !math.Signbit(float64(fmin(T(0), negativeZero))) || !math.Signbit(float64(fmax(T(0), negativeZero)))), "min/max must choose second on unordered or equal inputs")
	require(t, !(math.Signbit(float64(abs(negativeZero))) || isFinite(nan) || isFinite(fromF64[T](math.Inf(1)))), "float flags")
}

func require(t *testing.T, ok bool, format string, args ...any) {
	t.Helper()
	if !ok {
		t.Fatalf(format, args...)
	}
}
