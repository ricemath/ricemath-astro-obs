package astroobs

import (
	"errors"
	"math"
	"strconv"
	"testing"

	"github.com/ricemath/ricemath-astro-obs-rust/go/internal/fixture"
)

func TestObservedMagnitudeExtinctionReplay(t *testing.T) {
	extinctionReplay[float64](t, 30)
	extinctionReplay[float32](t, 29)
}

func extinctionReplay[T Float](t *testing.T, transmissionRows int) {
	t.Helper()
	check := func(name string, r replayReport, err error, rows, errorRows int) {
		t.Helper()
		t.Logf("%s %T: %+v", name, T(0), r)
		reject(t, err != nil || r.Rows != rows || r.ErrorRows != errorRows, "%s: %v; %+v", name, err, r)
	}
	r, e := replay3("observed_magnitude", ObservedMagnitude[T])
	check("observed", r, e, 73, 9)
	r, e = replay3("extra_atmospheric_magnitude", ExtraAtmosphericMagnitude[T])
	check("extra", r, e, 74, 9)
	r, e = replay2("transmission", Transmission[T])
	check("transmission", r, e, transmissionRows, 6)
	r, e = replay1("extinction_from_optical_depth", ExtinctionFromOpticalDepth[T])
	check("extinction", r, e, 10, 3)
	r, e = replay1("optical_depth_from_extinction", OpticalDepthFromExtinction[T])
	check("depth", r, e, 10, 3)
	r, e = replayFit("langley_fit", LangleyFit[T])
	check("fit", r, e, 16, 4)
}

func TestOpticalDepthPowerLawAngstromExponentReplay(t *testing.T) {
	waveReplay[float64](t)
	waveReplay[float32](t)
}

func waveReplay[T Float](t *testing.T) {
	t.Helper()
	file, bits := "wavelaw.tsv", 64
	if is32[T]() {
		file, bits = "wavelaw_f32.tsv", 32
	}
	table, err := fixture.Read("../tests/data/" + file)
	if err != nil {
		t.Fatal(err)
	}
	reports := map[string]*replayReport{}
	for _, row := range table.Rows {
		name := row[table.Col("function")]
		if reports[name] == nil {
			reports[name] = &replayReport{}
		}
		r := reports[name]
		r.Rows++
		a := waveArgs[T](t, table, row, bits)
		var y T
		var e error
		switch name {
		case "optical_depth_power_law":
			y, e = OpticalDepthPowerLaw(a[0], a[1], a[2], a[3])
		case "angstrom_exponent":
			y, e = AngstromExponent(a[0], a[1], a[2], a[3])
		case "rayleigh_optical_depth":
			y, e = RayleighOpticalDepth(a[0], a[1], a[2], a[3], a[4])
		default:
			t.Fatalf("unknown function %s", name)
		}
		for _, failure := range checkReplayRow(table, row, float64(y), e, float64(epsilon[T]()), name, r) {
			t.Error(failure)
		}
	}
	total := 0
	for name, r := range reports {
		t.Logf("%s %T: %+v", name, T(0), *r)
		total += r.Rows
		reject(t, r.Rows < 8 || r.ErrorRows < 3 || r.ErrorRows >= r.Rows, "counts: %+v", *r)
	}
	reject(t, total != 74 || len(reports) != 3, "wave rows=%d functions=%d", total, len(reports))
}

func waveArgs[T Float](t *testing.T, table *fixture.Table, row []string, bits int) []T {
	t.Helper()
	a := make([]T, 0, 8)
	for _, column := range []string{"a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8"} {
		s := row[table.Col(column)]
		if s == "-" {
			continue
		}
		v, err := strconv.ParseFloat(s, bits)
		if err != nil {
			t.Fatal(err)
		}
		a = append(a, T(v))
	}
	return a
}

func TestObservedMagnitudeLangleyFitRouteP(t *testing.T) {
	extinctionProperties[float64](t)
	extinctionProperties[float32](t)
}

