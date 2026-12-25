package astroobs

import (
	"errors"
	"math"
	"testing"
)

type seamCase struct {
	name string
	prop func(v, s []float64, c [][]float64) (Propagated[float64], error)
	plan func(v []float64) (float64, error)
	v    []float64
}

func seamCases() []seamCase {
	sky := []float64{0.7, 0.3, 0.6}
	return []seamCase{
		{"zenith_distance", ZenithDistancePropagate, func(v []float64) (float64, error) { return ZenithDistance(v[0], v[1], v[2]) }, sky},
		{"parallactic_angle", ParallacticAnglePropagate, func(v []float64) (float64, error) { return ParallacticAngle(v[0], v[1], v[2]) }, sky},
		{"zenith_distance_rate", ZenithDistanceRatePropagate, func(v []float64) (float64, error) { return ZenithDistanceRate(v[0], v[1], v[2]) }, sky},
		{"parallactic_angle_rate", ParallacticAngleRatePropagate, func(v []float64) (float64, error) { return ParallacticAngleRate(v[0], v[1], v[2]) }, sky},
		{"hour_angle_at_zenith_distance", HourAngleAtZenithDistancePropagate, func(v []float64) (float64, error) { return HourAngleAtZenithDistance(v[0], v[1], v[2]) }, []float64{1.0, 0.3, 0.6}},
		{"refraction_from_apparent", RefractionFromApparentPropagate, func(v []float64) (float64, error) { return RefractionFromApparent(v[0], v[1]) }, []float64{0.8, 1.0003}},
		{"refraction_from_true", RefractionFromTruePropagate, func(v []float64) (float64, error) { return RefractionFromTrue(v[0], v[1]) }, []float64{0.8, 1.0003}},
		{"differential_refraction", DifferentialRefractionPropagate, func(v []float64) (float64, error) { return DifferentialRefraction(v[0], v[1], v[2]) }, []float64{0.8, 1.0003, 1.0004}},
		{"refraction_tan_series", RefractionTanSeriesPropagate, func(v []float64) (float64, error) { return RefractionTanSeries(v[0], v[1], v[2]) }, []float64{0.8, 0.0002, -0.00002}},
		{"refraction_shell_from_apparent", RefractionShellFromApparentPropagate, func(v []float64) (float64, error) { return RefractionShellFromApparent(v[0], v[1], v[2]) }, []float64{0.8, 1.0003, 1000}},
		{"refraction_shell_from_true", RefractionShellFromTruePropagate, func(v []float64) (float64, error) { return RefractionShellFromTrue(v[0], v[1], v[2]) }, []float64{0.8, 1.0003, 1000}},
	}
}

// The gradient of each Propagate form agrees with a central difference of the plain call, away from the seams.
func TestSeamGradientsMatchDifferences(t *testing.T) {
	for _, c := range seamCases() {
		n := len(c.v)
		s := make([]float64, n)
		for i := range s {
			s[i] = 1e-6
		}
		p, err := c.prop(c.v, s, nil)
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		x, err := c.plan(c.v)
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		if math.Float64bits(p.Output.Value) != math.Float64bits(x) {
			t.Errorf("%s: value bits differ", c.name)
		}
		for i := range n {
			h := 1e-6 * math.Max(math.Abs(c.v[i]), 1e-3)
			hi, lo := append([]float64(nil), c.v...), append([]float64(nil), c.v...)
			hi[i] += h
			lo[i] -= h
			a, errA := c.plan(hi)
			b, errB := c.plan(lo)
			if errA != nil || errB != nil {
				t.Fatal(c.name, errA, errB)
			}
			d := (a - b) / (2 * h)
			if math.Abs(d-p.Gradient[i]) > 1e-5*math.Max(math.Abs(d), 1e-3) {
				t.Errorf("%s: gradient %d is %g, difference %g", c.name, i, p.Gradient[i], d)
			}
		}
	}
}

// Linked inputs use the full gradient and the correlation matrix.
func TestSeamLinkedInputs(t *testing.T) {
	v, s := []float64{0.7, 0.3, 0.6}, []float64{1e-4, 2e-4, 3e-4}
	c := [][]float64{{1, 0.5, 0}, {0.5, 1, 0}, {0, 0, 1}}
	p, err := ZenithDistancePropagate(v, s, c)
	if err != nil {
		t.Fatal(err)
	}
	g := p.Gradient
	want := 0.0
	for i := range g {
		for j := range g {
			want += g[i] * g[j] * s[i] * s[j] * c[i][j]
		}
	}
	if math.Abs(p.Output.StdDev-math.Sqrt(want)) > 1e-15 {
		t.Errorf("std_dev %g, want %g", p.Output.StdDev, math.Sqrt(want))
	}
	if _, err := ZenithDistancePropagate(v, s, [][]float64{{1, 2, 0}, {2, 1, 0}, {0, 0, 1}}); !errors.Is(err, ErrBadCorrelation) {
		t.Errorf("want a correlation error, got %v", err)
	}
}

