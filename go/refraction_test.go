package astroobs

import (
	"errors"
	"fmt"
	"math"
	"testing"

	"github.com/ricemath/ricemath-astro-obs-rust/go/internal/fixture"
)

func TestRefractionFromApparentReplay(t *testing.T) {
	refractionReplay[float64](t)
	refractionReplay[float32](t)
	shellReplay[float64](t)
	shellReplay[float32](t)
}

func refractionReplay[T Float](t *testing.T) {
	t.Helper()
	ar, tr := 72, 76
	if is32[T]() {
		ar, tr = 70, 72
	}
	for _, tc := range []struct {
		name         string
		f            func(T, T) (T, error)
		rows, errors int
	}{
		{"refraction_from_apparent", RefractionFromApparent[T], ar, 28}, {"refraction_from_true", RefractionFromTrue[T], tr, 6},
	} {
		r, err := replay2(tc.name, tc.f)
		t.Logf("%s %T: %+v", tc.name, T(0), r)
		reject(t, err != nil || r.Rows != tc.rows || r.ErrorRows != tc.errors, "%v %+v", err, r)
	}
	for _, tc := range []struct {
		name         string
		f            func(T, T, T) (T, error)
		rows, errors int
	}{
		{"differential_refraction", DifferentialRefraction[T], 159, 9}, {"refraction_tan_series", RefractionTanSeries[T], 155, 11},
	} {
		r, err := replay3(tc.name, tc.f)
		t.Logf("%s %T: %+v", tc.name, T(0), r)
		reject(t, err != nil || r.Rows != tc.rows || r.ErrorRows != tc.errors, "%v %+v", err, r)
	}
}

func shellReplay[T Float](t *testing.T) {
	t.Helper()
	name := "shellrefraction.tsv"
	if is32[T]() {
		name = "shellrefraction_f32.tsv"
	}
	table, err := fixture.Read("../tests/data/" + name)
	if err != nil {
		t.Fatal(err)
	}
	reports := map[string]*replayReport{}
	for _, row := range table.Rows {
		function := row[table.Col("function")]
		args := make([]T, 0, 3)
		for _, col := range []string{"a1", "a2", "a3"} {
			v, _, err := fixture.Float(row[table.Col(col)])
			if err != nil {
				t.Fatal(err)
			}
			args = append(args, T(v))
		}
		var y T
		switch function {
		case "refraction_shell_from_apparent":
			y, err = RefractionShellFromApparent(args[0], args[1], args[2])
		case "refraction_shell_from_true":
			y, err = RefractionShellFromTrue(args[0], args[1], args[2])
		default:
			t.Fatalf("unknown function %s", function)
		}
		if reports[function] == nil {
			reports[function] = &replayReport{}
		}
		report := reports[function]
		report.Rows++
		for _, failure := range checkReplayRow(table, row, float64(y), err, float64(epsilon[T]()), fmt.Sprintf("%s %s %v", name, function, args), report) {
			t.Error(failure)
		}
	}
	total := 0
	for function, r := range reports {
		t.Logf("%s %T: %+v", function, T(0), *r)
		total += r.Rows
	}
	reject(t, total != 91 || len(reports) != 2, "shell rows %d", total)
}

func TestRefractionFromTrueLargeIndexApproachesTrueZenith(t *testing.T) {
	reject(t, math.Abs(must(RefractionFromTrue(0.5, 1e200))-0.5) > 4*epsilon[float64](), "large index f64")
	reject(t, abs(must(RefractionFromTrue(float32(0.5), float32(1e20)))-0.5) > 4*epsilon[float32](), "large index f32")
}

func TestRefractionFromTrueReturnsApparentRefraction(t *testing.T) {
	for _, z := range []float64{0.1, 0.5, 1, 1.4} {
		r := must(RefractionFromApparent(z, 1.000293))
		reject(t, math.Abs(must(RefractionFromTrue(z+r, 1.000293))-r) > 1e-15, "inverse z=%g", z)
	}
}

func TestRefractionFromApparentZenithUnitIndexAndMonotonicity(t *testing.T) {
	for _, f := range []func(float64, float64) (float64, error){RefractionFromApparent[float64], RefractionFromTrue[float64]} {
		for _, n := range []float64{1, 1.000293, 1.5} {
			reject(t, math.Float64bits(must(f(0, n))) != 0, "zenith n=%g", n)
		}
		for _, z := range []float64{0, 0.1, 1, 1.5, math.Pi / 2} {
			reject(t, math.Float64bits(must(f(z, 1))) != 0, "unit index z=%g", z)
		}
	}
	previous := 0.0
	for _, z := range []float64{0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1, 1.1, 1.2, 1.3, 1.4, 1.5} {
		r := must(RefractionFromApparent(z, 1.000293))
		reject(t, r <= previous, "monotonic z=%g", z)
		previous = r
	}
}

