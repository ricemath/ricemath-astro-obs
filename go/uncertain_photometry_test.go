package astroobs

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

type propFn = func(value, stdDev []float64, corr [][]float64) (Propagated[float64], error)

var photometryProp = map[string]propFn{
	"magnitude_from_flux_ratio":     MagnitudeFromFluxRatioPropagate,
	"flux_ratio_from_magnitude":     FluxRatioFromMagnitudePropagate,
	"magnitude_sum":                 MagnitudeSumPropagate,
	"distance_modulus":              DistanceModulusPropagate,
	"distance_from_modulus":         DistanceFromModulusPropagate,
	"absolute_magnitude":            AbsoluteMagnitudePropagate,
	"magnitude_per_pixel":           MagnitudePerPixelPropagate,
	"count_rate":                    CountRatePropagate,
	"surface_brightness":            SurfaceBrightnessPropagate,
	"apparent_magnitude":            ApparentMagnitudePropagate,
	"magnitude_error_from_snr":      MagnitudeErrorFromSnrPropagate,
	"observed_magnitude":            ObservedMagnitudePropagate,
	"extra_atmospheric_magnitude":   ExtraAtmosphericMagnitudePropagate,
	"transmission":                  TransmissionPropagate,
	"extinction_from_optical_depth": ExtinctionFromOpticalDepthPropagate,
	"optical_depth_from_extinction": OpticalDepthFromExtinctionPropagate,
	"optical_depth_power_law":       OpticalDepthPowerLawPropagate,
	"angstrom_exponent":             AngstromExponentPropagate,
	"rayleigh_optical_depth":        RayleighOpticalDepthPropagate,
	"ozone_column_from_dobson":      OzoneColumnFromDobsonPropagate,
	"ozone_optical_depth":           OzoneOpticalDepthPropagate,
	"ozone_extinction_magnitude":    OzoneExtinctionMagnitudePropagate,
}

// Given the rows of the shared uncertain reference data, when the Propagate form runs with exact inputs,
// then every gradient agrees with the reference (relative 1e-9).
func TestPhotometryReferenceReplay(t *testing.T) {
	rows := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/data/uncertain_reference.tsv")), "\n") {
		c := strings.Split(line, "\t")
		f, ok := photometryProp[c[0]]
		if strings.HasPrefix(line, "#") || !ok {
			continue
		}
		n, _ := strconv.Atoi(c[1])
		v, want := make([]float64, n), make([]float64, n)
		for i := range n {
			v[i], _ = strconv.ParseFloat(c[2+i], 64)
			want[i], _ = strconv.ParseFloat(c[10+i], 64)
		}
		p, err := f(v, make([]float64, n), nil)
		if err != nil {
			t.Fatal(c[0], v, err)
		}
		tiny := 1e-30
		for _, w := range want {
			tiny = math.Max(tiny, math.Abs(w)*1e-14)
		}
		for i := range n {
			if math.Abs(p.Gradient[i]-want[i]) > 1e-9*math.Abs(want[i])+tiny {
				t.Fatal(c[0], v, i, p.Gradient[i], want[i])
			}
		}
		rows++
	}
	if rows < 25 {
		t.Fatal("rows replayed:", rows)
	}
}