// Within two standard deviations of the zenith there is no single slope: the error reads with errors.As.
func TestSeamZenithGuard(t *testing.T) {
	v := []float64{1e-4, 0.3, 0.3}
	for name, f := range map[string]propFn{
		"zd": ZenithDistancePropagate, "pa": ParallacticAnglePropagate, "zdr": ZenithDistanceRatePropagate, "par": ParallacticAngleRatePropagate,
	} {
		_, err := f(v, []float64{1e-3, 1e-3, 1e-3}, nil)
		var u *UnavailableError
		if !errors.As(err, &u) || !errors.Is(err, ErrUnavailable) {
			t.Errorf("%s: want UnavailableError, got %v", name, err)
		}
	}
	// exact inputs: no standard deviation, no guard
	if _, err := ZenithDistancePropagate([]float64{0.7, 0.3, 0.6}, []float64{0, 0, 0}, nil); err != nil {
		t.Error(err)
	}
	m := func(x, s float64) Measured[float64] {
		r, e := NewMeasured(x, s)
		if e != nil {
			t.Fatal(e)
		}
		return r
	}
	_, err := ZenithDistanceU(m(1e-4, 1e-3), m(0.3, 1e-3), m(0.3, 1e-3))
	var u *UnavailableError
	if !errors.As(err, &u) || u.Reason == "" {
		t.Errorf("U form: got %v", err)
	}
}

// A clamp or range edge within two standard deviations gives the result with a near_limit warning.
func TestSeamEdgeWarning(t *testing.T) {
	p, err := RefractionFromApparentPropagate([]float64{1.5, 1.0003}, []float64{3e-2, 1e-5}, nil)
	if err != nil || p.Output.Warning == nil || p.Output.Warning.Kind != WarningNearLimit {
		t.Fatalf("want a warning, got %+v %v", p.Output, err)
	}
	p, err = RefractionFromApparentPropagate([]float64{0.8, 1.0003}, []float64{1e-3, 1e-5}, nil)
	if err != nil || p.Output.Warning != nil {
		t.Fatalf("want none, got %+v %v", p.Output, err)
	}
	p, err = HourAngleAtZenithDistancePropagate([]float64{1.0, 0.3, 0.6}, []float64{1e-3, 1e-3, 1e-3}, nil)
	if err != nil || p.Output.Warning != nil {
		t.Fatalf("want none, got %+v %v", p.Output, err)
	}
	// at the edge of the haversine range (zenith = latitude - declination) the hour angle is 0
	p, err = HourAngleAtZenithDistancePropagate([]float64{0.3, 0.3, 0.6}, []float64{1e-3, 1e-3, 1e-3}, nil)
	if err == nil && (p.Output.Warning == nil || p.Output.Warning.Input != "zenith") {
		t.Fatalf("want a zenith warning, got %+v", p.Output)
	}
}

// The U forms keep the plain value bits, and the plain error comes back unchanged.
func TestSeamUForms(t *testing.T) {
	m := func(x, s float64) Measured[float64] {
		r, e := NewMeasured(x, s)
		if e != nil {
			t.Fatal(e)
		}
		return r
	}
	u, err := RefractionFromTrueU(m(0.8, 1e-3), m(1.0003, 1e-5))
	x, errX := RefractionFromTrue(0.8, 1.0003)
	if errX != nil {
		t.Fatal(errX)
	}
	if err != nil || u.Value != x || !(u.StdDev > 0) {
		t.Errorf("got %+v %v", u, err)
	}
	if _, errBad := RefractionFromTrueU(m(0.8, 1e-3), m(0.5, 1e-5)); errBad == nil {
		t.Error("want an input error")
	}
	f := func(x, s float32) Measured[float32] {
		r, e := NewMeasured(x, s)
		if e != nil {
			t.Fatal(e)
		}
		return r
	}
	u32, err := ParallacticAngleU(f(0.7, 1e-3), f(0.3, 1e-3), f(0.6, 1e-3))
	if err != nil || !(u32.StdDev > 0) {
		t.Errorf("f32: %+v %v", u32, err)
	}
	if _, err := ZenithDistancePropagate([]float64{1}, []float64{1}, nil); err == nil {
		t.Error("want a length error")
	}
}
