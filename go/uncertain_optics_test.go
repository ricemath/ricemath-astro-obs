package astroobs

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

var opticsProp = map[string]propFn{
	"ab_magnitude":             AbMagnitudePropagate,
	"flux_density_from_ab":     FluxDensityFromAbPropagate,
	"st_magnitude":             StMagnitudePropagate,
	"flux_density_from_st":     FluxDensityFromStPropagate,
	"flux_nu_from_lambda":      FluxNuFromLambdaPropagate,
	"flux_lambda_from_nu":      FluxLambdaFromNuPropagate,
	"plate_scale":              PlateScalePropagate,
	"angular_size":             AngularSizePropagate,
	"size_from_angle":          SizeFromAnglePropagate,
	"focal_plane_angle":        FocalPlaneAnglePropagate,
	"focal_plane_offset":       FocalPlaneOffsetPropagate,
	"diffraction_limit":        DiffractionLimitPropagate,
	"signal_to_noise":          SignalToNoisePropagate,
	"exposure_time":            ExposureTimePropagate,
	"limiting_source_rate":     LimitingSourceRatePropagate,
	"signal_to_noise_ccd":      SignalToNoiseCcdPropagate,
	"exposure_time_ccd":        ExposureTimeCcdPropagate,
	"limiting_source_rate_ccd": LimitingSourceRateCcdPropagate,
}

var opticsSpec = map[string]*uSpec{
	"ab_magnitude":             specAbMagnitude,
	"flux_density_from_ab":     specFluxDensityFromAb,
	"st_magnitude":             specStMagnitude,
	"flux_density_from_st":     specFluxDensityFromSt,
	"flux_nu_from_lambda":      specFluxNuFromLambda,
	"flux_lambda_from_nu":      specFluxLambdaFromNu,
	"plate_scale":              specPlateScale,
	"angular_size":             specAngularSize,
	"size_from_angle":          specSizeFromAngle,
	"focal_plane_angle":        specFocalPlaneAngle,
	"focal_plane_offset":       specFocalPlaneOffset,
	"diffraction_limit":        specDiffractionLimit,
	"signal_to_noise":          specSignalToNoise,
	"exposure_time":            specExposureTime,
	"limiting_source_rate":     specLimitingSourceRate,
	"signal_to_noise_ccd":      specSignalToNoiseCcd,
	"exposure_time_ccd":        specExposureTimeCcd,
	"limiting_source_rate_ccd": specLimitingSourceRateCcd,
}

type opticsUForm = func(m []Measured[float64]) (Uncertain[float64], error)

var opticsU = map[string]opticsUForm{
	"ab_magnitude":         func(m []Measured[float64]) (Uncertain[float64], error) { return AbMagnitudeU(m[0]) },
	"flux_density_from_ab": func(m []Measured[float64]) (Uncertain[float64], error) { return FluxDensityFromAbU(m[0]) },
	"st_magnitude":         func(m []Measured[float64]) (Uncertain[float64], error) { return StMagnitudeU(m[0]) },
	"flux_density_from_st": func(m []Measured[float64]) (Uncertain[float64], error) { return FluxDensityFromStU(m[0]) },
	"flux_nu_from_lambda":  func(m []Measured[float64]) (Uncertain[float64], error) { return FluxNuFromLambdaU(m[0], m[1]) },
	"flux_lambda_from_nu":  func(m []Measured[float64]) (Uncertain[float64], error) { return FluxLambdaFromNuU(m[0], m[1]) },
	"plate_scale":          func(m []Measured[float64]) (Uncertain[float64], error) { return PlateScaleU(m[0]) },
	"angular_size":         func(m []Measured[float64]) (Uncertain[float64], error) { return AngularSizeU(m[0], m[1]) },
	"size_from_angle":      func(m []Measured[float64]) (Uncertain[float64], error) { return SizeFromAngleU(m[0], m[1]) },
	"focal_plane_angle":    func(m []Measured[float64]) (Uncertain[float64], error) { return FocalPlaneAngleU(m[0], m[1]) },
	"focal_plane_offset":   func(m []Measured[float64]) (Uncertain[float64], error) { return FocalPlaneOffsetU(m[0], m[1]) },
	"diffraction_limit":    func(m []Measured[float64]) (Uncertain[float64], error) { return DiffractionLimitU(m[0], m[1]) },
	"signal_to_noise": func(m []Measured[float64]) (Uncertain[float64], error) {
		return SignalToNoiseU(m[0], m[1], m[2], m[3], m[4], m[5])
	},
	"exposure_time": func(m []Measured[float64]) (Uncertain[float64], error) {
		return ExposureTimeU(m[0], m[1], m[2], m[3], m[4], m[5])
	},
	"limiting_source_rate": func(m []Measured[float64]) (Uncertain[float64], error) {
		return LimitingSourceRateU(m[0], m[1], m[2], m[3], m[4], m[5])
	},
	"signal_to_noise_ccd": func(m []Measured[float64]) (Uncertain[float64], error) {
		return SignalToNoiseCcdU(m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7])
	},
	"exposure_time_ccd": func(m []Measured[float64]) (Uncertain[float64], error) {
		return ExposureTimeCcdU(m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7])
	},
	"limiting_source_rate_ccd": func(m []Measured[float64]) (Uncertain[float64], error) {
		return LimitingSourceRateCcdU(m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7])
	},
}