// Given every function, when U runs for float64 and float32, then the value has the bits of the plain call and the
// standard deviation of U equals that of Propagate (float32 within rounding).
func TestPhotometryUValueBitsAndStdDev(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return mustM(t, v, s) }
	cases := []struct {
		name  string
		plain float64
		u     Uncertain[float64]
		prop  Propagated[float64]
	}{}
	add := func(name string, plain float64, u Uncertain[float64], err error, in []float64) {
		if err != nil {
			t.Fatal(name, err)
		}
		sd := make([]float64, len(in))
		for i := range sd {
			sd[i] = 0.01 * math.Abs(in[i])
		}
		p, err := photometryProp[name](in, sd, nil)
		if err != nil {
			t.Fatal(name, err)
		}
		cases = append(cases, struct {
			name  string
			plain float64
			u     Uncertain[float64]
			prop  Propagated[float64]
		}{name, plain, u, p})
	}
	s := func(v float64) float64 { return 0.01 * math.Abs(v) }
	{
		x, _ := MagnitudeFromFluxRatio(0.5)
		u, err := MagnitudeFromFluxRatioU(m(0.5, s(0.5)))
		add("magnitude_from_flux_ratio", x, u, err, []float64{0.5})
		x, _ = FluxRatioFromMagnitude(1.5)
		u, err = FluxRatioFromMagnitudeU(m(1.5, s(1.5)))
		add("flux_ratio_from_magnitude", x, u, err, []float64{1.5})
		x, _ = MagnitudeSum(10.0, 11.0)
		u, err = MagnitudeSumU(m(10, s(10)), m(11, s(11)))
		add("magnitude_sum", x, u, err, []float64{10, 11})
		x, _ = DistanceModulus(100.0)
		u, err = DistanceModulusU(m(100, s(100)))
		add("distance_modulus", x, u, err, []float64{100})
		x, _ = DistanceFromModulus(5.0)
		u, err = DistanceFromModulusU(m(5, s(5)))
		add("distance_from_modulus", x, u, err, []float64{5})
		x, _ = AbsoluteMagnitude(8.0, 100.0)
		u, err = AbsoluteMagnitudeU(m(8, s(8)), m(100, s(100)))
		add("absolute_magnitude", x, u, err, []float64{8, 100})
		x, _ = MagnitudePerPixel(21.0, 0.25)
		u, err = MagnitudePerPixelU(m(21, s(21)), m(0.25, s(0.25)))
		add("magnitude_per_pixel", x, u, err, []float64{21, 0.25})
		x, _ = CountRate(15.0, 25.0)
		u, err = CountRateU(m(15, s(15)), m(25, s(25)))
		add("count_rate", x, u, err, []float64{15, 25})
		x, _ = SurfaceBrightness(15.0, 0.25)
		u, err = SurfaceBrightnessU(m(15, s(15)), m(0.25, s(0.25)))
		add("surface_brightness", x, u, err, []float64{15, 0.25})
		x, _ = ApparentMagnitude(4.0, 100.0)
		u, err = ApparentMagnitudeU(m(4, s(4)), m(100, s(100)))
		add("apparent_magnitude", x, u, err, []float64{4, 100})
		x, _ = MagnitudeErrorFromSnr(50.0)
		u, err = MagnitudeErrorFromSnrU(m(50, s(50)))
		add("magnitude_error_from_snr", x, u, err, []float64{50})
		x, _ = ObservedMagnitude(12.0, 0.2, 1.5)
		u, err = ObservedMagnitudeU(m(12, s(12)), m(0.2, s(0.2)), m(1.5, s(1.5)))
		add("observed_magnitude", x, u, err, []float64{12, 0.2, 1.5})
		x, _ = ExtraAtmosphericMagnitude(12.0, 0.2, 1.5)
		u, err = ExtraAtmosphericMagnitudeU(m(12, s(12)), m(0.2, s(0.2)), m(1.5, s(1.5)))
		add("extra_atmospheric_magnitude", x, u, err, []float64{12, 0.2, 1.5})
		x, _ = Transmission(0.2, 1.5)
		u, err = TransmissionU(m(0.2, s(0.2)), m(1.5, s(1.5)))
		add("transmission", x, u, err, []float64{0.2, 1.5})
		x, _ = ExtinctionFromOpticalDepth(0.2)
		u, err = ExtinctionFromOpticalDepthU(m(0.2, s(0.2)))
		add("extinction_from_optical_depth", x, u, err, []float64{0.2})
		x, _ = OpticalDepthFromExtinction(0.2)
		u, err = OpticalDepthFromExtinctionU(m(0.2, s(0.2)))
		add("optical_depth_from_extinction", x, u, err, []float64{0.2})
		x, _ = OpticalDepthPowerLaw(0.1, 450.0, 550.0, 1.3)
		u, err = OpticalDepthPowerLawU(m(0.1, s(0.1)), m(450, s(450)), m(550, s(550)), m(1.3, s(1.3)))
		add("optical_depth_power_law", x, u, err, []float64{0.1, 450, 550, 1.3})
		x, _ = AngstromExponent(0.2, 450.0, 0.1, 550.0)
		u, err = AngstromExponentU(m(0.2, s(0.2)), m(450, s(450)), m(0.1, s(0.1)), m(550, s(550)))
		add("angstrom_exponent", x, u, err, []float64{0.2, 450, 0.1, 550})
		x, _ = RayleighOpticalDepth(0.1, 450.0, 550.0, 900.0, 1013.0)
		u, err = RayleighOpticalDepthU(m(0.1, s(0.1)), m(450, s(450)), m(550, s(550)), m(900, s(900)), m(1013, s(1013)))
		add("rayleigh_optical_depth", x, u, err, []float64{0.1, 450, 550, 900, 1013})
		x, _ = OzoneColumnFromDobson(300.0)
		u, err = OzoneColumnFromDobsonU(m(300, s(300)))
		add("ozone_column_from_dobson", x, u, err, []float64{300})
		x, _ = OzoneOpticalDepth(1e-21, 300.0)
		u, err = OzoneOpticalDepthU(m(1e-21, s(1e-21)), m(300, s(300)))
		add("ozone_optical_depth", x, u, err, []float64{1e-21, 300})
		x, _ = OzoneExtinctionMagnitude(0.03, 1.5)
		u, err = OzoneExtinctionMagnitudeU(m(0.03, s(0.03)), m(1.5, s(1.5)))
		add("ozone_extinction_magnitude", x, u, err, []float64{0.03, 1.5})
	}
	if len(cases) != len(photometryProp) {
		t.Fatal(len(cases), len(photometryProp))
	}
	for _, c := range cases {
		if math.Float64bits(c.u.Value) != math.Float64bits(c.plain) || c.u.StdDev != c.prop.Output.StdDev || len(c.prop.Gradient) == 0 {
			t.Fatal(c.name, c.u, c.plain, c.prop.Output.StdDev)
		}
	}
	f32, err := MagnitudeSumU(Measured[float32]{10, 0.1}, Measured[float32]{11, 0.1})
	pl, _ := MagnitudeSum(float32(10), float32(11))
	if err != nil || f32.Value != pl || !(f32.StdDev > 0) {
		t.Fatal(f32, err)
	}
}

