package astroobs

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-astro-obs-rust/go/internal/fixture"
)

type replayReport struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}

// replay preserves tests/common's rules: O error <= k*eps*scale (zero scale
// requires equality); X error <= k*eps*scale + abs(x-o). Error rows match kind
// and input name. Variants split at the last slash into option and field.
// All failures are collected; missing functions fail. Worst is in eps*scale units.
func replay[T Float](function string, f func(string, string, []T) (T, error)) (replayReport, error) {
	name := "values.tsv"
	bits := 64
	if is32[T]() {
		name = "values_f32.tsv"
		bits = 32
	}
	table, err := fixture.Read("../tests/fixtures/" + name)
	report := replayReport{}
	if err != nil {
		return report, err
	}
	for _, column := range []string{"function", "variant", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "error", "o", "scale", "k", "x"} {
		if table.Col(column) < 0 {
			return report, fmt.Errorf("%s: missing column %s", name, column)
		}
	}
	failures := make([]string, 0)
	for _, row := range table.Rows {
		if row[table.Col("function")] != function {
			continue
		}
		report.Rows++
		args := make([]T, 0, 8)
		for _, column := range []string{"a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8"} {
			text := row[table.Col(column)]
			if text == "-" {
				continue
			}
			v, e := strconv.ParseFloat(text, bits)
			if e != nil {
				return report, fmt.Errorf("argument %q: %w", text, e)
			}
			args = append(args, T(v))
		}
		variant := row[table.Col("variant")]
		option, field := "", variant
		if i := strings.LastIndex(variant, "/"); i >= 0 {
			option, field = variant[:i], variant[i+1:]
		}
		y, e := f(option, field, args)
		at := fmt.Sprintf("%s %s variant=%s args=%v", name, function, variant, args)
		failures = append(failures, checkReplayRow(table, row, float64(y), e, float64(epsilon[T]()), at, &report)...)
	}
	if report.Rows == 0 {
		return report, fmt.Errorf("%s: no rows of %s", name, function)
	}
	if len(failures) > 0 {
		return report, fmt.Errorf("failed rows (%s: %d):\n%s", name, len(failures), strings.Join(failures, "\n"))
	}
	return report, nil
}

func checkReplayRow(table *fixture.Table, row []string, y float64, got error, eps float64, at string, report *replayReport) []string {
	cell := func(name string) string { return row[table.Col(name)] }
	want := cell("error")
	if want != "-" {
		report.ErrorRows++
		var invalid *InvalidInputError
		ok := errors.Is(got, ErrNoValue)
		if name, found := strings.CutPrefix(want, "InvalidInput:"); found {
			ok = errors.As(got, &invalid) && invalid.Name == name
		}
		if !ok {
			return []string{fmt.Sprintf("%s: expected %s, got %v", at, want, got)}
		}
		return nil
	}
	if got != nil {
		return []string{fmt.Sprintf("%s: unexpected error %v", at, got)}
	}
	o, _, e1 := fixture.Float(cell("o"))
	scale, _, e2 := fixture.Float(cell("scale"))
	k, _, e3 := fixture.Float(cell("k"))
	if err := errors.Join(e1, e2, e3); err != nil {
		return []string{fmt.Sprintf("%s: %v", at, err)}
	}
	unit := eps * scale
	bound := k * unit
	delta := math.Abs(y - o)
	if unit > 0 {
		report.Worst = math.Max(report.Worst, delta/unit)
	}
	failures := make([]string, 0, 2)
	if math.IsNaN(delta) || delta > bound {
		failures = append(failures, fmt.Sprintf("%s: route O: got %g oracle %g error %g bound %g", at, y, o, delta, bound))
	}
	if cell("x") != "-" {
		x, _, err := fixture.Float(cell("x"))
		report.XRows++
		dx := math.Abs(y - x)
		if err != nil || math.IsNaN(dx) || dx > bound+math.Abs(x-o) {
			failures = append(failures, fmt.Sprintf("%s: route X: got %g x %g parse %v", at, y, x, err))
		}
	}
	return failures
}

func replay1[T Float](t *testing.T, name string, f func(T) (T, error)) replayReport {
	t.Helper()
	return replayChecked(t, name, func(_, _ string, a []T) (T, error) { return f(a[0]) })
}

func replay2[T Float](t *testing.T, name string, f func(T, T) (T, error)) replayReport {
	t.Helper()
	return replayChecked(t, name, func(_, _ string, a []T) (T, error) { return f(a[0], a[1]) })
}

func replayChecked[T Float](t *testing.T, name string, f func(string, string, []T) (T, error)) replayReport {
	t.Helper()
	report, err := replay(name, f)
	if err != nil {
		t.Errorf("%v", err)
	}
	return report
}

//nolint:unused // Three-input functions are ported by subsequent function rows.
func replay3[T Float](t *testing.T, name string, f func(T, T, T) (T, error)) replayReport {
	t.Helper()
	return replayChecked(t, name, func(_, _ string, a []T) (T, error) { return f(a[0], a[1], a[2]) })
}

//nolint:unused // Five-input CCD functions are ported by subsequent function rows.
func replay5[T Float](t *testing.T, name string, f func(T, T, T, T, T) (T, error)) replayReport {
	t.Helper()
	return replayChecked(t, name, func(_, _ string, a []T) (T, error) { return f(a[0], a[1], a[2], a[3], a[4]) })
}

//nolint:unused // The Langley fit is ported by a subsequent function row.
func replayFit[T Float](t *testing.T, name string, f func([]T, []T) (LineFit[T], error)) replayReport {
	t.Helper()
	return replayChecked(t, name, func(_, field string, a []T) (T, error) {
		fit, err := f(a[:len(a)/2], a[len(a)/2:])
		if err != nil {
			return 0, err
		}
		switch field {
		case "slope":
			return fit.Slope, nil
		case "intercept":
			return fit.Intercept, nil
		default:
			return 0, &NoValueError{Reason: "unknown line fit field"}
		}
	})
}
