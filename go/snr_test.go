package astroobs

import (
	"errors"
	"fmt"
	"io/fs"
	"math"
	"regexp"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/astro-obs/internal/fixture"
)

func snrCalls[T Float]() map[string]func([]T) (T, error) {
	return map[string]func([]T) (T, error){
		"signal_to_noise":          func(a []T) (T, error) { return SignalToNoise(a[0], a[1], a[2], a[3], a[4], a[5]) },
		"exposure_time":            func(a []T) (T, error) { return ExposureTime(a[0], a[1], a[2], a[3], a[4], a[5]) },
		"limiting_source_rate":     func(a []T) (T, error) { return LimitingSourceRate(a[0], a[1], a[2], a[3], a[4], a[5]) },
		"signal_to_noise_ccd":      func(a []T) (T, error) { return SignalToNoiseCcd(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]) },
		"exposure_time_ccd":        func(a []T) (T, error) { return ExposureTimeCcd(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]) },
		"limiting_source_rate_ccd": func(a []T) (T, error) { return LimitingSourceRateCcd(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]) },
	}
}

// Given the generated tables, when replayed, then both types meet routes O and X and match errors.
func TestSignalToNoiseExposureTimeLimitingSourceRateReplay(t *testing.T) {
	t.Run("f64", snrReplay[float64])
	t.Run("f32", snrReplay[float32])
}

func snrReplay[T Float](t *testing.T) {
	t.Helper()
	calls := snrCalls[T]()
	for _, tc := range []struct {
		name string
		rows int
	}{
		{"signal_to_noise", 28}, {"exposure_time", 28}, {"limiting_source_rate", 26},
	} {
		r, err := replay(tc.name, func(_, _ string, a []T) (T, error) { return calls[tc.name](a) })
		t.Logf("%s: %+v", tc.name, r)
		reject(t, err != nil || r.Rows != tc.rows || r.ErrorRows != 21, "%s: %+v %v", tc.name, r, err)
	}
}

func TestSignalToNoiseCcdExposureTimeCcdLimitingSourceRateCcdReplay(t *testing.T) {
	t.Run("f64", ccdReplay[float64])
	t.Run("f32", ccdReplay[float32])
}

func ccdReplay[T Float](t *testing.T) {
	t.Helper()
	file, bits := "ccdeq.tsv", 64
	if is32[T]() {
		file, bits = "ccdeq_f32.tsv", 32
	}
	table, err := fixture.Parse(repoFile(t, "tests/data/"+file))
	if err != nil {
		t.Fatal(err)
	}
	calls := snrCalls[T]()
	reports := make(map[string]*replayReport)
	for _, row := range table.Rows {
		name := row[table.Col("function")]
		call, ok := calls[name]
		if !ok || !strings.HasSuffix(name, "_ccd") {
			t.Fatalf("unexpected CCD function %s", name)
		}
		reject(t, row[table.Col("variant")] != "-", "unexpected variant: %v", row)
		args := make([]T, 8)
		for i := range args {
			v, err := strconv.ParseFloat(row[table.Col(fmt.Sprintf("a%d", i+1))], bits)
			if err != nil {
				t.Fatal(err)
			}
			args[i] = T(v)
		}
		r := reports[name]
		if r == nil {
			r = &replayReport{}
			reports[name] = r
		}
		r.Rows++
		y, err := call(args)
		for _, failure := range checkReplayRow(table, row, float64(y), err, float64(epsilon[T]()), file+" "+name, r) {
			t.Error(failure)
		}
	}
	total := 0
	for name, r := range reports {
		t.Logf("%s %s: %+v", file, name, *r)
		reject(t, r.Rows < 11, "%s missing rows", name)
		total += r.Rows
	}
	reject(t, len(reports) != 3 || total != 110, "CCD replay: %d functions, %d rows", len(reports), total)
}

func TestSignalToNoiseExposureTimeLimitingSourceRateProperties(t *testing.T) {
	t.Run("f64", snrProperties[float64])
	t.Run("f32", snrProperties[float32])
}

