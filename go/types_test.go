package astroobs

import (
	"math"
	"testing"
)

func TestLineFitPlainData(t *testing.T) {
	f := LineFit[float64]{Slope: 0.15, Intercept: 10}
	copied := f
	if f != copied {
		t.Fatal("copy differs")
	}
	g := LineFit[float32]{Slope: 0.15, Intercept: 10}
	if g.Slope == g.Intercept {
		t.Fatal("fields differ")
	}
}

func TestFloatHelpers(t *testing.T) { testFloatHelpers[float32](t); testFloatHelpers[float64](t) }
func testFloatHelpers[T Float](t *testing.T) {
	t.Helper()
	for _, pair := range [][2]T{{abs(T(-2)), 2}, {sqrt(T(4)), 2}, {hypot(T(3), T(4)), 5}, {exp(T(0)), 1}, {exp_m1(T(0)), 0}, {ln(T(1)), 0}, {ln_1p(T(0)), 0}, {log10(T(100)), 2}, {sin(T(0)), 0}, {cos(T(0)), 1}, {tan(T(0)), 0}, {asin(T(0)), 0}, {acos(T(1)), 0}, {atan(T(0)), 0}, {atan2(T(0), T(1)), 0}, {sinh(T(0)), 0}, {cosh(T(0)), 1}} {
		if pair[0] != pair[1] {
			t.Fatalf("identity: %v", pair)
		}
	}
	nan := fromF64[T](math.NaN())
	negativeZero := fromF64[T](math.Copysign(0, -1))
	if fmin(nan, T(1)) != 1 || fmax(nan, T(1)) != 1 || !isNaN(fmin(T(1), nan)) || !isNaN(fmax(T(1), nan)) || !math.Signbit(float64(fmin(T(0), negativeZero))) || !math.Signbit(float64(fmax(T(0), negativeZero))) {
		t.Fatal("min/max must choose second on unordered or equal inputs")
	}
	if math.Signbit(float64(abs(negativeZero))) || isFinite(nan) || isFinite(fromF64[T](math.Inf(1))) {
		t.Fatal("float flags")
	}
}
