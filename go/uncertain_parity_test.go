package astroobs

import (
	"errors"
	"io/fs"
	"math"
	"os"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

// parityProp joins the Propagate forms that the other test files list with the ones that they do not list.
func parityProp() map[string]propFn {
	all := map[string]propFn{
		"airmass_plane_parallel": AirmassPlaneParallelPropagate,
		"airmass_spherical":      AirmassSphericalPropagate,
		"airmass_exponential":    AirmassExponentialPropagate,
		"dawes_limit":            DawesLimitPropagate,
		"seeing_fwhm_fried":      SeeingFWHMFriedPropagate,
		"seeing_fwhm_power":      SeeingFWHMPowerPropagate,
	}
	for k, f := range photometryProp {
		all[k] = f
	}
	for k, f := range opticsProp {
		all[k] = f
	}
	for _, c := range seamCases() {
		all[c.name] = c.prop
	}
	return all
}

type parityRow struct {
	name string
	v, g []float64
}

func parityRows(t *testing.T) []parityRow {
	t.Helper()
	var rows []parityRow
	for _, line := range strings.Split(string(repoFile(t, "tests/data/uncertain_reference.tsv")), "\n") {
		c := strings.Split(line, "\t")
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		n, err := strconv.Atoi(c[1])
		if err != nil {
			t.Fatal(err)
		}
		r := parityRow{c[0], make([]float64, n), make([]float64, n)}
		for i := range n {
			if r.v[i], err = strconv.ParseFloat(c[2+i], 64); err != nil {
				t.Fatal(err)
			}
			if r.g[i], err = strconv.ParseFloat(c[10+i], 64); err != nil {
				t.Fatal(err)
			}
		}
		rows = append(rows, r)
	}
	return rows
}

// Given every row of the shared reference table, when its Propagate form runs with exact inputs, then the value is
// finite, std_dev is zero and each gradient agrees with the table; every function of the table has a form.
func TestParityReplayWholeTable(t *testing.T) {
	prop := parityProp()
	seen := map[string]bool{}
	for _, r := range parityRows(t) {
		f, ok := prop[r.name]
		if !ok {
			t.Fatal("no Go form for", r.name)
		}
		p, err := f(r.v, make([]float64, len(r.v)), nil)
		if err != nil {
			t.Fatal(r.name, r.v, err)
		}
		if math.IsNaN(p.Output.Value) || p.Output.StdDev != 0 {
			t.Fatal(r.name, r.v, p)
		}
		tiny := 1e-30
		for _, w := range r.g {
			tiny = math.Max(tiny, math.Abs(w)*1e-14)
		}
		for i, w := range r.g {
			if math.Abs(p.Gradient[i]-w) > 1e-9*math.Abs(w)+tiny {
				t.Fatal(r.name, r.v, i, p.Gradient[i], w)
			}
		}
		seen[r.name] = true
	}
	if len(seen) < 40 {
		t.Fatal("functions replayed:", len(seen))
	}
}

func mustRead(t *testing.T, p string) string {
	t.Helper()
	b, err := fs.ReadFile(os.DirFS("."), p)
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

// Given a standalone copy of the table in testdata, when it exists, then it equals the source byte for byte.
func TestParityStandaloneCopyEqualsSource(t *testing.T) {
	if _, err := os.Stat("testdata/uncertain_reference.tsv"); err == nil {
		if string(repoFile(t, "tests/data/uncertain_reference.tsv")) != mustRead(t, "testdata/uncertain_reference.tsv") {
			t.Fatal("copy differs from the source")
		}
	}
}

// Given every refusal of the Rust tests, when the Go Propagate form gets the same input, then the typed error is
// the same: bad std_dev, bad correlation, wrong length and invalid input value.
func TestParityDiagnosticsEveryFunction(t *testing.T) {
	first := map[string][]float64{"airmass_exponential": {0.5, 758}, "flux_nu_from_lambda": {1e-17, 5500}, "flux_lambda_from_nu": {3631, 5500}, "distance_from_modulus": {5}}
	for _, r := range parityRows(t) {
		if _, ok := first[r.name]; !ok {
			first[r.name] = r.v
		}
	}
	for k, c := range photometryU {
		if _, ok := first[k]; !ok {
			first[k] = c.in
		}
	}
	for _, c := range seamCases() {
		first[c.name] = c.v
	}
	for name, f := range parityProp() {
		v, ok := first[name]
		if !ok {
			t.Fatal("no inputs for", name)
		}
		n := len(v)
		zero := make([]float64, n)
		if _, err := f(v, zero[:n-1], nil); err == nil {
			t.Error(name, "accepted a short std_dev")
		}
		neg := make([]float64, n)
		neg[0] = -1e-9
		if _, err := f(v, neg, nil); !errors.Is(err, ErrBadStdDev) {
			t.Error(name, "negative std_dev:", err)
		}
		nan := make([]float64, n)
		nan[0] = math.NaN()
		if _, err := f(v, nan, nil); !errors.Is(err, ErrBadStdDev) {
			t.Error(name, "NaN std_dev:", err)
		}
		bad := make([][]float64, n)
		for i := range bad {
			bad[i] = make([]float64, n)
			bad[i][i] = 2
		}
		if _, err := f(v, zero, bad); !errors.Is(err, ErrBadCorrelation) {
			t.Error(name, "bad correlation:", err)
		}
		inf := append([]float64(nil), v...)
		inf[0] = math.NaN()
		if _, err := f(inf, zero, nil); !errors.Is(err, ErrInvalidInput) {
			t.Error(name, "NaN input:", err)
		}
	}
}

// Given docs/uncertainty-scope.md, when the Go source is searched, then every in-scope function has a Propagate
// form and a U form and every function outside the scope has none.
func TestParityScopeCoverage(t *testing.T) {
	doc := string(repoFile(t, "docs/uncertainty-scope.md"))
	var src strings.Builder
	files, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	for _, e := range files {
		if strings.HasPrefix(e.Name(), "uncertain") && !strings.HasSuffix(e.Name(), "_test.go") {
			src.WriteString(mustRead(t, e.Name()))
		}
	}
	camel := func(s string) string {
		var b strings.Builder
		for _, w := range strings.Split(s, "_") {
			if w == "fwhm" {
				b.WriteString("FWHM")
			} else {
				b.WriteString(strings.ToUpper(w[:1]) + w[1:])
			}
		}
		return b.String()
	}
	re := regexp.MustCompile("(?m)^\\| `([a-z_0-9]+)` \\| `[a-z]+` \\| (in scope|not in scope)")
	in, out := 0, 0
	for _, m := range re.FindAllStringSubmatch(doc, -1) {
		hasP := strings.Contains(src.String(), "func "+camel(m[1])+"Propagate(")
		hasU := strings.Contains(src.String(), "func "+camel(m[1])+"U[")
		if m[2] == "in scope" {
			in++
			if !hasP || !hasU {
				t.Error("missing form for", m[1], hasP, hasU)
			}
		} else {
			out++
			if hasP || hasU {
				t.Error("form for out-of-scope function", m[1])
			}
		}
	}
	if in < 50 || out != 4 {
		t.Fatal("rows read:", in, out)
	}
}
