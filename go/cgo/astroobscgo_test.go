//go:build cgo

package astroobscgo

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	astroobs "github.com/ricemath/ricemath-astro-obs-rust/go"
	"github.com/ricemath/ricemath-astro-obs-rust/go/internal/fixture"
)

var agreementFunctions = []struct {
	name                 string
	c64, go64, c32, go32 any
}{
	{"airmass_plane_parallel", AirmassPlaneParallel, astroobs.AirmassPlaneParallel[float64], AirmassPlaneParallelF32, astroobs.AirmassPlaneParallel[float32]},
	{"airmass_spherical", AirmassSpherical, astroobs.AirmassSpherical[float64], AirmassSphericalF32, astroobs.AirmassSpherical[float32]},
	{"airmass_exponential", AirmassExponential, astroobs.AirmassExponential[float64], AirmassExponentialF32, astroobs.AirmassExponential[float32]},
	{"refraction_from_apparent", RefractionFromApparent, astroobs.RefractionFromApparent[float64], RefractionFromApparentF32, astroobs.RefractionFromApparent[float32]},
	{"refraction_from_true", RefractionFromTrue, astroobs.RefractionFromTrue[float64], RefractionFromTrueF32, astroobs.RefractionFromTrue[float32]},
	{"differential_refraction", DifferentialRefraction, astroobs.DifferentialRefraction[float64], DifferentialRefractionF32, astroobs.DifferentialRefraction[float32]},
	{"refraction_tan_series", RefractionTanSeries, astroobs.RefractionTanSeries[float64], RefractionTanSeriesF32, astroobs.RefractionTanSeries[float32]},
	{"zenith_distance", ZenithDistance, astroobs.ZenithDistance[float64], ZenithDistanceF32, astroobs.ZenithDistance[float32]},
	{"parallactic_angle", ParallacticAngle, astroobs.ParallacticAngle[float64], ParallacticAngleF32, astroobs.ParallacticAngle[float32]},
	{"hour_angle_at_zenith_distance", HourAngleAtZenithDistance, astroobs.HourAngleAtZenithDistance[float64], HourAngleAtZenithDistanceF32, astroobs.HourAngleAtZenithDistance[float32]},
	{"observed_magnitude", ObservedMagnitude, astroobs.ObservedMagnitude[float64], ObservedMagnitudeF32, astroobs.ObservedMagnitude[float32]},
	{"extra_atmospheric_magnitude", ExtraAtmosphericMagnitude, astroobs.ExtraAtmosphericMagnitude[float64], ExtraAtmosphericMagnitudeF32, astroobs.ExtraAtmosphericMagnitude[float32]},
	{"transmission", Transmission, astroobs.Transmission[float64], TransmissionF32, astroobs.Transmission[float32]},
	{"extinction_from_optical_depth", ExtinctionFromOpticalDepth, astroobs.ExtinctionFromOpticalDepth[float64], ExtinctionFromOpticalDepthF32, astroobs.ExtinctionFromOpticalDepth[float32]},
	{"optical_depth_from_extinction", OpticalDepthFromExtinction, astroobs.OpticalDepthFromExtinction[float64], OpticalDepthFromExtinctionF32, astroobs.OpticalDepthFromExtinction[float32]},
	{"magnitude_from_flux_ratio", MagnitudeFromFluxRatio, astroobs.MagnitudeFromFluxRatio[float64], MagnitudeFromFluxRatioF32, astroobs.MagnitudeFromFluxRatio[float32]},
	{"flux_ratio_from_magnitude", FluxRatioFromMagnitude, astroobs.FluxRatioFromMagnitude[float64], FluxRatioFromMagnitudeF32, astroobs.FluxRatioFromMagnitude[float32]},
	{"magnitude_sum", MagnitudeSum, astroobs.MagnitudeSum[float64], MagnitudeSumF32, astroobs.MagnitudeSum[float32]},
	{"distance_modulus", DistanceModulus, astroobs.DistanceModulus[float64], DistanceModulusF32, astroobs.DistanceModulus[float32]},
	{"distance_from_modulus", DistanceFromModulus, astroobs.DistanceFromModulus[float64], DistanceFromModulusF32, astroobs.DistanceFromModulus[float32]},
	{"absolute_magnitude", AbsoluteMagnitude, astroobs.AbsoluteMagnitude[float64], AbsoluteMagnitudeF32, astroobs.AbsoluteMagnitude[float32]},
	{"magnitude_per_pixel", MagnitudePerPixel, astroobs.MagnitudePerPixel[float64], MagnitudePerPixelF32, astroobs.MagnitudePerPixel[float32]},
	{"count_rate", CountRate, astroobs.CountRate[float64], CountRateF32, astroobs.CountRate[float32]},
	{"ab_magnitude", AbMagnitude, astroobs.AbMagnitude[float64], AbMagnitudeF32, astroobs.AbMagnitude[float32]},
	{"flux_density_from_ab", FluxDensityFromAb, astroobs.FluxDensityFromAb[float64], FluxDensityFromAbF32, astroobs.FluxDensityFromAb[float32]},
	{"st_magnitude", StMagnitude, astroobs.StMagnitude[float64], StMagnitudeF32, astroobs.StMagnitude[float32]},
	{"flux_density_from_st", FluxDensityFromSt, astroobs.FluxDensityFromSt[float64], FluxDensityFromStF32, astroobs.FluxDensityFromSt[float32]},
	{"flux_nu_from_lambda", FluxNuFromLambda, astroobs.FluxNuFromLambda[float64], FluxNuFromLambdaF32, astroobs.FluxNuFromLambda[float32]},
	{"flux_lambda_from_nu", FluxLambdaFromNu, astroobs.FluxLambdaFromNu[float64], FluxLambdaFromNuF32, astroobs.FluxLambdaFromNu[float32]},
	{"plate_scale", PlateScale, astroobs.PlateScale[float64], PlateScaleF32, astroobs.PlateScale[float32]},
	{"angular_size", AngularSize, astroobs.AngularSize[float64], AngularSizeF32, astroobs.AngularSize[float32]},
	{"size_from_angle", SizeFromAngle, astroobs.SizeFromAngle[float64], SizeFromAngleF32, astroobs.SizeFromAngle[float32]},
	{"focal_plane_angle", FocalPlaneAngle, astroobs.FocalPlaneAngle[float64], FocalPlaneAngleF32, astroobs.FocalPlaneAngle[float32]},
	{"focal_plane_offset", FocalPlaneOffset, astroobs.FocalPlaneOffset[float64], FocalPlaneOffsetF32, astroobs.FocalPlaneOffset[float32]},
	{"diffraction_limit", DiffractionLimit, astroobs.DiffractionLimit[float64], DiffractionLimitF32, astroobs.DiffractionLimit[float32]},
	{"signal_to_noise", SignalToNoise, astroobs.SignalToNoise[float64], SignalToNoiseF32, astroobs.SignalToNoise[float32]},
	{"exposure_time", ExposureTime, astroobs.ExposureTime[float64], ExposureTimeF32, astroobs.ExposureTime[float32]},
	{"limiting_source_rate", LimitingSourceRate, astroobs.LimitingSourceRate[float64], LimitingSourceRateF32, astroobs.LimitingSourceRate[float32]},
	{"langley_fit", LangleyFit, astroobs.LangleyFit[float64], LangleyFitF32, astroobs.LangleyFit[float32]},
}

