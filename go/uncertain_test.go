package astroobs

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// mustOK returns v, or panics when err is set.
func mustOK[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}

func mustM(t *testing.T, v, s float64) Measured[float64] {
	t.Helper()
	m, err := NewMeasured(v, s)
	if err != nil {
		t.Fatal(err)
	}
	return m
}

// Given valid inputs, when U runs, then the value has the plain bits and the gradient matches a finite difference.
func TestUncertainNominalAndGradient(t *testing.T) {
	plain := must(AirmassSpherical(0.5, 758.0))
	u, err := AirmassSphericalU(mustM(t, 0.5, 0.01), mustM(t, 758, 0.5))
	if err != nil || math.Float64bits(u.Value) != math.Float64bits(plain) {
		t.Fatal(u, err)
	}
	p, err := AirmassSphericalPropagate([]float64{0.5, 758}, []float64{0.01, 0.5}, nil)
	if err != nil || p.Output.StdDev != u.StdDev {
		t.Fatal(p, err)
	}
	h := 1e-6
	a := must(AirmassSpherical(0.5+h, 758.0))
	b := must(AirmassSpherical(0.5-h, 758.0))
	if math.Abs(p.Gradient[0]-(a-b)/(2*h)) > 1e-6 {
		t.Fatal(p.Gradient)
	}
	e, err := AirmassExponentialPropagate([]float64{0.5, 758}, []float64{0.01, 0.5}, nil)
	if err != nil {
		t.Fatal(err)
	}
	c := must(AirmassExponential(0.5+1e-5, 758.0))
	d := must(AirmassExponential(0.5-1e-5, 758.0))
	if math.Abs(e.Gradient[0]-(c-d)/2e-5)/e.Gradient[0] > 1e-5 {
		t.Fatal(e.Gradient)
	}
	one, err := AirmassPlaneParallelU(mustM(t, 0.5, 0.01))
	if err != nil || math.Abs(one.StdDev-0.01*math.Sin(0.5)/(math.Cos(0.5)*math.Cos(0.5))) > 1e-15 {
		t.Fatal(one, err)
	}
	for _, f := range []func() (Uncertain[float64], error){
		func() (Uncertain[float64], error) { return AirmassExponentialU(mustM(t, 0.5, 0.01), mustM(t, 758, 1)) },
		func() (Uncertain[float64], error) { return DawesLimitU(mustM(t, 100, 1)) },
		func() (Uncertain[float64], error) { return SeeingFWHMFriedU(mustM(t, 5e-7, 1e-8), mustM(t, 0.1, 0.01)) },
		func() (Uncertain[float64], error) {
			return SeeingFWHMPowerU(mustM(t, 1e-6, 1e-7), mustM(t, 5e-7, 1e-8), mustM(t, 6e-7, 1e-8))
		},
	} {
		if r, ferr := f(); ferr != nil || !(r.StdDev > 0) {
			t.Fatal(r, ferr)
		}
	}
	f32, err := DawesLimitU(Measured[float32]{100, 1})
	pl := must(DawesLimit(float32(100)))
	if err != nil || f32.Value != pl || !(f32.StdDev > 0) {
		t.Fatal(f32, err)
	}
}

// Given independent, correlated and exact inputs, when propagated, then variance is the double sum.
func TestPropagateCorrelatedAndExact(t *testing.T) {
	v, s := []float64{5e-7, 0.1}, []float64{1e-8, 0.01}
	g1, g2 := 0.98/0.1, -0.98*5e-7/0.01
	ind := mustOK(SeeingFWHMFriedPropagate(v, s, nil))
	want := math.Sqrt(g1*g1*s[0]*s[0] + g2*g2*s[1]*s[1])
	if math.Abs(ind.Output.StdDev-want) > 1e-12*want {
		t.Fatal(ind.Output.StdDev, want)
	}
	r := [][]float64{{1, 0.5}, {0.5, 1}}
	cor, err := SeeingFWHMFriedPropagate(v, s, r)
	want = math.Sqrt(g1*g1*s[0]*s[0] + g2*g2*s[1]*s[1] + 2*g1*g2*s[0]*s[1]*0.5)
	if err != nil || math.Abs(cor.Output.StdDev-want) > 1e-12*want {
		t.Fatal(cor.Output.StdDev, want, err)
	}
	half := mustOK(SeeingFWHMFriedPropagate(v, []float64{0, 0.01}, nil))
	if math.Abs(half.Output.StdDev-math.Abs(g2)*0.01) > 1e-12 {
		t.Fatal(half)
	}
	zero, err := SeeingFWHMFriedU(ExactMeasured(5e-7), ExactMeasured(0.1))
	if err != nil || zero.StdDev != 0 {
		t.Fatal(zero, err)
	}
	for _, bad := range [][][]float64{{{1, 0.5}, {0.4, 1}}, {{1, 2}, {2, 1}}, {{2, 0}, {0, 1}}, {{1}}} {
		_, berr := SeeingFWHMFriedPropagate(v, s, bad)
		var ce *BadCorrelationError
		if !errors.As(berr, &ce) || !errors.Is(berr, ErrBadCorrelation) {
			t.Fatal(bad, berr)
		}
	}
}

// Given a bad std_dev or nominal input, when U runs, then errors.As finds the typed error.
func TestRejectInvalidMeasurements(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, s)
		var be *BadStdDevError
		if !errors.As(err, &be) {
			t.Fatal(err)
		}
		_, err = DawesLimitPropagate([]float64{100}, []float64{s}, nil)
		if !errors.As(err, &be) || be.Input != "aperture" || !strings.Contains(err.Error(), "aperture") {
			t.Fatal(err)
		}
	}
	_, err := AirmassPlaneParallelU(mustM(t, math.Pi/2, 0.01))
	var ie *InvalidInputError
	if !errors.As(err, &ie) || ie.Name != "zenith" {
		t.Fatal(err)
	}
	_, err = DawesLimitU(mustM(t, -1, 0.1))
	if !errors.As(err, &ie) {
		t.Fatal(err)
	}
}

// Given an input whose two-sigma interval leaves its range, when U runs, then a near_limit warning names it.
func TestNearLimitWarning(t *testing.T) {
	u, err := AirmassSphericalU(mustM(t, 0.001, 0.01), mustM(t, 758, 1))
	if err != nil || u.Warning == nil || u.Warning.Kind != WarningNearLimit || u.Warning.Input != "zenith" {
		t.Fatal(u, err)
	}
	if !strings.HasSuffix(u.String(), "(warning: near_limit: zenith)") {
		t.Fatal(u.String())
	}
	ok := mustOK(AirmassSphericalU(mustM(t, 0.5, 0.01), mustM(t, 758, 1)))
	if ok.Warning != nil || strings.Contains(ok.String(), "warning") {
		t.Fatal(ok)
	}
}
