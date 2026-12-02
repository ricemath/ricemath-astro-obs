package astroobs

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-astro-obs-rust/go/internal/fixture"
)

func TestPlateScaleRefractionReplayAndLimits(t *testing.T) {
	opticsReplay[float64](t)
	opticsReplay[float32](t)
	reject(t, math.Abs(must(AngularSize(1e-6, 1.0))-1e-6) > 1e-18, "small angle")
	for _, f := range []float64{1, 2000} {
		reject(t, math.Float64bits(must(PlateScale(f))) != math.Float64bits(1/f), "axis scale")
	}
	expected := 1.2196698912665045 * 5.5e-7 / 8.2
	reject(t, math.Abs(must(DiffractionLimit(5.5e-7, 8.2))-expected) > 1e-12*expected, "small angle")
	_, err := DiffractionLimit(0.21, 0.1)
	reject(t, !errors.Is(err, ErrNoValue), "no ring: %v", err)
	for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := PlateScale(bad)
		checkInvalid(t, err, "focal_length")
	}
	for _, tc := range []struct {
		f    func(float64, float64) (float64, error)
		a    float64
		name string
	}{
		{AngularSize[float64], -1, "size"},
		{SizeFromAngle[float64], math.NaN(), "angle"},
		{FocalPlaneAngle[float64], math.Inf(1), "offset"},
		{FocalPlaneOffset[float64], math.NaN(), "angle"},
		{FocalPlaneOffset[float64], -math.Pi / 2, "angle"},
		{FocalPlaneOffset[float64], math.Pi / 2, "angle"},
		{DiffractionLimit[float64], 0, "wavelength"},
	} {
		_, err := tc.f(tc.a, 0)
		checkInvalid(t, err, tc.name)
	}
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
	shellSubnormal(t, math.SmallestNonzeroFloat64, math.MaxFloat64)
	shellSubnormal(t, float32(math.SmallestNonzeroFloat32), float32(math.MaxFloat32))
	for _, r := range []float64{math.SmallestNonzeroFloat64, 800, math.MaxFloat64 / 4} {
		got := must(RefractionShellFromTrue(0.5, math.MaxFloat64, r))
		reject(t, !isFinite(got) || got < 0 || got > 0.5, "extreme shell %g", got)
	}
}

func opticsReplay[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		call         func([]T) (T, error)
		rows, errors int
	}{
		{"plate_scale", func(a []T) (T, error) { return PlateScale(a[0]) }, 8, 4},
		{"angular_size", func(a []T) (T, error) { return AngularSize(a[0], a[1]) }, 22, 7},
		{"size_from_angle", func(a []T) (T, error) { return SizeFromAngle(a[0], a[1]) }, 21, 7},
		{"focal_plane_angle", func(a []T) (T, error) { return FocalPlaneAngle(a[0], a[1]) }, 17, 7},
		{"focal_plane_offset", func(a []T) (T, error) { return FocalPlaneOffset(a[0], a[1]) }, 21, 7},
		{"diffraction_limit", func(a []T) (T, error) { return DiffractionLimit(a[0], a[1]) }, 20, 10},
		{"refraction_from_apparent", func(a []T) (T, error) { return RefractionFromApparent(a[0], a[1]) }, 72, 28},
		{"refraction_from_true", func(a []T) (T, error) { return RefractionFromTrue(a[0], a[1]) }, 76, 6},
		{"differential_refraction", func(a []T) (T, error) { return DifferentialRefraction(a[0], a[1], a[2]) }, 159, 9},
		{"refraction_tan_series", func(a []T) (T, error) { return RefractionTanSeries(a[0], a[1], a[2]) }, 155, 11},
	} {
		if rows := (map[string]int{"refraction_from_apparent": 70, "refraction_from_true": 72})[tc.name]; is32[T]() && rows > 0 {
			tc.rows = rows
		}
		r, err := replay(tc.name, func(_, _ string, a []T) (T, error) { return tc.call(a) })
		t.Logf("%s %T: %+v", tc.name, T(0), r)
		reject(t, err != nil || r.Rows != tc.rows || r.ErrorRows != tc.errors, "%s: %v %+v", tc.name, err, r)
	}
	name := "shellrefraction.tsv"
	if is32[T]() {
		name = "shellrefraction_f32.tsv"
	}
	table, err := fixture.Read("../tests/data/" + name)
	if err != nil {
		t.Fatal(err)
	}
	reports := map[string]*replayReport{"refraction_shell_from_apparent": {}, "refraction_shell_from_true": {}}
	for _, row := range table.Rows {
		function := row[table.Col("function")]
		args := magnitudeFixtureArgs[T](t, table, row)
		f := map[string]func(T, T, T) (T, error){
			"refraction_shell_from_apparent": RefractionShellFromApparent[T],
			"refraction_shell_from_true":     RefractionShellFromTrue[T],
		}[function]
		if f == nil {
			t.Fatalf("unknown function %s", function)
		}
		y, got := f(args[0], args[1], args[2])
		report := reports[function]
		report.Rows++
		for _, failure := range checkReplayRow(table, row, float64(y), got, float64(epsilon[T]()), name+" "+function, report) {
			t.Error(failure)
		}
	}
	for function, r := range reports {
		t.Logf("%s %T: %+v", function, T(0), *r)
	}
	reject(t, len(table.Rows) != 91 || len(reports) != 2, "shell rows %d", len(table.Rows))
	plateInverse[T](t)
}

func plateInverse[T Float](t *testing.T) {
	t.Helper()
	for _, s := range []T{1e-6, 36, 2000} {
		back := must(SizeFromAngle(must(AngularSize(s, T(2000))), T(2000)))
		reject(t, abs(back-s) > 16*epsilon[T]()*s, "size %g: %g", s, back)
	}
	for _, o := range []T{-50, 10} {
		back := must(FocalPlaneOffset(must(FocalPlaneAngle(o, T(2000))), T(2000)))
		reject(t, abs(back-o) > 16*epsilon[T]()*abs(o), "offset %g: %g", o, back)
	}
	for _, n := range []T{1, T(1) + T(1)/T(3000), T(13) / T(10)} {
		for _, r := range []T{10, 800, 1e6} {
			reject(t, must(RefractionShellFromApparent(T(0), n, r)) != 0 || must(RefractionShellFromTrue(T(0), n, r)) != 0, "shell zenith")
			for _, z := range []T{T(1) / T(1000), 0.5, 0.75} {
				shell, plane := must(RefractionShellFromApparent(z, n, r)), must(RefractionFromApparent(z, n))
				back := must(RefractionShellFromTrue(z+shell, n, r))
				reject(t, abs(shell-back) > 64*epsilon[T]()*(z+shell), "shell inverse %g %g %g", z, n, r)
				reject(t, shell > plane+T(64*epsilon[T]()*plane), "shell curvature")
			}
		}
	}
	n, z, r := T(1)+T(3)/T(10000), T(0.5), T(1e12)
	shell, plane := must(RefractionShellFromApparent(z, n, r)), must(RefractionFromApparent(z, n))
	reject(t, abs(shell-plane) > 64*epsilon[T]()*(plane+T(n*tan(z))), "plane limit")
}