// opticsRows reads the rows of the shared reference data for these functions: name, inputs, gradient.
func opticsRows(t *testing.T, each func(name string, v, want []float64)) int {
	t.Helper()
	rows := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/data/uncertain_reference.tsv")), "\n") {
		c := strings.Split(line, "\t")
		if _, ok := opticsProp[c[0]]; strings.HasPrefix(line, "#") || !ok {
			continue
		}
		n, err := strconv.Atoi(c[1])
		if err != nil {
			t.Fatal(err)
		}
		v, want := make([]float64, n), make([]float64, n)
		for i := range n {
			if v[i], err = strconv.ParseFloat(c[2+i], 64); err != nil {
				t.Fatal(err)
			}
			if want[i], err = strconv.ParseFloat(c[10+i], 64); err != nil {
				t.Fatal(err)
			}
		}
		each(c[0], v, want)
		rows++
	}
	return rows
}

// Given the rows of the shared uncertain reference data, when the Propagate form runs with exact inputs, then the
// value has the bits of the plain call and every gradient agrees with the reference (relative 1e-9).
func TestOpticsReferenceReplay(t *testing.T) {
	seen := map[string]bool{}
	rows := opticsRows(t, func(name string, v, want []float64) {
		seen[name] = true
		p, err := opticsProp[name](v, make([]float64, len(v)), nil)
		if err != nil {
			t.Fatal(name, v, err)
		}
		plain, err := opticsSpec[name].plain(v)
		if err != nil || math.Float64bits(p.Output.Value) != math.Float64bits(plain) || p.Output.StdDev != 0 {
			t.Fatal(name, v, p, plain, err)
		}
		tiny := 1e-30
		for _, w := range want {
			tiny = math.Max(tiny, math.Abs(w)*1e-14)
		}
		for i := range v {
			if math.Abs(p.Gradient[i]-want[i]) > 1e-9*math.Abs(want[i])+tiny {
				t.Fatal(name, v, i, p.Gradient[i], want[i])
			}
		}
	})
	if rows < 32 || len(seen) != len(opticsProp)-2 {
		t.Fatal("rows replayed:", rows, "functions:", len(seen))
	}
}

// Given the two flux conversions, which have no rows in the shared reference data, when the Propagate form runs
// with exact inputs, then the gradient agrees with a central difference of the plain call.
func TestOpticsFluxConversionGradient(t *testing.T) {
	for _, name := range []string{"flux_nu_from_lambda", "flux_lambda_from_nu"} {
		in := []float64{2.5, 5500}
		p, err := opticsProp[name](in, make([]float64, 2), nil)
		if err != nil {
			t.Fatal(name, err)
		}
		for i := range in {
			h := 1e-6 * in[i]
			hi, lo := append([]float64(nil), in...), append([]float64(nil), in...)
			hi[i] += h
			lo[i] -= h
			a, errA := opticsSpec[name].plain(hi)
			b, errB := opticsSpec[name].plain(lo)
			if errA != nil || errB != nil {
				t.Fatal(errA, errB)
			}
			if want := (a - b) / (2 * h); math.Abs(p.Gradient[i]-want) > 1e-6*math.Abs(want) {
				t.Fatal(name, i, p.Gradient[i], want)
			}
		}
	}
}

// Given every function and a 1 % standard deviation, when U runs, then the value has the bits of the plain call and
// the standard deviation equals that of Propagate; the float32 form keeps the plain float32 bits.
// checkOpticsF32 checks the float32 forms of the plate scale and the signal to noise ratio.
func checkOpticsF32(t *testing.T) {
	t.Helper()
	f32, err := PlateScaleU(Measured[float32]{1000, 1})
	pl, errPl := PlateScale(float32(1000))
	if errPl != nil {
		t.Fatal(errPl)
	}
	if err != nil || f32.Value != pl || !(f32.StdDev > 0) {
		t.Fatal(f32, err)
	}
	g32, err := SignalToNoiseU(Measured[float32]{100, 1}, Measured[float32]{5, 0.1}, Measured[float32]{0.1, 0.01}, Measured[float32]{10, 1}, Measured[float32]{25, 0}, Measured[float32]{60, 0})
	gl, errGl := SignalToNoise(float32(100), 5, 0.1, 10, 25, 60)
	if errGl != nil {
		t.Fatal(errGl)
	}
	if err != nil || g32.Value != gl || !(g32.StdDev > 0) {
		t.Fatal(g32, err)
	}
}

