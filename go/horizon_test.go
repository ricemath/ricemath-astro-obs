package astroobs

import (
	"errors"
	"math"
	"strconv"
	"testing"

	"github.com/ricemath/ricemath-astro-obs-rust/go/internal/fixture"
)

func TestHourAngleAtZenithDistanceParallacticAngleReplay(t *testing.T) {
	horizonReplay[float64](t)
	horizonReplay[float32](t)
}

func horizonReplay[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		name         string
		f            func(T, T, T) (T, error)
		rows, errors int
	}{
		{"zenith_distance", ZenithDistance[T], 177, 9},
		{"parallactic_angle", ParallacticAngle[T], 157, 9},
		{"hour_angle_at_zenith_distance", HourAngleAtZenithDistance[T], 210, 142},
	} {
		r, err := replay3(c.name, c.f)
		t.Logf("%s %T: %+v", c.name, T(0), r)
		reject(t, err != nil || r.Rows != c.rows || r.ErrorRows != c.errors, "%s: %v; %+v", c.name, err, r)
	}
}

func TestParallacticAngleRateZenithDistanceRateReplay(t *testing.T) {
	horizonRateReplay[float64](t)
	horizonRateReplay[float32](t)
}

func horizonRateReplay[T Float](t *testing.T) {
	t.Helper()
	file, bits := "horizonrate.tsv", 64
	if is32[T]() {
		file, bits = "horizonrate_f32.tsv", 32
	}
	table, err := fixture.Read("../tests/data/" + file)
	if err != nil {
		t.Fatal(err)
	}
	reports := map[string]*replayReport{}
	noValues := map[string]int{}
	for _, row := range table.Rows {
		name := row[table.Col("function")]
		if reports[name] == nil {
			reports[name] = &replayReport{}
		}
		r := reports[name]
		r.Rows++
		var a [3]T
		for i := range a {
			a[i] = T(must(strconv.ParseFloat(row[table.Col("a1")+i], bits)))
		}
		f := ZenithDistanceRate[T]
		switch name {
		case "zenith_distance_rate":
		case "parallactic_angle_rate":
			f = ParallacticAngleRate[T]
		default:
			t.Fatalf("unknown function %s", name)
		}
		y, e := f(a[0], a[1], a[2])
		if errors.Is(e, ErrNoValue) {
			noValues[name]++
		}
		for _, failure := range checkReplayRow(table, row, float64(y), e, float64(epsilon[T]()), name, r) {
			t.Error(failure)
		}
		if e == nil {
			checkRateDerivative(t, table, row, name)
		}
	}
	total := 0
	for name, r := range reports {
		t.Logf("%s %T: %+v", name, T(0), *r)
		total += r.Rows
		reject(t, r.Rows != 46 || r.Rows-r.ErrorRows < 29 || r.ErrorRows-noValues[name] < 14 || noValues[name] < 2, "rate counts: %+v", *r)
	}
	reject(t, total != 92 || len(reports) != 2, "rate rows=%d functions=%d", total, len(reports))
}

func checkRateDerivative(t *testing.T, table *fixture.Table, row []string, name string) {
	t.Helper()
	o, _, e1 := fixture.Float(row[table.Col("o")])
	x, present, e2 := fixture.Float(row[table.Col("x")])
	scale, _, e3 := fixture.Float(row[table.Col("scale")])
	k, _, e4 := fixture.Float(row[table.Col("k")])
	reject(t, errors.Join(e1, e2, e3, e4) != nil || !present || !isFinite(scale) || scale < 0 || k < 1 || math.Abs(o-x) > 2*epsilon[float64]()*scale, "independent derivative %s", name)
}

func TestHourAngleAtZenithDistanceInverseAndParallacticAngleSymmetry(t *testing.T) {
	dec, lat := 0.5, 0.6981
	for _, z := range []float64{0.3, 0.9, 1.2} {
		h := must(HourAngleAtZenithDistance(z, dec, lat))
		reject(t, math.Abs(must(ZenithDistance(h, dec, lat))-z) > 1e-12, "inverse z=%g", z)
	}
	for _, h := range []float64{0.3, 1.2, 3} {
		west, east := must(ZenithDistance(h, dec, lat)), must(ZenithDistance(-h, dec, lat))
		reject(t, math.Float64bits(west) != math.Float64bits(east), "zenith symmetry h=%g", h)
		west, east = must(ParallacticAngle(h, dec, lat)), must(ParallacticAngle(-h, dec, lat))
		reject(t, math.Float64bits(-west) != math.Float64bits(east), "angle symmetry h=%g", h)
	}
	for _, c := range [][2]float64{{0.5, 0.6981}, {0.5, -0.5}, {0, 0.6981}, {0.5, 0}} {
		z := must(ZenithDistance(0, c[0], c[1]))
		reject(t, math.Abs(z-math.Abs(c[1]-c[0])) > 4*epsilon[float64](), "meridian zenith %v", c)
		q := math.Float64bits(must(ParallacticAngle(0, c[0], c[1])))
		reject(t, q != math.Float64bits(0) && q != math.Float64bits(math.Pi), "meridian angle %v", c)
	}
}

