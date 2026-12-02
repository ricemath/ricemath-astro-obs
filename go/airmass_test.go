package astroobs

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestReplayF64(t *testing.T) { testAirmassReplay[float64](t, 5, 7) }
func TestReplayF32(t *testing.T) { testAirmassReplay[float32](t, 6, 22) }
func testAirmassReplay[T Float](t *testing.T, pe, se int) {
	t.Helper()
	p := replay1(t, "airmass_plane_parallel", AirmassPlaneParallel[T])
	s := replay2(t, "airmass_spherical", AirmassSpherical[T])
	t.Logf("plane: %+v; spherical: %+v", p, s)
	if p.Rows != 19 || p.ErrorRows != pe || s.Rows != 157 || s.ErrorRows != se {
		t.Fatal("incorrect counts")
	}
}

func TestAirmassPlaneParallelRising(t *testing.T) {
	lastP, lastS := 0.0, 0.0
	for j := range 157 {
		z := float64(j) * 0.01
		p := mustValue(t, AirmassPlaneParallel[float64], z)
		s := mustSpherical(t, z, 758.0)
		if p < lastP || s < lastS || s > p*(1+4*epsilon[float64]()) {
			t.Fatalf("z=%g: %g %g", z, p, s)
		}
		lastP, lastS = p, s
	}
	for _, z := range []float64{0.3, 1, 1.5} {
		p := mustValue(t, AirmassPlaneParallel[float64], z)
		if s := mustSpherical(t, z, 1e12); math.Abs(s-p) > 1e-9*p {
			t.Fatalf("z=%g: %g %g", z, s, p)
		}
	}
}

func mustValue[T Float](t *testing.T, f func(T) (T, error), x T) T {
	t.Helper()
	y, err := f(x)
	if err != nil {
		t.Fatal(err)
	}
	return y
}

func mustSpherical[T Float](t *testing.T, z, r T) T {
	t.Helper()
	y, err := AirmassSpherical(z, r)
	if err != nil {
		t.Fatal(err)
	}
	return y
}

func TestAirmassSphericalHorizonAndF32Agrees(t *testing.T) {
	for _, r := range []float64{1, 4, 758, 1e6} {
		x := mustSpherical(t, math.Pi/2, r)
		want := math.Sqrt(2*r + 1)
		if math.Abs(x-want) > 1e-15*r+4*epsilon[float64]()*want {
			t.Fatalf("r=%g", r)
		}
	}
	for _, z := range []float32{0, 0.2, 0.9, 1.4, 1.57} {
		for _, r := range []float32{10, 758} {
			a := float64(mustSpherical(t, z, r))
			b := mustSpherical(t, float64(z), float64(r))
			if math.Abs(a-b) > 8*float64(epsilon[float32]())*b {
				t.Fatalf("z=%g r=%g", z, r)
			}
		}
	}
}

func TestAirmassSphericalZenithAndBranch(t *testing.T) {
	if mustValue(t, AirmassPlaneParallel[float64], 0.0) != 1 || mustValue(t, AirmassPlaneParallel[float32], float32(0)) != 1 {
		t.Fatal("zenith")
	}
	for _, r := range []float64{1e-3, 1, 758, 1e6, 1e300} {
		if math.Abs(mustSpherical(t, 0.0, r)-1) > 2*epsilon[float64]() {
			t.Fatalf("r=%g", r)
		}
	}
	z := fromF64[float32](math.Pi / 2)
	x := mustSpherical(t, z, float32(1e30))
	if cos(z) >= 0 || x <= 8.7e22 || x >= 8.8e22 {
		t.Fatalf("branch: %g", x)
	}
	if math.Abs(mustSpherical(t, math.Pi/2, 4.0)-3) > 1e-14 {
		t.Fatal("horizon")
	}
}

func TestAirmassSphericalInputErrors(t *testing.T) {
	_, e1 := AirmassPlaneParallel(-0.1)
	_, e2 := AirmassSpherical(0.5, -1.0)
	_, e3 := AirmassSpherical(float32(math.NaN()), float32(-1))
	for i, e := range []error{e1, e2, e3} {
		want := "zenith"
		if i == 1 {
			want = "radius_ratio"
		}
		var invalid *InvalidInputError
		if !errors.As(e, &invalid) || invalid.Name != want {
			t.Fatalf("%v: want %s", e, want)
		}
	}
}

func TestReplayRejectsPerturbation(t *testing.T) {
	for _, delta := range []float64{1e-6, 0x1p-40} {
		_, err := replay[float64]("airmass_plane_parallel", func(_, _ string, a []float64) (float64, error) {
			y, e := AirmassPlaneParallel(a[0])
			return y * (1 + delta), e
		})
		if err == nil || !strings.HasPrefix(err.Error(), "failed rows") {
			t.Fatalf("perturbation %g: %v", delta, err)
		}
	}
	_, err := replay[float64]("missing", func(_, _ string, _ []float64) (float64, error) { return 0, nil })
	if err == nil {
		t.Fatal("accepted missing function")
	}
}

type replayProbe struct{ failures int }

func (*replayProbe) Helper()                 {}
func (p *replayProbe) Errorf(string, ...any) { p.failures++ }
func TestReplayFutureArgumentShapes(t *testing.T) {
	probe := &replayProbe{}
	fail := &NoValueError{Reason: "adapter probe"}
	p := replay3(probe, "refraction_tan_series", func(a, b, c float64) (float64, error) { return a + b + c, fail })
	s := replay5(probe, "signal_to_noise", func(a, b, c, d, e float64) (float64, error) { return a + b + c + d + e, fail })
	f := replayFit(probe, "langley_fit", func(a, b []float64) (LineFit[float64], error) {
		if len(a) != len(b) {
			t.Fatal("unequal slices")
		}
		return LineFit[float64]{}, fail
	})
	if probe.failures != 3 || p.Rows == 0 || s.Rows == 0 || f.Rows == 0 {
		t.Fatalf("adapter reports: %+v %+v %+v failures=%d", p, s, f, probe.failures)
	}
}