// invoke adapts scalar and slice signatures for the shared fixture rows.
func invoke(f any, args []float64, variant string) (float64, error) {
	fn := reflect.ValueOf(f)
	inputs := make([]reflect.Value, fn.Type().NumIn())
	for i := range inputs {
		typ := fn.Type().In(i)
		if typ.Kind() == reflect.Slice {
			half := len(args) / 2
			inputs[i] = reflect.MakeSlice(typ, half, half)
			for j := range half {
				inputs[i].Index(j).SetFloat(args[i*half+j])
			}
		} else {
			inputs[i] = reflect.New(typ).Elem()
			inputs[i].SetFloat(args[i])
		}
	}
	out := fn.Call(inputs)
	if !out[1].IsNil() {
		err, ok := out[1].Interface().(error)
		if !ok {
			return 0, errors.New("second result is not an error")
		}
		return 0, err
	}
	value := out[0]
	if value.Kind() == reflect.Struct {
		field := "Slope"
		if strings.HasSuffix(variant, "intercept") {
			field = "Intercept"
		}
		value = value.FieldByName(field)
	}
	return value.Float(), nil
}

func arguments(t testing.TB, table *fixture.Table, row []string, bits int) []float64 {
	t.Helper()
	args := make([]float64, 0, 8)
	for i := range 8 {
		text := row[table.Col("a1")+i]
		if text == "-" {
			continue
		}
		v, err := strconv.ParseFloat(text, bits)
		if err != nil {
			t.Fatal(err)
		}
		args = append(args, v)
	}
	return args
}

func errorKind(err error) string {
	var invalid *astroobs.InvalidInputError
	if errors.As(err, &invalid) {
		return "InvalidInput:" + invalid.Name
	}
	if errors.Is(err, astroobs.ErrNoValue) {
		return "NoValue"
	}
	if err != nil {
		return err.Error()
	}
	return "-"
}

