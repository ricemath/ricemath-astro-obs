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
		n, nerr := strconv.Atoi(c[1])
		if nerr != nil {
			t.Fatal(c[0], nerr)
		}
		v, want := make([]float64, n), make([]float64, n)
		for i := range n {
			var verr, werr error
			v[i], verr = strconv.ParseFloat(c[2+i], 64)
			want[i], werr = strconv.ParseFloat(c[10+i], 64)
			if verr != nil || werr != nil {
				t.Fatal(c[0], verr, werr)
			}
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

type uCase struct {
	spec *uSpec
	in   []float64
	u    func(m []Measured[float64]) (Uncertain[float64], error)
}

var photometryU = map[string]uCase{
	"magnitude_from_flux_ratio": {specMagnitudeFromFluxRatio, []float64{0.5}, func(m []Measured[float64]) (Uncertain[float64], error) { return MagnitudeFromFluxRatioU(m[0]) }},
	"flux_ratio_from_magnitude": {specFluxRatioFromMagnitude, []float64{1.5}, func(m []Measured[float64]) (Uncertain[float64], error) { return FluxRatioFromMagnitudeU(m[0]) }},
	"magnitude_sum":             {specMagnitudeSum, []float64{10, 11}, func(m []Measured[float64]) (Uncertain[float64], error) { return MagnitudeSumU(m[0], m[1]) }},
	"distance_modulus":          {specDistanceModulus, []float64{100}, func(m []Measured[float64]) (Uncertain[float64], error) { return DistanceModulusU(m[0]) }},
	"distance_from_modulus":     {specDistanceFromModulus, []float64{5}, func(m []Measured[float64]) (Uncertain[float64], error) { return DistanceFromModulusU(m[0]) }},
	"absolute_magnitude":        {specAbsoluteMagnitude, []float64{8, 100}, func(m []Measured[float64]) (Uncertain[float64], error) { return AbsoluteMagnitudeU(m[0], m[1]) }},
	"magnitude_per_pixel":       {specMagnitudePerPixel, []float64{21, 0.25}, func(m []Measured[float64]) (Uncertain[float64], error) { return MagnitudePerPixelU(m[0], m[1]) }},
	"count_rate":                {specCountRate, []float64{15, 25}, func(m []Measured[float64]) (Uncertain[float64], error) { return CountRateU(m[0], m[1]) }},
	"surface_brightness":        {specSurfaceBrightness, []float64{15, 0.25}, func(m []Measured[float64]) (Uncertain[float64], error) { return SurfaceBrightnessU(m[0], m[1]) }},
	"apparent_magnitude":        {specApparentMagnitude, []float64{4, 100}, func(m []Measured[float64]) (Uncertain[float64], error) { return ApparentMagnitudeU(m[0], m[1]) }},
	"magnitude_error_from_snr":  {specMagnitudeErrorFromSnr, []float64{50}, func(m []Measured[float64]) (Uncertain[float64], error) { return MagnitudeErrorFromSnrU(m[0]) }},
	"observed_magnitude":        {specObservedMagnitude, []float64{12, 0.2, 1.5}, func(m []Measured[float64]) (Uncertain[float64], error) { return ObservedMagnitudeU(m[0], m[1], m[2]) }},
	"extra_atmospheric_magnitude": {specExtraAtmosphericMagnitude, []float64{12, 0.2, 1.5}, func(m []Measured[float64]) (Uncertain[float64], error) {
		return ExtraAtmosphericMagnitudeU(m[0], m[1], m[2])
	}},
	"transmission":                  {specTransmission, []float64{0.2, 1.5}, func(m []Measured[float64]) (Uncertain[float64], error) { return TransmissionU(m[0], m[1]) }},
	"extinction_from_optical_depth": {specExtinctionFromOpticalDepth, []float64{0.2}, func(m []Measured[float64]) (Uncertain[float64], error) { return ExtinctionFromOpticalDepthU(m[0]) }},
	"optical_depth_from_extinction": {specOpticalDepthFromExtinction, []float64{0.2}, func(m []Measured[float64]) (Uncertain[float64], error) { return OpticalDepthFromExtinctionU(m[0]) }},
	"optical_depth_power_law": {specOpticalDepthPowerLaw, []float64{0.1, 450, 550, 1.3}, func(m []Measured[float64]) (Uncertain[float64], error) {
		return OpticalDepthPowerLawU(m[0], m[1], m[2], m[3])
	}},
	"angstrom_exponent": {specAngstromExponent, []float64{0.2, 450, 0.1, 550}, func(m []Measured[float64]) (Uncertain[float64], error) {
		return AngstromExponentU(m[0], m[1], m[2], m[3])
	}},
	"rayleigh_optical_depth": {specRayleighOpticalDepth, []float64{0.1, 450, 550, 900, 1013}, func(m []Measured[float64]) (Uncertain[float64], error) {
		return RayleighOpticalDepthU(m[0], m[1], m[2], m[3], m[4])
	}},
	"ozone_column_from_dobson":   {specOzoneColumnFromDobson, []float64{300}, func(m []Measured[float64]) (Uncertain[float64], error) { return OzoneColumnFromDobsonU(m[0]) }},
	"ozone_optical_depth":        {specOzoneOpticalDepth, []float64{1e-21, 300}, func(m []Measured[float64]) (Uncertain[float64], error) { return OzoneOpticalDepthU(m[0], m[1]) }},
	"ozone_extinction_magnitude": {specOzoneExtinctionMagnitude, []float64{0.03, 1.5}, func(m []Measured[float64]) (Uncertain[float64], error) { return OzoneExtinctionMagnitudeU(m[0], m[1]) }},
}

// Given every function, when U runs, then the value has the bits of the plain call and the standard deviation
// equals that of Propagate; the float32 form keeps the plain float32 bits.
func TestPhotometryUValueBitsAndStdDev(t *testing.T) {
	if len(photometryU) != len(photometryProp) {
		t.Fatal(len(photometryU), len(photometryProp))
	}
	for name, c := range photometryU {
		m, sd := make([]Measured[float64], len(c.in)), make([]float64, len(c.in))
		for i, v := range c.in {
			sd[i] = 0.01 * math.Abs(v)
			m[i] = mustM(t, v, sd[i])
		}
		plain, err := c.spec.plain(c.in)
		if err != nil {
			t.Fatal(name, err)
		}
		u, err := c.u(m)
		p, err2 := photometryProp[name](c.in, sd, nil)
		if err != nil || err2 != nil || math.Float64bits(u.Value) != math.Float64bits(plain) || u.StdDev != p.Output.StdDev || !(u.StdDev > 0) || len(p.Gradient) != len(c.in) {
			t.Fatal(name, u, plain, p, err, err2)
		}
	}
	f32, err := MagnitudeSumU(Measured[float32]{10, 0.1}, Measured[float32]{11, 0.1})
	pl := must(MagnitudeSum(float32(10), float32(11)))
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