func TestDifferentialRefractionDifferenceAndSign(t *testing.T) {
	for _, z := range []float64{0, 0.1, 0.5, 1, 1.4, 1.5} {
		d := must(DifferentialRefraction(z, 1.000293, 1.0003))
		diff := must(RefractionFromTrue(z, 1.0003)) - must(RefractionFromTrue(z, 1.000293))
		swapped := must(DifferentialRefraction(z, 1.0003, 1.000293))
		reject(t, math.Abs(d-diff) > 1e-17, "difference z=%g: %g %g", z, d, diff)
		if z <= 0 {
			reject(t, d != 0 || swapped != 0, "zero differential")
		} else {
			reject(t, d <= 0 || swapped >= 0, "sign z=%g", z)
		}
	}
}

func TestRefractionTanSeriesLinearCoefficients(t *testing.T) {
	for _, v := range [][3]float64{{0.1, 0.000283, -3.2e-7}, {0.5, 1, -0.5}, {1, -1, 0.25}, {1.2, 0.000283, 1}, {1.5, 1, 0}} {
		z, a, b := v[0], v[1], v[2]
		ab := must(RefractionTanSeries(z, a, b))
		delta := must(RefractionTanSeries(z, a, 0)) + must(RefractionTanSeries(z, 0, b)) - ab
		reject(t, math.Abs(delta) > 4*epsilon[float64]()*(1+math.Abs(ab)), "linearity %v", v)
	}
}

func TestRefractionFromApparentNoRayAndLowIndex(t *testing.T) {
	_, err := RefractionFromApparent(1.5, 1.5)
	reject(t, !errors.Is(err, ErrNoValue), "no ray: %v", err)
	_, err = RefractionFromApparent(1.5, 0.99)
	checkInvalid(t, err, "index")
}

func TestRefractionShellProperties(t *testing.T) {
	shellProperties[float64](t)
	shellProperties[float32](t)
}

func shellProperties[T Float](t *testing.T) {
	t.Helper()
	for _, n := range []T{1, T(1) + T(1)/T(3000), T(13) / T(10)} {
		for _, r := range []T{10, 800, 1e6} {
			reject(t, must(RefractionShellFromApparent(T(0), n, r)) != 0 || must(RefractionShellFromTrue(T(0), n, r)) != 0, "shell zenith")
			for _, z := range []T{T(1) / T(1000), 0.5, 0.75} {
				shell := must(RefractionShellFromApparent(z, n, r))
				back := must(RefractionShellFromTrue(z+shell, n, r))
				plane := must(RefractionFromApparent(z, n))
				reject(t, abs(shell-back) > 64*epsilon[T]()*(z+shell), "shell inverse %g %g %g", z, n, r)
				reject(t, shell > plane+T(64*epsilon[T]()*plane), "shell curvature")
			}
		}
	}
	n, z, r := T(1)+T(3)/T(10000), T(0.5), T(1e12)
	shell, plane := must(RefractionShellFromApparent(z, n, r)), must(RefractionFromApparent(z, n))
	reject(t, abs(shell-plane) > 64*epsilon[T]()*(plane+T(n*tan(z))), "plane limit")
}

func TestRefractionShellValidationOrderAndHorizon(t *testing.T) {
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -1, 2} {
		_, err := RefractionShellFromApparent(bad, 0, 0)
		checkInvalid(t, err, "apparent_zenith")
		_, err = RefractionShellFromTrue(bad, 0, 0)
		checkInvalid(t, err, "true_zenith")
	}
	for _, f := range []func(float64, float64, float64) (float64, error){RefractionShellFromApparent[float64], RefractionShellFromTrue[float64]} {
		for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), 0} {
			_, err := f(0, bad, 0)
			checkInvalid(t, err, "index")
			_, err = f(0, 1, bad)
			checkInvalid(t, err, "radius_ratio")
		}
	}
	_, err := RefractionShellFromTrue(0.5, 1, math.MaxFloat64)
	checkInvalid(t, err, "radius_ratio")
	z := math.Pi / 2
	r := must(RefractionShellFromTrue(z, 1.3, 800))
	reject(t, math.Abs(must(RefractionShellFromApparent(z-r, 1.3, 800))-r) > 64*epsilon[float64]()*(1+z), "shell horizon")
}

func TestRefractionShellExtremeFiniteIndicesAndRadiusRatios(t *testing.T) {
	shellSubnormal(t, math.SmallestNonzeroFloat64, math.MaxFloat64)
	shellSubnormal(t, float32(math.SmallestNonzeroFloat32), float32(math.MaxFloat32))
	for _, r := range []float64{math.SmallestNonzeroFloat64, 800, math.MaxFloat64 / 4} {
		got := must(RefractionShellFromTrue(0.5, math.MaxFloat64, r))
		reject(t, !isFinite(got) || got < 0 || got > 0.5, "extreme shell %g", got)
	}
}

func shellSubnormal[T Float](t *testing.T, r, n T) {
	t.Helper()
	got := must(RefractionShellFromApparent(T(0.5), n, r))
	leading := (n * r) * sin(T(0.5))
	reject(t, abs(got-leading) > 64*epsilon[T]()*leading, "subnormal %T: %g %g", r, got, leading)
}
