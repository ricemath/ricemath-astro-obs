package astroobs

import (
	"errors"
	"math"
	"strconv"
	"testing"

	"github.com/ricemath/ricemath-astro-obs-rust/go/internal/fixture"
)

func TestMagnitudeFromFluxRatioReplay(t *testing.T) {
	magnitudeReplay[float64](t)
	magnitudeReplay[float32](t)
}

func magnitudeReplay[T Float](t *testing.T) {
	t.Helper()
	cases := []struct {
		name         string
		rows, errors int
		call         func([]T) (T, error)
	}{
		{"magnitude_from_flux_ratio", 14, 4, func(a []T) (T, error) { return MagnitudeFromFluxRatio(a[0]) }},
		{"flux_ratio_from_magnitude", 16, 4, func(a []T) (T, error) { return FluxRatioFromMagnitude(a[0]) }},
		{"magnitude_sum", 17, 6, func(a []T) (T, error) { return MagnitudeSum(a[0], a[1]) }},
		{"distance_modulus", 13, 4, func(a []T) (T, error) { return DistanceModulus(a[0]) }},
		{"distance_from_modulus", 13, 4, func(a []T) (T, error) { return DistanceFromModulus(a[0]) }},
		{"absolute_magnitude", 13, 7, func(a []T) (T, error) { return AbsoluteMagnitude(a[0], a[1]) }},
		{"magnitude_per_pixel", 12, 7, func(a []T) (T, error) { return MagnitudePerPixel(a[0], a[1]) }},
		{"count_rate", 13, 6, func(a []T) (T, error) { return CountRate(a[0], a[1]) }},
	}
	for i, tc := range cases {
		if is32[T]() {
			tc.errors = []int{5, 5, 6, 4, 5, 7, 7, 7}[i]
			if tc.name == "flux_ratio_from_magnitude" {
				tc.rows = 14
			}
		}
		r, err := replay(tc.name, func(_, _ string, a []T) (T, error) { return tc.call(a) })
		t.Logf("%s %T: %+v", tc.name, T(0), r)
		reject(t, err != nil || r.Rows != tc.rows || r.ErrorRows != tc.errors, "%s: %v; %+v", tc.name, err, r)
	}
}

func TestApparentMagnitudeMagnitudeTotalReplay(t *testing.T) {
	magnitudeExtensionReplay[float64](t, "magsum.tsv")
	magnitudeExtensionReplay[float32](t, "magsum_f32.tsv")
}

func magnitudeExtensionReplay[T Float](t *testing.T, name string) {
	t.Helper()
	table, err := fixture.Read("../tests/data/" + name)
	if err != nil {
		t.Fatal(err)
	}
	reports := map[string]*replayReport{
		"magnitude_total": {}, "surface_brightness": {},
		"apparent_magnitude": {}, "magnitude_error_from_snr": {},
	}
	for _, row := range table.Rows {
		function := row[table.Col("function")]
		r, ok := reports[function]
		if !ok {
			t.Fatalf("unknown function %s", function)
		}
		args := magnitudeFixtureArgs[T](t, table, row)
		y, got := magnitudeExtensionCall(function, args)
		r.Rows++
		for _, failure := range checkReplayRow(table, row, float64(y), got, float64(epsilon[T]()), name+" "+function, r) {
			t.Error(failure)
		}
	}
	for function, want := range map[string][3]int{
		"magnitude_total": {11, 5, 5}, "surface_brightness": {14, 8, 6},
		"apparent_magnitude": {14, 8, 6}, "magnitude_error_from_snr": {11, 5, 6},
	} {
		r := reports[function]
		t.Logf("%s %s %T: %+v", name, function, T(0), r)
		reject(t, [3]int{r.Rows, r.ErrorRows, r.XRows} != want, "%s: %+v", function, r)
	}
}

func magnitudeFixtureArgs[T Float](t *testing.T, table *fixture.Table, row []string) []T {
	t.Helper()
	bits := 64
	if is32[T]() {
		bits = 32
	}
	args := make([]T, 0, 8)
	for _, column := range []string{"a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8"} {
		text := row[table.Col(column)]
		if text == "-" {
			continue
		}
		v, err := strconv.ParseFloat(text, bits)
		if err != nil {
			t.Fatal(err)
		}
		args = append(args, T(v))
	}
	return args
}

func magnitudeExtensionCall[T Float](function string, args []T) (T, error) {
	switch function {
	case "magnitude_total":
		return MagnitudeTotal(args)
	case "surface_brightness":
		return SurfaceBrightness(args[0], args[1])
	case "apparent_magnitude":
		return ApparentMagnitude(args[0], args[1])
	default:
		return MagnitudeErrorFromSnr(args[0])
	}
}

func TestDistanceModulusFluxRatioFromMagnitudeProperties(t *testing.T) {
	magnitudeProperties[float64](t)
	magnitudeProperties[float32](t)
	magnitudeExtensionProperties[float64](t)
	magnitudeExtensionProperties[float32](t)
}