func TestOpticsUValueBitsAndStdDev(t *testing.T) {
	if len(opticsU) != len(opticsProp) || len(opticsSpec) != len(opticsProp) {
		t.Fatal(len(opticsU), len(opticsSpec), len(opticsProp))
	}
	first := map[string][]float64{}
	opticsRows(t, func(name string, v, _ []float64) {
		if _, ok := first[name]; !ok {
			first[name] = v
		}
	})
	first["flux_nu_from_lambda"], first["flux_lambda_from_nu"] = []float64{2.5, 5500}, []float64{2.5, 5500}
	for name, in := range first {
		m, sd := make([]Measured[float64], len(in)), make([]float64, len(in))
		for i, v := range in {
			sd[i] = 0.001 * math.Abs(v)
			m[i] = mustM(t, v, sd[i])
		}
		plain, err := opticsSpec[name].plain(in)
		if err != nil {
			t.Fatal(name, err)
		}
		u, err := opticsU[name](m)
		p, err2 := opticsProp[name](in, sd, nil)
		if err != nil || err2 != nil || math.Float64bits(u.Value) != math.Float64bits(plain) || u.StdDev != p.Output.StdDev || !(u.StdDev > 0) || len(p.Gradient) != len(in) {
			t.Fatal(name, u, plain, p, err, err2)
		}
	}
	checkOpticsF32(t)
}

// Given correlated inputs, when propagated, then the variance holds the cross terms; given exact inputs, the
// standard deviation is 0 and the gradient is complete.
func TestOpticsCorrelatedAndExact(t *testing.T) {
	v, s := []float64{100, 5, 0.1, 10, 25, 60}, []float64{1, 0.2, 0.01, 0.5, 0, 0.6}
	r := [][]float64{
		{1, 0.3, 0, 0, 0, 0.2},
		{0.3, 1, -0.5, 0, 0, 0},
		{0, -0.5, 1, 0, 0, 0},
		{0, 0, 0, 1, 0, 0},
		{0, 0, 0, 0, 1, 0},
		{0.2, 0, 0, 0, 0, 1},
	}
	exact, err := SignalToNoisePropagate(v, make([]float64, 6), nil)
	if err != nil || exact.Output.StdDev != 0 || len(exact.Gradient) != 6 {
		t.Fatal(exact, err)
	}
	g := exact.Gradient
	want := 0.0
	for i := range g {
		for j := range g {
			want += g[i] * g[j] * s[i] * s[j] * r[i][j]
		}
	}
	p, err := SignalToNoisePropagate(v, s, r)
	if err != nil || math.Abs(p.Output.StdDev-math.Sqrt(want)) > 1e-12 {
		t.Fatal(p, err, math.Sqrt(want))
	}
	indep, err := SignalToNoisePropagate(v, s, nil)
	if err != nil || indep.Output.StdDev == p.Output.StdDev {
		t.Fatal(indep, p, err)
	}
	two, err := AngularSizePropagate([]float64{10, 1000}, []float64{0.1, 5}, [][]float64{{1, 0.9}, {0.9, 1}})
	if err != nil || !(two.Output.StdDev > 0) {
		t.Fatal(two, err)
	}
	if _, err = AngularSizePropagate([]float64{10, 1000}, []float64{0.1, 5}, [][]float64{{1, 2}, {2, 1}}); !errors.Is(err, ErrBadCorrelation) {
		t.Fatal(err)
	}
	u, err := PlateScaleU(ExactMeasured(1000.0))
	if err != nil || u.StdDev != 0 || u.Warning != nil {
		t.Fatal(u, err)
	}
	e, err := ExposureTimeCcdU(ExactMeasured(10.0), ExactMeasured(100.0), ExactMeasured(5.0), ExactMeasured(0.1),
		ExactMeasured(10.0), ExactMeasured(0.3), ExactMeasured(25.0), ExactMeasured(400.0))
	if err != nil || e.StdDev != 0 {
		t.Fatal(e, err)
	}
}