func snrProperties[T Float](t *testing.T) {
	t.Helper()
	s, b, d, r, n, exposure := T(100), T(20), T(1)/100, T(5), T(25), T(300)
	for _, wanted := range []T{3, 10, 100} {
		time := must(ExposureTime(wanted, s, b, d, r, n))
		got := must(SignalToNoise(s, b, d, r, n, time))
		reject(t, abs(got-wanted) > 32*epsilon[T]()*wanted, "exposure inverse: %g", got)
		rate := must(LimitingSourceRate(wanted, exposure, b, d, r, n))
		got = must(SignalToNoise(rate, b, d, r, n, exposure))
		reject(t, abs(got-wanted) > 32*epsilon[T]()*wanted, "rate inverse: %g", got)
	}
	ratio := must(SignalToNoise(s, 0, 0, 0, n, exposure))
	expected := sqrt(s * exposure)
	reject(t, abs(ratio-expected) > 4*epsilon[T]()*expected, "shot noise")
	doubled := must(SignalToNoise(s, 0, 0, 0, n, 2*exposure))
	reject(t, abs(doubled-T(sqrt(T(2))*ratio)) > 4*epsilon[T]()*doubled, "exposure scaling")
	ratio = must(SignalToNoise(s, b, d, r, n, exposure))
	reject(t, must(SignalToNoise(s, b, d, r, n, 2*exposure)) <= ratio, "longer exposure")
	reject(t, must(SignalToNoise(s, b, d, 2*r, n, exposure)) >= ratio, "read noise")
	_, err := SignalToNoise(T(0), 0, 0, 0, 4, 10)
	var noValue *NoValueError
	reject(t, !errors.As(err, &noValue), "zero variance: %v", err)
	_, err = ExposureTime(T(10), 0, b, d, r, n)
	checkInvalid(t, err, "source_rate")
}

func TestSignalToNoiseCcdExposureTimeCcdLimitingSourceRateCcdProperties(t *testing.T) {
	t.Run("f64", ccdProperties[float64])
	t.Run("f32", ccdProperties[float32])
}

func ccdProperties[T Float](t *testing.T) {
	t.Helper()
	s, b, d, r, n, exposure, q := T(100), T(20), T(1)/100, T(5), T(25), T(300), T(10)
	maxT := largestFloat[T]()
	for i, pair := range [][2]T{
		{must(SignalToNoiseCcd(s, b, d, r, 0, n, maxT, exposure)), must(SignalToNoise(s, b, d, r, n, exposure))},
		{must(ExposureTimeCcd(q, s, b, d, r, 0, n, maxT)), must(ExposureTime(q, s, b, d, r, n))},
		{must(LimitingSourceRateCcd(q, exposure, b, d, r, 0, n, maxT)), must(LimitingSourceRate(q, exposure, b, d, r, n))},
	} {
		reject(t, math.Float64bits(float64(pair[0])) != math.Float64bits(float64(pair[1])), "base model limit %d", i)
	}
	for _, g := range []T{0, 3} {
		for _, sky := range []T{n, n * 1000, maxT} {
			ratio := must(SignalToNoiseCcd(s, b, d, r, g, n, sky, exposure))
			for _, pair := range [][2]T{
				{must(ExposureTimeCcd(ratio, s, b, d, r, g, n, sky)), exposure},
				{must(LimitingSourceRateCcd(ratio, exposure, b, d, r, g, n, sky)), s},
			} {
				reject(t, abs(pair[0]-pair[1]) > 64*epsilon[T]()*abs(pair[1]), "CCD inverse: %v", pair)
			}
		}
	}
	ratio := must(SignalToNoiseCcd(s, b, d, r, 1, n, n, exposure))
	reject(t, ratio >= must(SignalToNoiseCcd(s, b, d, r, 1, n, n*2, exposure)), "sky estimate noise")
	reject(t, ratio >= must(SignalToNoiseCcd(s, b, d, r, 0, n, n, exposure)), "digitization noise")
	for _, tc := range []struct {
		a    []T
		name string
	}{
		{[]T{s, b, d, r, -1, n, T(math.NaN()), 0}, "digitization_noise"},
		{[]T{s, b, d, r, 0, maxT, 1, 0}, "exposure"},
	} {
		_, err := snrCalls[T]()["signal_to_noise_ccd"](tc.a)
		checkInvalid(t, err, tc.name)
	}
}