func magnitudeProperties[T Float](t *testing.T) {
	t.Helper()
	eps := epsilon[T]()
	for _, x := range []T{T(1) / T(1000000), 0.5, 2, 1000000} {
		back := must(FluxRatioFromMagnitude(must(MagnitudeFromFluxRatio(x))))
		reject(t, abs(back-x) > 16*eps*x, "%T ratio %g: %g", x, x, back)
	}
	for _, d := range []T{T(1) / T(10), 1, 10, 1000} {
		back := must(DistanceFromModulus(must(DistanceModulus(d))))
		reject(t, abs(back-d) > 16*eps*d, "%T distance %g: %g", d, d, back)
	}
	for _, m := range []T{-5, 0, 12} {
		want := m - T(T(5)*T(0.5)*log10(T(2)))
		sum := must(MagnitudeSum(m, m))
		reject(t, abs(sum-want) > 8*eps*fmax(abs(m), 1), "equal sources: %g", sum)
		absolute := must(AbsoluteMagnitude(m, 10))
		reject(t, abs(absolute-m) > 4*eps*fmax(abs(m), 1), "10 pc: %g", absolute)
		for _, n := range []T{m - 1, m, m + 1} {
			forward, reverse := must(MagnitudeSum(m, n)), must(MagnitudeSum(n, m))
			reject(t, math.Float64bits(float64(forward)) != math.Float64bits(float64(reverse)), "sum symmetry")
			reject(t, forward >= m || forward >= n, "sum brightness")
		}
	}
}

func magnitudeExtensionProperties[T Float](t *testing.T) {
	t.Helper()
	for _, v := range []T{0, 5, 12, 300} {
		for _, m := range []T{-v, v} {
			got := must(MagnitudeTotal([]T{m}))
			reject(t, math.Float64bits(float64(got)) != math.Float64bits(float64(m)), "singleton %g", m)
			for _, n := range []T{m - 40, m, m + 40} {
				total, pair := must(MagnitudeTotal([]T{m, n})), must(MagnitudeSum(m, n))
				reject(t, math.Float64bits(float64(total)) != math.Float64bits(float64(pair)), "pair %g %g", m, n)
			}
			for _, n := range []int{1, 2, 4, 8} {
				input := make([]T, n)
				for i := range input {
					input[i] = m
				}
				term := T(5) * T(0.5) * log10(T(n))
				reject(t, abs(must(MagnitudeTotal(input))-(m-term)) > 16*epsilon[T]()*(abs(m)+term), "equal total %g %d", m, n)
			}
			magnitudeInverseProperties(t, m)
		}
	}
}

func magnitudeInverseProperties[T Float](t *testing.T, m T) {
	t.Helper()
	for _, area := range []T{T(1) / T(100), 1, 4, 100} {
		term := T(5) * T(0.5) * log10(area)
		surface, pixel := must(SurfaceBrightness(m, area)), must(MagnitudePerPixel(m, area))
		bound := 8 * epsilon[T]() * (abs(m) + abs(term))
		reject(t, abs(must(MagnitudePerPixel(surface, area))-m) > bound, "pixel inverse %g %g", m, area)
		reject(t, abs(must(SurfaceBrightness(pixel, area))-m) > bound, "surface inverse %g %g", m, area)
	}
	for _, distance := range []T{T(1) / T(10), 1, 10, 1000} {
		term := T(T(5)*log10(distance)) - T(5)
		apparent, absolute := must(ApparentMagnitude(m, distance)), must(AbsoluteMagnitude(m, distance))
		bound := 8 * epsilon[T]() * (abs(m) + abs(term))
		reject(t, abs(must(AbsoluteMagnitude(apparent, distance))-m) > bound, "absolute inverse %g %g", m, distance)
		reject(t, abs(must(ApparentMagnitude(absolute, distance))-m) > bound, "apparent inverse %g %g", m, distance)
	}
}

func TestMagnitudeFromFluxRatioErrorsAndValidationOrder(t *testing.T) {
	magnitudeValidation[float64](t)
	magnitudeValidation[float32](t)
}

func magnitudeValidation[T Float](t *testing.T) {
	t.Helper()
	nan, inf := T(math.NaN()), T(math.Inf(1))
	for _, bad := range []T{0, -1, nan, inf, -inf} {
		_, err := MagnitudeFromFluxRatio(bad)
		checkInvalid(t, err, "ratio")
	}
	for _, tc := range []struct {
		call func(T, T) (T, error)
		name string
	}{
		{AbsoluteMagnitude[T], "magnitude"},
		{MagnitudeSum[T], "magnitude_1"},
		{MagnitudePerPixel[T], "surface_brightness"},
		{CountRate[T], "magnitude"},
		{SurfaceBrightness[T], "magnitude"},
		{ApparentMagnitude[T], "absolute"},
	} {
		for _, bad := range []T{nan, inf, -inf} {
			_, err := tc.call(bad, inf)
			checkInvalid(t, err, tc.name)
		}
	}
	_, err := FluxRatioFromMagnitude(T(-800))
	reject(t, !errors.Is(err, ErrNoValue), "flux overflow: %v", err)
	for _, input := range [][]T{nil, {}, {0, nan}, {0, inf}, {0, -inf}} {
		_, err := MagnitudeTotal(input)
		checkInvalid(t, err, "magnitudes")
	}
}

func TestMagnitudeErrorFromSnrExtremesAndValidationOrder(t *testing.T) {
	magnitudeExtremes[float64](t, math.MaxFloat64, math.SmallestNonzeroFloat64)
	magnitudeExtremes[float32](t, math.MaxFloat32, math.SmallestNonzeroFloat32)
}

func magnitudeExtremes[T Float](t *testing.T, maximum, smallest T) {
	t.Helper()
	for _, input := range [][]T{{-maximum, maximum}, {maximum, -maximum}} {
		got := must(MagnitudeTotal(input))
		reject(t, math.Float64bits(float64(got)) != math.Float64bits(float64(-maximum)), "extreme total %g", got)
	}
	_, err := MagnitudeErrorFromSnr(smallest)
	var noValue *NoValueError
	reject(t, !errors.As(err, &noValue), "SNR overflow: %v", err)
	reject(t, must(MagnitudeErrorFromSnr(maximum)) <= 0, "SNR underflow")
}