// Given every ABI function and fixture row, both implementations meet the oracle bounds.
func TestFixtureAgreement(t *testing.T) {
	for _, bits := range []int{64, 32} {
		file, eps := "values.tsv", 0x1p-52
		if bits == 32 {
			file, eps = "values_f32.tsv", 0x1p-23
		}
		table, err := fixture.Read("../../tests/fixtures/" + file)
		if err != nil {
			t.Fatal(err)
		}
		equal, good := 0, 0
		for _, fn := range agreementFunctions {
			rows := 0
			for _, row := range table.Rows {
				if row[table.Col("function")] != fn.name {
					continue
				}
				rows++
				c, pure := fn.c64, fn.go64
				if bits == 32 {
					c, pure = fn.c32, fn.go32
				}
				args := arguments(t, table, row, bits)
				variant := row[table.Col("variant")]
				y, ce := invoke(c, args, variant)
				g, ge := invoke(pure, args, variant)
				want := row[table.Col("error")]
				if errorKind(ce) != want || errorKind(ge) != want {
					t.Errorf("%s f%d %v: want %s; cgo %v Go %v", fn.name, bits, args, want, ce, ge)
					continue
				}
				if want != "-" {
					continue
				}
				o := number(t, table, row, "o")
				bound := number(t, table, row, "k") * (eps * number(t, table, row, "scale"))
				if math.IsNaN(y) || math.IsNaN(g) || math.Abs(y-o) > bound || math.Abs(g-o) > bound || math.Abs(y-g) > 2*bound {
					t.Errorf("%s f%d %v: cgo %g Go %g oracle %g bound %g", fn.name, bits, args, y, g, o, bound)
				}
				good++
				if math.Float64bits(y) == math.Float64bits(g) {
					equal++
				}
			}
			if rows == 0 {
				t.Errorf("no rows: %s", fn.name)
			}
		}
		t.Logf("f%d equal bits: %d/%d value rows", bits, equal, good)
	}
}

func number(t testing.TB, table *fixture.Table, row []string, column string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(row[table.Col(column)])
	if err != nil || !ok {
		t.Fatalf("%s: %v", column, err)
	}
	return v
}

// Given eight simultaneous callers, each receives its own value and input error.
func TestConcurrentCallDetails(t *testing.T) {
	var wg sync.WaitGroup
	for worker := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for iteration := range 32 {
				z := float64(worker+iteration) / 100
				want, ge := astroobs.AirmassSpherical(z, 700)
				got, ce := AirmassSpherical(z, 700)
				if ge != nil || ce != nil || math.Abs(got-want) > 4*0x1p-52*math.Abs(want) {
					t.Errorf("value %g/%g errors %v/%v", got, want, ce, ge)
				}
				badZ, badRadius := z, -float64(worker+1)
				if worker%2 == 0 {
					badZ = -1
				}
				_, ge = astroobs.AirmassSpherical(badZ, badRadius)
				_, ce = AirmassSpherical(badZ, badRadius)
				var cdetail, gdetail *astroobs.InvalidInputError
				if !errors.As(ce, &cdetail) || !errors.As(ge, &gdetail) || cdetail.Name != gdetail.Name || cdetail.Reason != gdetail.Reason {
					t.Errorf("call details cgo %v Go %v", ce, ge)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmarkFixture(b *testing.B, name string, f any) {
	b.Helper()
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, row := range table.Rows {
		if row[table.Col("function")] != name || row[table.Col("error")] != "-" {
			continue
		}
		args := arguments(b, table, row, 64)
		// Bind concrete calls before timing so reflection does not dominate cgo overhead.
		var call func() (float64, error)
		switch fn := f.(type) {
		case func(float64) (float64, error):
			call = func() (float64, error) { return fn(args[0]) }
		case func(float64, float64, float64, float64, float64, float64) (float64, error):
			call = func() (float64, error) { return fn(args[0], args[1], args[2], args[3], args[4], args[5]) }
		default:
			b.Fatalf("unsupported benchmark %T", f)
		}
		b.ResetTimer()
		for range b.N {
			if _, err := call(); err != nil {
				b.Fatal(err)
			}
		}
		return
	}
	b.Fatal("no successful fixture row")
}

func BenchmarkSignalToNoiseGo(b *testing.B) {
	benchmarkFixture(b, "signal_to_noise", astroobs.SignalToNoise[float64])
}

func BenchmarkSignalToNoiseCgo(b *testing.B) { benchmarkFixture(b, "signal_to_noise", SignalToNoise) }

func BenchmarkAirmassPlaneParallelGo(b *testing.B) {
	benchmarkFixture(b, "airmass_plane_parallel", astroobs.AirmassPlaneParallel[float64])
}

func BenchmarkAirmassPlaneParallelCgo(b *testing.B) {
	benchmarkFixture(b, "airmass_plane_parallel", AirmassPlaneParallel)
}