// Given invalid inputs, when evaluated, then errors.As exposes the first Rust input name.
func TestSignalToNoiseValidationOrder(t *testing.T) {
	for _, tc := range []struct {
		name   string
		fields []string
		base   []float64
	}{
		{"signal_to_noise", []string{"source_rate", "sky_rate", "dark_rate", "read_noise", "pixels", "exposure"}, []float64{100, 20, 0.01, 5, 25, 300}},
		{"exposure_time", []string{"snr", "source_rate", "sky_rate", "dark_rate", "read_noise", "pixels"}, []float64{10, 100, 20, 0.01, 5, 25}},
		{"limiting_source_rate", []string{"snr", "exposure", "sky_rate", "dark_rate", "read_noise", "pixels"}, []float64{10, 300, 20, 0.01, 5, 25}},
		{"signal_to_noise_ccd", []string{"source_rate", "sky_rate", "dark_rate", "read_noise", "digitization_noise", "pixels", "sky_pixels", "exposure"}, []float64{100, 20, 0.01, 5, 1, 25, 100, 300}},
		{"exposure_time_ccd", []string{"snr", "source_rate", "sky_rate", "dark_rate", "read_noise", "digitization_noise", "pixels", "sky_pixels"}, []float64{10, 100, 20, 0.01, 5, 1, 25, 100}},
		{"limiting_source_rate_ccd", []string{"snr", "exposure", "sky_rate", "dark_rate", "read_noise", "digitization_noise", "pixels", "sky_pixels"}, []float64{10, 300, 20, 0.01, 5, 1, 25, 100}},
	} {
		for i, field := range tc.fields {
			for _, bad := range []float64{-1, math.NaN(), math.Inf(1), math.Inf(-1)} {
				args := append([]float64(nil), tc.base...)
				for j := i; j < len(args); j++ {
					args[j] = bad
				}
				_, err := snrCalls[float64]()[tc.name](args)
				checkInvalid(t, err, field)
			}
		}
	}
}

// Given the public Rust modules, when inspected, then their functions equal the Go inventory.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"airmass_plane_parallel":         AirmassPlaneParallel[float64],
		"airmass_spherical":              AirmassSpherical[float64],
		"airmass_exponential":            AirmassExponential[float64],
		"airmass_young_irvine":           AirmassYoungIrvine[float64],
		"airmass_hardie":                 AirmassHardie[float64],
		"airmass_rozenberg":              AirmassRozenberg[float64],
		"airmass_kasten_young":           AirmassKastenYoung[float64],
		"airmass_young":                  AirmassYoung[float64],
		"airmass_pickering":              AirmassPickering[float64],
		"observed_magnitude":             ObservedMagnitude[float64],
		"extra_atmospheric_magnitude":    ExtraAtmosphericMagnitude[float64],
		"transmission":                   Transmission[float64],
		"extinction_from_optical_depth":  ExtinctionFromOpticalDepth[float64],
		"optical_depth_from_extinction":  OpticalDepthFromExtinction[float64],
		"langley_fit":                    LangleyFit[float64],
		"optical_depth_power_law":        OpticalDepthPowerLaw[float64],
		"angstrom_exponent":              AngstromExponent[float64],
		"rayleigh_optical_depth":         RayleighOpticalDepth[float64],
		"ab_magnitude":                   AbMagnitude[float64],
		"flux_density_from_ab":           FluxDensityFromAb[float64],
		"st_magnitude":                   StMagnitude[float64],
		"flux_density_from_st":           FluxDensityFromSt[float64],
		"flux_nu_from_lambda":            FluxNuFromLambda[float64],
		"flux_lambda_from_nu":            FluxLambdaFromNu[float64],
		"zenith_distance":                ZenithDistance[float64],
		"parallactic_angle":              ParallacticAngle[float64],
		"hour_angle_at_zenith_distance":  HourAngleAtZenithDistance[float64],
		"zenith_distance_rate":           ZenithDistanceRate[float64],
		"parallactic_angle_rate":         ParallacticAngleRate[float64],
		"magnitude_from_flux_ratio":      MagnitudeFromFluxRatio[float64],
		"flux_ratio_from_magnitude":      FluxRatioFromMagnitude[float64],
		"magnitude_sum":                  MagnitudeSum[float64],
		"distance_modulus":               DistanceModulus[float64],
		"distance_from_modulus":          DistanceFromModulus[float64],
		"absolute_magnitude":             AbsoluteMagnitude[float64],
		"magnitude_per_pixel":            MagnitudePerPixel[float64],
		"count_rate":                     CountRate[float64],
		"magnitude_total":                MagnitudeTotal[float64],
		"surface_brightness":             SurfaceBrightness[float64],
		"apparent_magnitude":             ApparentMagnitude[float64],
		"magnitude_error_from_snr":       MagnitudeErrorFromSnr[float64],
		"plate_scale":                    PlateScale[float64],
		"angular_size":                   AngularSize[float64],
		"size_from_angle":                SizeFromAngle[float64],
		"focal_plane_angle":              FocalPlaneAngle[float64],
		"focal_plane_offset":             FocalPlaneOffset[float64],
		"diffraction_limit":              DiffractionLimit[float64],
		"refraction_from_apparent":       RefractionFromApparent[float64],
		"refraction_from_true":           RefractionFromTrue[float64],
		"differential_refraction":        DifferentialRefraction[float64],
		"refraction_tan_series":          RefractionTanSeries[float64],
		"refraction_shell_from_apparent": RefractionShellFromApparent[float64],
		"refraction_shell_from_true":     RefractionShellFromTrue[float64],
		"signal_to_noise":                SignalToNoise[float64],
		"exposure_time":                  ExposureTime[float64],
		"limiting_source_rate":           LimitingSourceRate[float64],
		"signal_to_noise_ccd":            SignalToNoiseCcd[float64],
		"exposure_time_ccd":              ExposureTimeCcd[float64],
		"limiting_source_rate_ccd":       LimitingSourceRateCcd[float64],
	}
	checkRustInventory(t, ports)
}