func TestParallacticAngleF32AgreesWithF64AwayFromZenith(t *testing.T) {
	for _, c := range []struct {
		narrow     func(float32, float32, float32) (float32, error)
		wide       func(float64, float64, float64) (float64, error)
		first, dec []float32
	}{
		{ZenithDistance[float32], ZenithDistance[float64], []float32{0.3, 1.2, 3}, []float32{-0.3, 0.5, 1.2}},
		{ParallacticAngle[float32], ParallacticAngle[float64], []float32{0.3, 1.2, 3}, []float32{-0.3, 0.5, 1.2}},
		{HourAngleAtZenithDistance[float32], HourAngleAtZenithDistance[float64], []float32{1, 1.3, 1.5}, []float32{-0.3, 0, 0.5}},
	} {
		for _, h := range c.first {
			for _, d := range c.dec {
				for _, l := range []float32{-0.5, 0, 0.6981} {
					narrow, wide := must(c.narrow(h, d, l)), must(c.wide(float64(h), float64(d), float64(l)))
					reject(t, math.Abs(float64(narrow)-wide) > 16*float64(epsilon[float32]()), "precision h=%g d=%g l=%g", h, d, l)
				}
			}
		}
	}
}

func TestParallacticAngleRateMeridianAndSymmetries(t *testing.T) {
	for _, lat := range []float64{-1, 0, 0.7, 1.4} {
		for _, dec := range []float64{-0.8, 0.2, 1.2} {
			reject(t, math.Float64bits(must(ZenithDistanceRate(0, dec, lat))) != math.Float64bits(0), "meridian rate")
			for _, h := range []float64{1e-6, 0.2, 1, 2.8} {
				z, q := must(ZenithDistanceRate(h, dec, lat)), must(ParallacticAngleRate(h, dec, lat))
				nz, nq := must(ZenithDistanceRate(-h, dec, lat)), must(ParallacticAngleRate(-h, dec, lat))
				reject(t, math.Float64bits(nz) != math.Float64bits(-z) || math.Float64bits(nq) != math.Float64bits(q), "rate symmetry")
				reject(t, math.Abs(z) > math.Cos(lat)+16*epsilon[float64](), "rate bound")
			}
		}
	}
}

func TestParallacticAngleRateCentralDifferences(t *testing.T) {
	for _, h := range []float64{0.1, 0.6, 1.7, 2.8} {
		for _, dec := range []float64{-0.8, 0.2, 1.2} {
			for _, lat := range []float64{-1, 0, 0.7, 1.4} {
				for _, c := range []struct {
					rate, angle func(float64, float64, float64) (float64, error)
				}{
					{ZenithDistanceRate[float64], ZenithDistance[float64]},
					{ParallacticAngleRate[float64], ParallacticAngle[float64]},
				} {
					rate := must(c.rate(h, dec, lat))
					diff := (must(c.angle(h+1e-6, dec, lat)) - must(c.angle(h-1e-6, dec, lat))) / 2e-6
					reject(t, math.Abs(rate-diff) > 1e-6*math.Abs(rate), "h=%g dec=%g lat=%g: %g %g", h, dec, lat, rate, diff)
				}
			}
		}
	}
}

func TestParallacticAngleRateValidationOrderAndExtremes(t *testing.T) {
	for _, f := range []func(float64, float64, float64) (float64, error){ZenithDistanceRate[float64], ParallacticAngleRate[float64]} {
		for _, c := range []struct {
			a    [3]float64
			name string
		}{
			{[3]float64{math.NaN(), math.Inf(1), math.NaN()}, "hour_angle"},
			{[3]float64{0, math.NaN(), math.Inf(1)}, "declination"},
			{[3]float64{0, 0, math.NaN()}, "latitude"},
		} {
			_, err := f(c.a[0], c.a[1], c.a[2])
			assertFluxInput(t, err, c.name)
		}
		reject(t, !isFinite(must(f(math.MaxFloat64, 0.2, 0.7))), "maximum hour angle")
		for _, a := range [][3]float64{{0, 0.7, 0.7}, {math.SmallestNonzeroFloat64, 0, 0}} {
			_, err := f(a[0], a[1], a[2])
			reject(t, !errors.Is(err, ErrNoValue), "singular rate: %v", err)
		}
	}
	_, err := HourAngleAtZenithDistance(0.1, -1.2, 0.6981)
	reject(t, !errors.Is(err, ErrNoValue), "unreachable zenith: %v", err)
	for _, f := range []func(float64, float64, float64) (float64, error){ZenithDistance[float64], ParallacticAngle[float64], HourAngleAtZenithDistance[float64]} {
		_, err = f(0.3, 0.5, 1.6)
		assertFluxInput(t, err, "latitude")
	}
}
