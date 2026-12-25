package astroobs

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func airSet(key string) *AirIndexSet {
	switch key {
	case "ciddor":
		return &AirCiddor1996
	case "peck":
		return &AirPeckReeder
	case "edlen":
		return &AirEdlen1953
	}
	return &AirIugg1999
}

func convention(key string) VelocityConvention {
	switch key {
	case "radio":
		return Radio
	case "optical":
		return Optical
	}
	return Relativistic
}

func TestSpectrumReplaysReferenceRows(t *testing.T) {
	data := repoFile(t, "tests/data/spectrum.tsv")
	n := 0
	var err error
	for i, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if i < 2 || strings.HasPrefix(line, "#") {
			continue
		}
		c := strings.Split(line, "\t")
		var a [3]float64
		for j := range a {
			if a[j], err = strconv.ParseFloat(c[2+j], 64); err != nil {
				t.Fatal(err)
			}
		}
		want, err := strconv.ParseFloat(c[5], 64)
		if err != nil {
			t.Fatal(err)
		}
		var got float64
		switch c[0] {
		case "air_refractivity":
			got, err = AirRefractivity(airSet(c[1]), a[0])
		case "air_wavelength_from_vacuum":
			got, err = AirWavelengthFromVacuum(airSet(c[1]), a[0])
		case "vacuum_wavelength_from_air":
			got, err = VacuumWavelengthFromAir(airSet(c[1]), a[0])
		case "velocity_from_redshift":
			got, err = VelocityFromRedshift(convention(c[1]), a[0])
		case "velocity_from_wavelength":
			got, err = VelocityFromWavelength(convention(c[1]), a[0], a[1])
		case "k_correction_power_law":
			got, err = KCorrectionPowerLaw(a[0], a[1])
		default:
			got, err = Log10NuLNu(a[0], a[1], a[2])
		}
		if err != nil {
			t.Fatalf("%s: %v", line, err)
		}
		scale := math.Max(math.Abs(want), 1e-300)
		if math.Abs((got-want)/scale) > 1e-13 && math.Abs(got-want) >= 1e-12*1e-13 {
			t.Errorf("%s: got %v want %v", line, got, want)
		}
		n++
	}
	if n < 100 {
		t.Fatalf("only %d rows", n)
	}
}

func TestSpectrumInvalidInputs(t *testing.T) {
	var invalid *InvalidInputError
	if _, err := AirRefractivity(&AirCiddor1996, 1000.0); !errors.As(err, &invalid) || invalid.Name != "vacuum_wavelength" {
		t.Errorf("air_refractivity: %v", err)
	}
	if _, err := VelocityFromRedshift(Radio, -1.0); !errors.As(err, &invalid) || invalid.Name != "redshift" {
		t.Errorf("velocity_from_redshift: %v", err)
	}
	if _, err := RedshiftFromVelocity(Optical, -SpeedOfLightKmS); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("redshift_from_velocity: %v", err)
	}
	if _, err := LineWidthKmS(-1.0, 5000.0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("line_width_km_s: %v", err)
	}
	if _, err := LineWidthIntrinsic(1.0, 2.0); !errors.Is(err, ErrNoValue) {
		t.Errorf("line_width_intrinsic: %v", err)
	}
	if _, err := KCorrectionPowerLaw(-2.0, 0.0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("k_correction_power_law: %v", err)
	}
	if _, err := Log10NuLNu(1.0, 0.0, 1.0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("log10_nu_l_nu: %v", err)
	}
}

func TestSpectrumRoundTripsAndInverses(t *testing.T) {
	for _, s := range []*AirIndexSet{&AirCiddor1996, &AirPeckReeder, &AirEdlen1953, &AirIugg1999} {
		for w := 2010.0; w <= 25000.0; w += 499.0 {
			air, err := AirWavelengthFromVacuum(s, w)
			if err != nil {
				t.Fatal(err)
			}
			back, err := VacuumWavelengthFromAir(s, air)
			if err != nil || math.Abs((back-w)/w) > 1e-13 {
				t.Errorf("%s %v: back %v err %v", s.Key, w, back, err)
			}
		}
	}
	for _, c := range []VelocityConvention{Radio, Optical, Relativistic} {
		v, verr := VelocityFromRedshift(c, 0.1)
		if verr != nil {
			t.Fatal(verr)
		}
		z, err := RedshiftFromVelocity(c, v)
		if err != nil || math.Abs(z-0.1) > 1e-13 {
			t.Errorf("convention %d: z %v err %v", c, z, err)
		}
	}
}

func TestDustCurves(t *testing.T) {
	for _, rV := range []float64{2.5, 3.1, 5.0} {
		for _, c := range []CcmCurve{Ccm89, Ccm89ODonnell94} {
			r, err := DustExtinctionRatio(c, 1.0/1.82, rV)
			if err != nil || math.Abs(r-1.0) > 1e-12 {
				t.Errorf("ccm ratio at x=1.82: %v %v", r, err)
			}
		}
	}
	k, err := DustExtinctionCoefficient(Calzetti00, 0.55, Calzetti00.RV)
	if err != nil || math.Abs(k-Calzetti00.RV) > 0.01 {
		t.Errorf("calzetti k %v %v", k, err)
	}
	a, err := DustExtinctionMagnitude(Ccm89, 0.5, 3.1, 0.3)
	if err != nil {
		t.Fatal(err)
	}
	f, err := FluxCorrectedForExtinction(1.0, a)
	if err != nil || f <= 1 {
		t.Errorf("flux %v %v", f, err)
	}
	e, err := ColourExcessFromLineRatio(math.Pow(10, 0.4*0.3*(2.0-1.0)), 1.0, 1.0, 2.0)
	if err != nil || math.Abs(e-0.3) > 1e-12 {
		t.Errorf("excess %v %v", e, err)
	}
	if s, err := StellarColourExcess(1.0, StellarToNebularCalzetti00); err != nil || s != 0.44 {
		t.Errorf("stellar %v %v", s, err)
	}
	if _, err := DustExtinctionRatio(Ccm89, 100.0, 3.1); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("out of range: %v", err)
	}
	if _, err := DustExtinctionRatio(SmcBarG03, 0.5, 2.74); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("uv out of range: %v", err)
	}
	if _, err := DustExtinctionRatio(SmcBarG03, 0.2, 2.74); err != nil {
		t.Errorf("uv in range: %v", err)
	}
	if _, err := ColourExcessFromLineRatio(2.0, 1.0, 1.0, 1.0); !errors.Is(err, ErrNoValue) {
		t.Errorf("equal k: %v", err)
	}
	if _, err := DustExtinctionRatio(Calzetti00, 0.05, 4.05); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("calzetti range: %v", err)
	}
}