// checkRustInventory compares the public Rust functions with the Go inventory.
func checkRustInventory(t *testing.T, ports map[string]any) {
	t.Helper()
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z][a-z0-9_]*)`)
	pendingGo := pendingGoNames()
	seen := make(map[string]bool)
	seenPending := make(map[string]bool)
	for _, module := range []string{"airmass", "chapman", "extinction", "fluxdensity", "horizon", "magnitude", "platescale", "refraction", "snr"} {
		source, _, _ := strings.Cut(readSnrRustModule(t, module), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			if pendingGo[name] {
				reject(t, ports[name] != nil, "pendingGo name %s has a Go function", name)
				seenPending[name] = true
				continue
			}
			reject(t, seen[name], "duplicate Rust function %s", name)
			seen[name] = true
			reject(t, ports[name] == nil, "Rust function %s has no Go port", name)
		}
	}
	for name := range pendingGo {
		reject(t, !seenPending[name], "pendingGo name %s is absent from Rust", name)
	}
	for name := range ports {
		reject(t, !seen[name], "Go inventory function %s absent from Rust", name)
	}
	reject(t, len(ports) != 59 || len(seen) != 59, "inventory: Go %d, Rust %d", len(ports), len(seen))
}

func readSnrRustModule(t *testing.T, module string) string {
	t.Helper()
	data, err := fs.ReadFile(repoDir(t, "src"), module+".rs")
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// pendingGoText holds the exact pendingGo names, one for each Rust uncertain form.
const pendingGoText = `
	magnitude_total_u
	ab_magnitude_with
	flux_density_from_ab_with
	st_magnitude_with
	flux_density_from_st_with
	rayleigh_optical_depth_with
	ab_magnitude_propagate
	ab_magnitude_u
	ab_magnitude_u_f32
	absolute_magnitude_propagate
	absolute_magnitude_u
	absolute_magnitude_u_f32
	airmass_exponential_propagate
	airmass_exponential_u
	airmass_exponential_u_f32
	airmass_plane_parallel_propagate
	airmass_plane_parallel_u
	airmass_plane_parallel_u_f32
	airmass_spherical_propagate
	airmass_spherical_u
	airmass_spherical_u_f32
	angstrom_exponent_propagate
	angstrom_exponent_u
	angstrom_exponent_u_f32
	angular_size_propagate
	angular_size_u
	angular_size_u_f32
	apparent_magnitude_propagate
	apparent_magnitude_u
	apparent_magnitude_u_f32
	count_rate_propagate
	count_rate_u
	count_rate_u_f32
	differential_refraction_propagate
	differential_refraction_u
	differential_refraction_u_f32
	diffraction_limit_propagate
	diffraction_limit_u
	diffraction_limit_u_f32
	distance_from_modulus_propagate
	distance_from_modulus_u
	distance_from_modulus_u_f32
	distance_modulus_propagate
	distance_modulus_u
	distance_modulus_u_f32
	exposure_time_ccd_propagate
	exposure_time_ccd_u
	exposure_time_ccd_u_f32
	exposure_time_propagate
	exposure_time_u
	exposure_time_u_f32
	extinction_from_optical_depth_propagate
	extinction_from_optical_depth_u
	extinction_from_optical_depth_u_f32
	extra_atmospheric_magnitude_propagate
	extra_atmospheric_magnitude_u
	extra_atmospheric_magnitude_u_f32
	flux_density_from_ab_propagate
	flux_density_from_ab_u
	flux_density_from_ab_u_f32
	flux_density_from_st_propagate
	flux_density_from_st_u
	flux_density_from_st_u_f32
	flux_lambda_from_nu_propagate
	flux_lambda_from_nu_u
	flux_lambda_from_nu_u_f32
	flux_nu_from_lambda_propagate
	flux_nu_from_lambda_u
	flux_nu_from_lambda_u_f32
	flux_ratio_from_magnitude_propagate
	flux_ratio_from_magnitude_u
	flux_ratio_from_magnitude_u_f32
	focal_plane_angle_propagate
	focal_plane_angle_u
	focal_plane_angle_u_f32
	focal_plane_offset_propagate
	focal_plane_offset_u
	focal_plane_offset_u_f32
	hour_angle_at_zenith_distance_propagate
	hour_angle_at_zenith_distance_u
	hour_angle_at_zenith_distance_u_f32
	limiting_source_rate_ccd_propagate
	limiting_source_rate_ccd_u
	limiting_source_rate_ccd_u_f32
	limiting_source_rate_propagate
	limiting_source_rate_u
	limiting_source_rate_u_f32
	magnitude_error_from_snr_propagate
	magnitude_error_from_snr_u
	magnitude_error_from_snr_u_f32
	magnitude_from_flux_ratio_propagate
	magnitude_from_flux_ratio_u
	magnitude_from_flux_ratio_u_f32
	magnitude_per_pixel_propagate
	magnitude_per_pixel_u
	magnitude_per_pixel_u_f32
	magnitude_sum_propagate
	magnitude_sum_u
	magnitude_sum_u_f32
	observed_magnitude_propagate
	observed_magnitude_u
	observed_magnitude_u_f32
	optical_depth_from_extinction_propagate
	optical_depth_from_extinction_u
	optical_depth_from_extinction_u_f32
	optical_depth_power_law_propagate
	optical_depth_power_law_u
	optical_depth_power_law_u_f32
	parallactic_angle_propagate
	parallactic_angle_rate_propagate
	parallactic_angle_rate_u
	parallactic_angle_rate_u_f32
	parallactic_angle_u
	parallactic_angle_u_f32
	plate_scale_propagate
	plate_scale_u
	plate_scale_u_f32
	rayleigh_optical_depth_propagate
	rayleigh_optical_depth_u
	rayleigh_optical_depth_u_f32
	refraction_from_apparent_propagate
	refraction_from_apparent_u
	refraction_from_apparent_u_f32
	refraction_from_true_propagate
	refraction_from_true_u
	refraction_from_true_u_f32
	refraction_shell_from_apparent_propagate
	refraction_shell_from_apparent_u
	refraction_shell_from_apparent_u_f32
	refraction_shell_from_true_propagate
	refraction_shell_from_true_u
	refraction_shell_from_true_u_f32
	refraction_tan_series_propagate
	refraction_tan_series_u
	refraction_tan_series_u_f32
	signal_to_noise_ccd_propagate
	signal_to_noise_ccd_u
	signal_to_noise_ccd_u_f32
	signal_to_noise_propagate
	signal_to_noise_u
	signal_to_noise_u_f32
	size_from_angle_propagate
	size_from_angle_u
	size_from_angle_u_f32
	st_magnitude_propagate
	st_magnitude_u
	st_magnitude_u_f32
	surface_brightness_propagate
	surface_brightness_u
	surface_brightness_u_f32
	transmission_propagate
	transmission_u
	transmission_u_f32
	zenith_distance_propagate
	zenith_distance_rate_propagate
	zenith_distance_rate_u
	zenith_distance_rate_u_f32
	zenith_distance_u
	zenith_distance_u_f32
`

// pendingGoNames lists each Rust uncertain form (the _u, _u_f32 and _propagate functions) that Go does
// not have yet. The Go row for uncertain numbers empties this list.
func pendingGoNames() map[string]bool {
	pending := make(map[string]bool)
	for _, name := range strings.Fields(pendingGoText) {
		pending[name] = true
	}
	return pending
}