func extinctionProperties[T Float](t *testing.T) {
	t.Helper()
	eps := epsilon[T]()
	for _, m := range []T{-1, 12.5} {
		for _, k := range []T{T(1) / 10, T(3) / 10} {
			for _, x := range []T{1, T(27) / 10} {
				got := must(ExtraAtmosphericMagnitude(must(ObservedMagnitude(m, k, x)), k, x))
				reject(t, abs(got-m) > 4*eps*fmax(abs(m), k*x), "magnitude inverse")
			}
		}
	}
	for _, tau := range []T{0, T(1) / 10, 1, 2} {
		k := must(ExtinctionFromOpticalDepth(tau))
		reject(t, abs(must(OpticalDepthFromExtinction(k))-tau) > 4*eps, "depth inverse")
		for _, x := range []T{0, 1, T(27) / 10} {
			got := float64(must(Transmission(tau, x)))
			reject(t, math.Abs(got-math.Pow(10, -0.4*float64(k)*float64(x))) > 8*float64(eps), "transmission")
		}
	}
	x, y := []T{1, 2, 3, 4, 5, 6}, make([]T, 6)
	for i, v := range x {
		y[i] = T(T(1)/5*v) + 12
	}
	for range 2 {
		line := mustFit(t, x, y)
		reject(t, abs(line.Slope-T(1)/5) > 64*eps || abs(line.Intercept-12) > 64*eps, "line: %+v", line)
		for i, j := 0, len(x)-1; i < j; i, j = i+1, j-1 {
			x[i], x[j] = x[j], x[i]
			y[i], y[j] = y[j], y[i]
		}
	}
	line := mustFit(t, []T{-1, 1}, []T{1, 3})
	reject(t, abs(line.Slope-1) > eps || abs(line.Intercept-2) > eps, "negative airmass")
	nan := T(math.NaN())
	for _, c := range []struct {
		x, y []T
		name string
	}{
		{x[:3], y[:2], "magnitude"},
		{x[:1], y[:1], "airmass"},
		{nil, []T{1}, "magnitude"},
		{nil, nil, "airmass"},
		{[]T{1, nan}, []T{nan, 1}, "airmass"},
		{x[:2], []T{nan, 1}, "magnitude"},
	} {
		_, err := LangleyFit(c.x, c.y)
		checkInvalid(t, err, c.name)
	}
	for _, constant := range []T{1, T(1) / 10} {
		_, err := LangleyFit([]T{constant, constant, constant, constant, constant, constant}, y)
		reject(t, !errors.Is(err, ErrNoValue), "constant fit: %v", err)
	}
}

func mustFit[T Float](t *testing.T, x, y []T) LineFit[T] {
	t.Helper()
	line, err := LangleyFit(x, y)
	if err != nil {
		t.Fatal(err)
	}
	return line
}

func checkInvalid(t *testing.T, err error, name string) {
	t.Helper()
	var invalid *InvalidInputError
	reject(t, !errors.As(err, &invalid) || invalid.Name != name, "want %s: %v", name, err)
}

func TestObservedMagnitudeBoundaryAndResultChecks(t *testing.T) {
	reject(t, must(Transmission(math.MaxFloat64, math.MaxFloat64)) != 0 || must(Transmission(float32(0), float32(math.MaxFloat32))) != 1, "transmission limits")
	reject(t, must(ObservedMagnitude(12.0, -0.5, 2.0)) != 11, "negative coefficient")
	_, err := ObservedMagnitude(math.NaN(), math.NaN(), -1.0)
	checkInvalid(t, err, "magnitude")
	_, err = ExtraAtmosphericMagnitude(0.0, math.NaN(), -1.0)
	checkInvalid(t, err, "coefficient")
	_, err = ObservedMagnitude(math.MaxFloat64, math.MaxFloat64, 2.0)
	reject(t, !errors.Is(err, ErrNoValue), "overflow: %v", err)
	_, err = ExtraAtmosphericMagnitude(-math.MaxFloat64, math.MaxFloat64, 2.0)
	reject(t, !errors.Is(err, ErrNoValue), "overflow: %v", err)
	tau := -0.5
	k := must(ExtinctionFromOpticalDepth(tau))
	reject(t, abs(must(OpticalDepthFromExtinction(k))-tau) > 4*epsilon[float64](), "negative depth")
}

func TestOpticalDepthPowerLawProperties(t *testing.T) {
	waveProperties[float64](t)
	waveProperties[float32](t)
}

func waveProperties[T Float](t *testing.T) {
	t.Helper()
	eps := epsilon[T]()
	for _, tau := range []T{0, T(1) / 10, 1} {
		for _, alpha := range []T{0, T(13) / 10, 4, -T(1) / 2} {
			got := must(OpticalDepthPowerLaw(tau, T(11)/20, T(11)/20, alpha))
			reject(t, math.Float64bits(float64(got)) != math.Float64bits(float64(tau)), "reference depth")
		}
	}
	l1, l2 := T(11)/20, T(121)/200
	span := abs(ln(l2 / l1))
	for _, alpha := range []T{0, T(13) / 10, 4, -T(1) / 2} {
		t1 := must(OpticalDepthPowerLaw(T(3)/10, l1, T(1)/2, alpha))
		t2 := must(OpticalDepthPowerLaw(T(3)/10, l2, T(1)/2, alpha))
		got := must(AngstromExponent(t1, l1, t2, l2))
		reject(t, abs(got-alpha) > 64*eps*(abs(alpha)+1)/span, "exponent: %g vs %g", got, alpha)
	}
	for _, l := range []T{T(3) / 10, T(11) / 20, 2, T(11) / 5} {
		p := T(1013) / 10
		ray := must(RayleighOpticalDepth(T(1)/10, l, T(11)/20, p, p))
		law := must(OpticalDepthPowerLaw(T(1)/10, l, T(11)/20, T(4)))
		reject(t, abs(ray-law) > 32*eps*abs(law), "Rayleigh equivalence")
		twice := must(RayleighOpticalDepth(T(1)/10, l, T(11)/20, 2*p, p))
		reject(t, math.Float64bits(float64(twice)) != math.Float64bits(float64(2*ray)), "pressure scaling")
	}
}
