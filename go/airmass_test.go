package astroobs

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func TestReplayF64(t *testing.T) { testAirmassReplay[float64](t, 5, 7) }
func TestReplayF32(t *testing.T) { testAirmassReplay[float32](t, 6, 22) }
func testAirmassReplay[T Float](t *testing.T, pe, se int) {
	t.Helper()
	p, ep := replay1("airmass_plane_parallel", AirmassPlaneParallel[T])
	s, es := replay2("airmass_spherical", AirmassSpherical[T])
	if ep != nil || es != nil {
		t.Errorf("failed rows: %v; %v", ep, es)
	}
	t.Logf("plane: %+v; spherical: %+v", p, s)
	reject(t, p.Rows != 19 || p.ErrorRows != pe || s.Rows != 157 || s.ErrorRows != se, "incorrect counts")
}

func TestAirmassPlaneParallelRising(t *testing.T) {
	lastP, lastS := 0.0, 0.0
	for j := range 157 {
		z := float64(j) * 0.01
		p := must(AirmassPlaneParallel[float64](z))
		s := must(AirmassSpherical(z, 758.0))
		reject(t, p < lastP || s < lastS || s > p*(1+4*epsilon[float64]()), "z=%g: %g %g", z, p, s)
		lastP, lastS = p, s
	}
	for _, z := range []float64{0.3, 1, 1.5} {
		p := must(AirmassPlaneParallel[float64](z))
		if s := must(AirmassSpherical(z, 1e12)); math.Abs(s-p) > 1e-9*p {
			t.Fatalf("z=%g: %g %g", z, s, p)
		}
	}
}

func must[T Float](y T, err error) T {
	if err != nil {
		panic(err)
	}
	return y
}

func TestAirmassSphericalHorizonAndF32Agrees(t *testing.T) {
	for _, r := range []float64{1, 4, 758, 1e6} {
		x := must(AirmassSpherical(math.Pi/2, r))
		want := math.Sqrt(2*r + 1)
		reject(t, math.Abs(x-want) > 1e-15*r+4*epsilon[float64]()*want, "r=%g", r)
	}
	for _, z := range []float32{0, 0.2, 0.9, 1.4, 1.57} {
		for _, r := range []float32{10, 758} {
			a := float64(must(AirmassSpherical(z, r)))
			b := must(AirmassSpherical(float64(z), float64(r)))
			reject(t, math.Abs(a-b) > 8*float64(epsilon[float32]())*b, "z=%g r=%g", z, r)
		}
	}
}

func TestAirmassSphericalZenithAndBranch(t *testing.T) {
	reject(t, must(AirmassPlaneParallel[float64](0.0)) != 1 || must(AirmassPlaneParallel[float32](float32(0))) != 1, "zenith")
	for _, r := range []float64{1e-3, 1, 758, 1e6, 1e300} {
		reject(t, math.Abs(must(AirmassSpherical(0.0, r))-1) > 2*epsilon[float64](), "r=%g", r)
	}
	z := fromF64[float32](math.Pi / 2)
	x := must(AirmassSpherical(z, float32(1e30)))
	reject(t, cos(z) >= 0 || x <= 8.7e22 || x >= 8.8e22, "branch: %g", x)
	reject(t, math.Abs(must(AirmassSpherical(math.Pi/2, 4.0))-3) > 1e-14, "horizon")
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
		reject(t, !errors.As(e, &invalid) || invalid.Name != want, "%v: want %s", e, want)
	}
}

func TestReplayRejectsPerturbation(t *testing.T) {
	delta := 1e-6
	_, err := replay[float64]("airmass_plane_parallel", func(_, _ string, a []float64) (float64, error) {
		y, e := AirmassPlaneParallel(a[0])
		return y * (1 + delta), e
	})
	reject(t, err == nil || !strings.HasPrefix(err.Error(), "failed rows"), "perturbation %g: %v", delta, err)
}

func TestReplayFutureArgumentShapes(t *testing.T) {
	fail := &NoValueError{Reason: "adapter probe"}
	_, ep := replay3("refraction_tan_series", func(_, _, _ float64) (float64, error) { return 0, fail })
	_, es := replay5("signal_to_noise", func(_, _, _, _, _ float64) (float64, error) { return 0, fail })
	_, ef := replayFit("langley_fit", func(_, _ []float64) (LineFit[float64], error) { return LineFit[float64]{}, fail })
	reject(t, ep == nil || es == nil || ef == nil, "adapters accepted incorrect results")
}

func TestAirmassFormulasReferenceTable(t *testing.T) {
	formulas := map[string]func(float64) (float64, error){
		"airmass_young_irvine": AirmassYoungIrvine[float64],
		"airmass_hardie":       AirmassHardie[float64],
		"airmass_rozenberg":    AirmassRozenberg[float64],
		"airmass_kasten_young": AirmassKastenYoung[float64],
		"airmass_young":        AirmassYoung[float64],
		"airmass_pickering":    AirmassPickering[float64],
	}
	rows := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/data/airmass_formulas.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		zd, err1 := strconv.ParseFloat(f[1], 64)
		want, err2 := strconv.ParseFloat(f[2], 64)
		fn := formulas[f[0]]
		if err1 != nil || err2 != nil || fn == nil {
			t.Fatalf("bad row %q", line)
		}
		got, err := fn(zd * math.Pi / 180)
		if err != nil || math.Abs(got-want) > 1e-12*math.Max(math.Abs(want), 1) {
			t.Fatalf("%s at %g deg: got %g (%v), want %g", f[0], zd, got, err, want)
		}
		rows++
	}
	if rows != 111 {
		t.Fatalf("rows %d", rows)
	}
}

func TestAirmassFormulasInvalidInput(t *testing.T) {
	for _, fn := range []func(float64) (float64, error){AirmassYoungIrvine[float64], AirmassHardie[float64], AirmassRozenberg[float64], AirmassKastenYoung[float64], AirmassYoung[float64], AirmassPickering[float64]} {
		for _, z := range []float64{math.NaN(), -0.1, 2} {
			var e *InvalidInputError
			if _, err := fn(z); !errors.As(err, &e) || e.Name != "zenith" {
				t.Fatalf("z=%g: err %v", z, err)
			}
		}
	}
}
