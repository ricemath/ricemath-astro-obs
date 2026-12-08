//go:build cgo

package astroobscgo

import (
	"math"
	"testing"

	astroobs "github.com/ricemath/ricemath-astro-obs-rust/go"
	"github.com/ricemath/ricemath-astro-obs-rust/go/internal/fixture"
)

// laterGoFunctions are the 14 functions that the pure Go package has and the cgo package does
// not have yet. Their cgo replay is pending binding work; the pure Go lanes are checked here.
var laterGoFunctions = []struct {
	name     string
	f64, f32 any
}{
	{"optical_depth_power_law", astroobs.OpticalDepthPowerLaw[float64], astroobs.OpticalDepthPowerLaw[float32]},
	{"angstrom_exponent", astroobs.AngstromExponent[float64], astroobs.AngstromExponent[float32]},
	{"rayleigh_optical_depth", astroobs.RayleighOpticalDepth[float64], astroobs.RayleighOpticalDepth[float32]},
	{"magnitude_total", astroobs.MagnitudeTotal[float64], astroobs.MagnitudeTotal[float32]},
	{"surface_brightness", astroobs.SurfaceBrightness[float64], astroobs.SurfaceBrightness[float32]},
	{"apparent_magnitude", astroobs.ApparentMagnitude[float64], astroobs.ApparentMagnitude[float32]},
	{"magnitude_error_from_snr", astroobs.MagnitudeErrorFromSnr[float64], astroobs.MagnitudeErrorFromSnr[float32]},
	{"zenith_distance_rate", astroobs.ZenithDistanceRate[float64], astroobs.ZenithDistanceRate[float32]},
	{"parallactic_angle_rate", astroobs.ParallacticAngleRate[float64], astroobs.ParallacticAngleRate[float32]},
	{"refraction_shell_from_apparent", astroobs.RefractionShellFromApparent[float64], astroobs.RefractionShellFromApparent[float32]},
	{"refraction_shell_from_true", astroobs.RefractionShellFromTrue[float64], astroobs.RefractionShellFromTrue[float32]},
	{"signal_to_noise_ccd", astroobs.SignalToNoiseCcd[float64], astroobs.SignalToNoiseCcd[float32]},
	{"exposure_time_ccd", astroobs.ExposureTimeCcd[float64], astroobs.ExposureTimeCcd[float32]},
	{"limiting_source_rate_ccd", astroobs.LimitingSourceRateCcd[float64], astroobs.LimitingSourceRateCcd[float32]},
}

// freshInvoke calls f like invoke, but passes one slice with all arguments to magnitude_total.
func freshInvoke(name string, f any, args []float64, variant string) (float64, error) {
	if name == "magnitude_total" {
		switch g := f.(type) {
		case func([]float64) (float64, error):
			return g(args)
		case func([]float32) (float32, error):
			list := make([]float32, len(args))
			for i, v := range args {
				list[i] = float32(v)
			}
			y, err := g(list)
			return float64(y), err
		}
	}
	return invoke(f, args, variant)
}

type freshCheck struct {
	lane  string
	label string
	f     any
}

// Given the fresh O table, every Go and cgo function meets abs(y-o) <= k*eps*scale in each lane.
// freshFloat reads one float field of a fresh row and reports a parse error.
func freshFloat(t *testing.T, field string) float64 {
	t.Helper()
	v, _, err := fixture.Float(field)
	if err != nil {
		t.Errorf("fresh row field %q: %v", field, err)
	}
	return v
}

func TestFreshOracleRows(t *testing.T) {
	table, err := fixture.Read("../../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Fatal(err)
	}
	checks := map[string][]freshCheck{}
	for _, fn := range agreementFunctions {
		checks[fn.name] = []freshCheck{
			{"f64", "cgo", fn.c64},
			{"f64", "go", fn.go64},
			{"f32", "cgo", fn.c32},
			{"f32", "go", fn.go32},
		}
	}
	for _, fn := range laterGoFunctions {
		checks[fn.name] = []freshCheck{{"f64", "go", fn.f64}, {"f32", "go", fn.f32}}
	}
	seen, rows := map[string]bool{}, 0
	for _, row := range table.Rows {
		name, variant := row[table.Col("function")], row[table.Col("variant")]
		list, ok := checks[name]
		if !ok {
			t.Errorf("no Go function for fresh row %s", name)
			continue
		}
		seen[name] = true
		o := freshFloat(t, row[table.Col("o")])
		scale := freshFloat(t, row[table.Col("scale")])
		k := freshFloat(t, row[table.Col("k")])
		for _, c := range list {
			bits, eps := 64, 0x1p-52
			if c.lane == "f32" {
				if row[table.Col("types")] == "f64" {
					continue
				}
				bits, eps = 32, 0x1p-23
			}
			y, err := freshInvoke(name, c.f, arguments(t, table, row, bits), variant)
			if err != nil {
				t.Errorf("%s %s %s %v: %v", c.label, c.lane, name, row, err)
				continue
			}
			if bound := k * eps * scale; math.Abs(y-o) > bound {
				t.Errorf("%s %s %s %v: got %g, O %g, bound %g", c.label, c.lane, name, row, y, o, bound)
			}
			rows++
		}
	}
	if len(seen) != len(checks) {
		t.Errorf("fresh rows cover %d of %d functions", len(seen), len(checks))
	}
	if rows < 600 {
		t.Errorf("only %d fresh comparisons", rows)
	}
}

// Given a NaN first input to every cgo function, then alternating failure and success calls, the
// error kind and first input name equal the pure Go ones and each success keeps its value.
func TestFreshAlternatingErrors(t *testing.T) {
	table, err := fixture.Read("../../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Fatal(err)
	}
	first := map[string][]string{}
	for _, row := range table.Rows {
		name := row[table.Col("function")]
		if _, ok := first[name]; !ok {
			first[name] = row
		}
	}
	for _, fn := range agreementFunctions {
		row := first[fn.name]
		if row == nil {
			t.Fatalf("no fresh row for %s", fn.name)
		}
		args := arguments(t, table, row, 64)
		bad := append([]float64(nil), args...)
		bad[0] = math.NaN()
		variant := row[table.Col("variant")]
		good, err := invoke(fn.c64, args, variant)
		if err != nil {
			t.Fatalf("%s: %v", fn.name, err)
		}
		_, goErr := invoke(fn.go64, bad, variant)
		want := errorKind(goErr)
		if want == "-" || want == "NoValue" {
			t.Fatalf("%s: NaN first input gave %q", fn.name, want)
		}
		for range 3 {
			_, cErr := invoke(fn.c64, bad, variant)
			if got := errorKind(cErr); got != want {
				t.Errorf("%s: cgo error %q, Go error %q", fn.name, got, want)
			}
			again, err := invoke(fn.c64, args, variant)
			if err != nil || math.Float64bits(again) != math.Float64bits(good) {
				t.Errorf("%s: success after a failure gave %g, %v; want %g", fn.name, again, err, good)
			}
		}
	}
}
