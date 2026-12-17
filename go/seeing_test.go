package astroobs

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/astro-obs/internal/fixture"
)

// TestSeeingRoutesOAndX checks every seeing row of the shared fixture: route O (mpmath, 60 digits) and route X (numpy/scipy).
func TestSeeingRoutesOAndX(t *testing.T) {
	table, err := fixture.Read("testdata/fixtures/seeing.tsv")
	if err != nil {
		t.Fatal(err)
	}
	cell := func(row []string, name string) string { return row[table.Col(name)] }
	num := func(s string) float64 {
		v, err := strconv.ParseFloat(s, 64)
		if err != nil {
			t.Fatal(err)
		}
		return v
	}
	eps := math.Ldexp(1, -52)
	for _, row := range table.Rows {
		function := cell(row, "function")
		a := [3]float64{}
		for i, name := range []string{"a1", "a2", "a3"} {
			if s := cell(row, name); s != "-" {
				a[i] = num(s)
			}
		}
		got, err := seeingRowValue(t, function, a)
		if e := cell(row, "error"); e != "-" {
			switch {
			case strings.HasPrefix(e, "InvalidInput:"):
				checkInvalid(t, err, strings.TrimPrefix(e, "InvalidInput:"))
			case e == "NoValue":
				reject(t, !errors.Is(err, ErrNoValue), "%s: want no value, got %v", function, err)
			default:
				t.Fatalf("unknown error column %q", e)
			}
			continue
		}
		reject(t, err != nil, "%s: unexpected error %v", function, err)
		o, scale, k := num(cell(row, "o")), num(cell(row, "scale")), num(cell(row, "k"))
		tol := k * eps * scale
		reject(t, math.Abs(got-o) > tol, "%s route O: got %g want %g", function, got, o)
		if x := cell(row, "x"); x != "-" {
			xv := num(x)
			reject(t, math.Abs(got-xv) > tol+math.Abs(xv-o), "%s route X: got %g want %g", function, got, xv)
		}
	}
}

// seeingRowValue calls the seeing function named by a fixture row.
func seeingRowValue(t *testing.T, function string, a [3]float64) (float64, error) {
	t.Helper()
	switch function {
	case "dawes_limit":
		return DawesLimit(a[0])
	case "seeing_fwhm_fried":
		return SeeingFWHMFried(a[0], a[1])
	case "seeing_fwhm_power":
		return SeeingFWHMPower(a[0], a[1], a[2])
	}
	t.Fatalf("unknown function %q", function)
	return 0, nil
}

func TestSeeingRejectsBadInputsAndUsesFloat32(t *testing.T) {
	_, err := DawesLimit(math.NaN())
	checkInvalid(t, err, "aperture")
	_, err = SeeingFWHMFried(0.5, math.Inf(1))
	checkInvalid(t, err, "r0")
	_, err = SeeingFWHMPower(1.0, -1.0, 500.0)
	checkInvalid(t, err, "wavelength")
	_, err = SeeingFWHMPower(1.0, 500.0, 0.0)
	checkInvalid(t, err, "reference_wavelength")
	_, err = SeeingFWHMPower(math.MaxFloat64, 1e-300, 1e300)
	reject(t, !errors.Is(err, ErrNoValue) && err == nil, "overflow should be no value or a finite result: %v", err)
	f := must(DawesLimit(float32(25.4)))
	reject(t, math.Abs(float64(f)-2.2141097247522118e-05) > 1e-6*2.2141097247522118e-05, "float32 dawes %g", f)
}