// Given correlated inputs, when propagated, then the variance holds the cross term; given exact inputs, the
// standard deviation is 0 and the gradient is complete.
func TestPhotometryCorrelatedAndExact(t *testing.T) {
	v, s := []float64{12, 0.2, 1.5}, []float64{0.1, 0.01, 0.1}
	g := []float64{1, v[2], v[1]}
	r := [][]float64{{1, 0.3, 0}, {0.3, 1, -0.5}, {0, -0.5, 1}}
	want := 0.0
	for i := range g {
		for j := range g {
			want += g[i] * g[j] * s[i] * s[j] * r[i][j]
		}
	}
	p, err := ObservedMagnitudePropagate(v, s, r)
	if err != nil || math.Abs(p.Output.StdDev-math.Sqrt(want)) > 1e-12 {
		t.Fatal(p, err, math.Sqrt(want))
	}
	if _, err = ObservedMagnitudePropagate(v, s, [][]float64{{1, 2}, {2, 1}}); !errors.Is(err, ErrBadCorrelation) {
		t.Fatal(err)
	}
	u, err := TransmissionU(ExactMeasured(0.2), ExactMeasured(1.5))
	if err != nil || u.StdDev != 0 {
		t.Fatal(u, err)
	}
	e, err := MagnitudeSumPropagate([]float64{10, 10}, []float64{0, 0}, nil)
	if err != nil || e.Output.StdDev != 0 || e.Gradient[0] != 0.5 || e.Gradient[1] != 0.5 {
		t.Fatal(e, err)
	}
}

// Given a bad std_dev, an invalid nominal input or a derivative that is not finite, when U runs, then the typed error comes back.
func TestPhotometryRefusals(t *testing.T) {
	for _, sd := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := OzoneOpticalDepthPropagate([]float64{1e-21, 300}, []float64{0, sd}, nil)
		var be *BadStdDevError
		if !errors.As(err, &be) || be.Input != "dobson" || !errors.Is(err, ErrBadStdDev) {
			t.Fatal(sd, err)
		}
		if _, err = NewMeasured(1.0, sd); !errors.Is(err, ErrBadStdDev) {
			t.Fatal(err)
		}
	}
	var ie *InvalidInputError
	if _, err := DistanceModulusU(mustM(t, -1, 0.1)); !errors.As(err, &ie) || ie.Name != "distance_pc" {
		t.Fatal(err)
	}
	if _, err := ObservedMagnitudePropagate([]float64{1, 2}, []float64{0, 0}, nil); !errors.As(err, &ie) {
		t.Fatal(err)
	}
	// 1/x of a subnormal-scale distance overflows the slope: an exact input is tolerated, an uncertain one is not.
	d := 5e-324
	if p, err := DistanceModulusPropagate([]float64{d}, []float64{0}, nil); err != nil || p.Gradient[0] != 0 && !finite64(p.Gradient[0]) {
		t.Fatal(p, err)
	}
	_, err := DistanceModulusPropagate([]float64{d}, []float64{d}, nil)
	var ue *UnavailableError
	if !errors.As(err, &ue) || !errors.Is(err, ErrUnavailable) || !strings.Contains(err.Error(), "distance_pc") {
		t.Fatal(err)
	}
}

// Given an input whose two-sigma interval leaves its range, when U runs, then a near_limit warning names it.
func TestPhotometryNearLimit(t *testing.T) {
	u, err := OzoneExtinctionMagnitudeU(mustM(t, 0.03, 0.001), mustM(t, 1.1, 0.1))
	if err != nil || u.Warning == nil || u.Warning.Input != "airmass" || u.Warning.Kind != WarningNearLimit {
		t.Fatal(u, err)
	}
	d, err := DistanceModulusU(mustM(t, 1, 0.6))
	if err != nil || d.Warning == nil || d.Warning.Input != "distance_pc" {
		t.Fatal(d, err)
	}
	ok, err := TransmissionU(mustM(t, 0.2, 0.01), mustM(t, 1.5, 0.1))
	if err != nil || ok.Warning != nil {
		t.Fatal(ok, err)
	}
}
