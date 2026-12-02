package astroobs

import (
	"math"
	"testing"
)

func TestAirmassExponentialReplay(t *testing.T) {
	chapmanReplay[float64](t)
	chapmanErrors[float64](t)
	chapmanReplay[float32](t)
	chapmanErrors[float32](t)
}

func chapmanReplay[T Float](t *testing.T) {
	t.Helper()
	r, err := replay2("airmass_exponential", AirmassExponential[T])
	t.Logf("Chapman %T: %+v", T(0), r)
	reject(t, err != nil || r.Rows != 46 || r.ErrorRows != 7, "%v: %+v", err, r)
}

func TestAirmassExponentialProperties(t *testing.T) {
	for _, r := range []float64{0.01, 758, 1e6} {
		reject(t, must(AirmassExponential(0.0, r)) != 1, "zenith r=%g", r)
	}
	last := 0.0
	for j := range 32 {
		z := float64(j) * 0.05
		x := must(AirmassExponential(z, 758.0))
		reject(t, x <= last || x < 1 || x > must(AirmassPlaneParallel(z)), "monotonic bounds z=%g x=%g", z, x)
		last = x
	}
	for _, z := range []float64{0.3, 1} {
		p := must(AirmassPlaneParallel(z))
		reject(t, math.Abs(must(AirmassExponential(z, 1e8))-p) > 1e-6*p, "secant z=%g", z)
	}
	want := math.Sqrt(math.Pi * 1e6 / 2)
	reject(t, math.Abs(must(AirmassExponential(math.Pi/2, 1e6))-want) > 1e-3*want, "horizon")
	for _, z := range []float32{0.2, 1, 1.5} {
		narrow := float64(must(AirmassExponential(z, 758)))
		wide := must(AirmassExponential(float64(z), 758))
		reject(t, math.Abs(narrow-wide) > 16*float64(epsilon[float32]())*wide, "f32 agreement z=%g", z)
	}
}

func chapmanErrors[T Float](t *testing.T) {
	t.Helper()
	// Other invalid ranges are replayed; these cases check zenith precedence and validation before the zenith shortcut.
	for _, pair := range [][2]T{{0, 0}, {0, T(math.Inf(1))}, {0, T(math.NaN())}, {0, T(math.MaxFloat32)}, {T(math.NaN()), 0}} {
		name := "radius_ratio"
		if isNaN(pair[0]) {
			name = "zenith"
		}
		if !is32[T]() && pair[1] == T(math.MaxFloat32) {
			pair[1] = T(math.MaxFloat64)
		}
		_, err := AirmassExponential(pair[0], pair[1])
		checkInvalid(t, err, name)
	}
}