// Given a bad std_dev, an invalid nominal input or a derivative that is not finite, when U runs, then the typed error comes back.
func TestOpticsRefusals(t *testing.T) {
	for _, sd := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := LimitingSourceRateCcdPropagate([]float64{10, 60, 5, 0.1, 10, 0.3, 25, 400}, []float64{0, 0, 0, 0, 0, 0, sd, 0}, nil)
		var be *BadStdDevError
		if !errors.As(err, &be) || be.Input != "pixels" || !errors.Is(err, ErrBadStdDev) {
			t.Fatal(sd, err)
		}
		_, err = FocalPlaneAnglePropagate([]float64{10, 1000}, []float64{sd, 0}, nil)
		if !errors.As(err, &be) || be.Input != "offset" {
			t.Fatal(sd, err)
		}
		if _, err = NewMeasured(1.0, sd); !errors.Is(err, ErrBadStdDev) {
			t.Fatal(err)
		}
	}
	var ie *InvalidInputError
	if _, err := AbMagnitudeU(mustM(t, -1, 0.1)); !errors.As(err, &ie) || ie.Name != "flux_density" {
		t.Fatal(err)
	}
	if _, err := SignalToNoisePropagate([]float64{1, 2}, []float64{0, 0}, nil); !errors.As(err, &ie) {
		t.Fatal(err)
	}
	var ne *NoValueError
	if _, err := DiffractionLimitU(mustM(t, 1e-6, 1e-8), mustM(t, 1e-6, 1e-8)); !errors.As(err, &ne) {
		t.Fatal(err)
	}
	if _, err := SignalToNoiseU(mustM(t, 0, 0), mustM(t, 0, 0), mustM(t, 0, 0), mustM(t, 0, 0), mustM(t, 1, 0), mustM(t, 1, 0)); !errors.As(err, &ne) {
		t.Fatal(err)
	}
	// 1/x^2 of a tiny focal length overflows the slope: an exact input is tolerated by U, an uncertain one is not.
	d := 1e-160
	if _, err := PlateScaleU(Measured[float64]{d, 0}); err != nil {
		t.Fatal(err)
	}
	_, err := PlateScaleU(Measured[float64]{d, d})
	var ue *UnavailableError
	if !errors.As(err, &ue) || !errors.Is(err, ErrUnavailable) || !strings.Contains(err.Error(), "focal_length") {
		t.Fatal(err)
	}
	if _, err = PlateScalePropagate([]float64{d}, []float64{0}, nil); !errors.Is(err, ErrUnavailable) {
		t.Fatal(err)
	}
}

// Given an input whose two-sigma interval leaves its range, when U runs, then a near_limit warning names it;
// the diffraction limit also warns on the wavelength when 1.22 lambda / D is within two sigma of 1.
func TestOpticsNearLimit(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return mustM(t, v, s) }
	cases := []struct {
		name string
		want string
		u    func() (Uncertain[float64], error)
	}{
		{"signal_to_noise", "sky_rate", func() (Uncertain[float64], error) {
			return SignalToNoiseU(m(100, 1), m(5, 3), m(0.1, 0.01), m(10, 0.5), m(25, 0), m(60, 0))
		}},
		{"focal_plane_offset", "angle", func() (Uncertain[float64], error) { return FocalPlaneOffsetU(m(1.5, 0.05), m(1000, 1)) }},
		{"size_from_angle", "angle", func() (Uncertain[float64], error) { return SizeFromAngleU(m(3, 0.1), m(1000, 1)) }},
		{"flux_nu_from_lambda", "wavelength", func() (Uncertain[float64], error) { return FluxNuFromLambdaU(m(1e-17, 1e-19), m(5500, 3000)) }},
		{"diffraction_limit", "wavelength", func() (Uncertain[float64], error) { return DiffractionLimitU(m(8e-7, 2e-8), m(1e-6, 1e-9)) }},
		{"diffraction_limit_far", "", func() (Uncertain[float64], error) { return DiffractionLimitU(m(5.5e-7, 1e-9), m(0.1, 0.001)) }},
		{"ab_magnitude", "", func() (Uncertain[float64], error) { return AbMagnitudeU(m(3631, 1)) }},
	}
	for _, c := range cases {
		u, err := c.u()
		switch {
		case err != nil:
			t.Fatal(c.name, err)
		case c.want == "" && u.Warning != nil:
			t.Fatal(c.name, u)
		case c.want != "" && (u.Warning == nil || u.Warning.Input != c.want || u.Warning.Kind != WarningNearLimit):
			t.Fatal(c.name, u)
		}
	}
	d, errD := cases[4].u()
	if errD != nil {
		t.Fatal(errD)
	}
	if s := d.String(); !strings.HasSuffix(s, "(warning: near_limit: wavelength)") {
		t.Fatal(s)
	}
}
