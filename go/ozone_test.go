package astroobs

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/astro-obs/internal/fixture"
)

func ozoneList[T Float](t *testing.T, text string, bits int) []T {
	t.Helper()
	parts := strings.Split(text, ",")
	out := make([]T, len(parts))
	for i, p := range parts {
		out[i] = T(must(strconv.ParseFloat(p, bits)))
	}
	return out
}

func ozoneReplay[T Float](t *testing.T) {
	t.Helper()
	file, bits := "ozone.tsv", 64
	if is32[T]() {
		file, bits = "ozone_f32.tsv", 32
	}
	table, err := fixture.Parse(repoFile(t, "tests/data/"+file))
	if err != nil {
		t.Fatal(err)
	}
	reports := map[string]*replayReport{}
	for _, row := range table.Rows {
		name := row[table.Col("function")]
		if reports[name] == nil {
			reports[name] = &replayReport{}
		}
		r := reports[name]
		r.Rows++
		var args []string
		for i := range 4 {
			if cell := row[table.Col("a1")+i]; cell != "-" {
				args = append(args, cell)
			}
		}
		one := func(i int) T { return T(must(strconv.ParseFloat(args[i], bits))) }
		var y T
		var e error
		switch name {
		case "ozone_column_from_dobson":
			y, e = OzoneColumnFromDobson(one(0))
		case "ozone_optical_depth":
			y, e = OzoneOpticalDepth(one(0), one(1))
		case "ozone_extinction_magnitude":
			y, e = OzoneExtinctionMagnitude(one(0), one(1))
		case "ozone_cross_section_interpolated":
			y, e = OzoneCrossSectionInterpolated(ozoneList[T](t, args[0], bits), ozoneList[T](t, args[1], bits), one(2))
		case "ozone_optical_depth_from_table":
			y, e = OzoneOpticalDepthFromTable(ozoneList[T](t, args[0], bits), ozoneList[T](t, args[1], bits), one(2), one(3))
		default:
			t.Fatalf("unknown function %s", name)
		}
		for _, failure := range ozoneCheckRow(table, row, float64(y), e, float64(epsilon[T]()), name, r) {
			t.Error(failure)
		}
	}
	reject(t, len(reports) != 5, "ozone functions=%d", len(reports))
	for name, r := range reports {
		reject(t, r.Rows < 8 || r.ErrorRows < 3 || r.XRows < 4, "%s counts: %+v", name, *r)
	}
}

func TestOzoneReplay(t *testing.T) {
	ozoneReplay[float64](t)
	ozoneReplay[float32](t)
}

func TestOzoneInvalidInput(t *testing.T) {
	var invalid *InvalidInputError
	_, err := OzoneColumnFromDobson(-1.0)
	reject(t, !errors.As(err, &invalid) || invalid.Name != "dobson" || !errors.Is(err, ErrInvalidInput), "dobson error: %v", err)
	_, err = OzoneCrossSectionInterpolated([]float64{1, 2}, []float64{1, 2}, 3)
	reject(t, !errors.As(err, &invalid) || invalid.Name != "wavelength", "outside table: %v", err)
	_, err = OzoneExtinctionMagnitude(0.1, 0.5)
	reject(t, !errors.As(err, &invalid) || invalid.Name != "airmass", "airmass: %v", err)
	_, err = OzoneOpticalDepth(1e300, 1e300)
	reject(t, !errors.Is(err, ErrNoValue), "overflow: %v", err)
}

// ozoneCheckRow applies the Rust tolerance: route O within 16 eps scale, route X within that plus |x-o|.
func ozoneCheckRow(table *fixture.Table, row []string, y float64, got error, eps float64, at string, r *replayReport) []string {
	cell := func(name string) string { return row[table.Col(name)] }
	if cell("error") != "-" {
		r.ErrorRows++
		var invalid *InvalidInputError
		ok := errors.Is(got, ErrNoValue)
		if name, found := strings.CutPrefix(cell("error"), "InvalidInput:"); found {
			ok = errors.As(got, &invalid) && invalid.Name == name
		}
		if !ok {
			return []string{at + ": expected " + cell("error") + ", got " + fmt.Sprint(got)}
		}
		return nil
	}
	if got != nil {
		return []string{at + ": unexpected error " + got.Error()}
	}
	o, _, e1 := fixture.Float(cell("o"))
	scale, _, e2 := fixture.Float(cell("scale"))
	if err := errors.Join(e1, e2); err != nil {
		return []string{at + ": " + err.Error()}
	}
	bound := 16 * eps * scale
	var failures []string
	if math.IsNaN(y) || math.Abs(y-o) > bound {
		failures = append(failures, fmt.Sprintf("%s: route O: got %g oracle %g", at, y, o))
	}
	if cell("x") != "-" {
		r.XRows++
		x, _, err := fixture.Float(cell("x"))
		if err != nil || math.Abs(y-x) > bound+math.Abs(x-o) {
			failures = append(failures, fmt.Sprintf("%s: route X: got %g numpy %g", at, y, x))
		}
	}
	return failures
}
