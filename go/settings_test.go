package astroobs

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
)

// The cases are in tools/settings_cases/cases.tsv; the answers are the output of the Rust example
// settings_results (the gate writes target/settings_results.tsv). No expected value is typed here.
func readLines(t *testing.T, path string) []string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if errors.Is(err, os.ErrNotExist) {
		repoMissing(t, path)
	}
	if err != nil {
		t.Fatalf("read %s: %v (the gate writes it with the Rust example settings_results)", path, err)
	}
	var out []string
	for _, l := range strings.Split(string(data), "\n") {
		if l != "" && !strings.HasPrefix(l, "#") {
			out = append(out, l)
		}
	}
	return out
}

func resultsPath() string {
	if p := os.Getenv("RICEMATH_SETTINGS_RESULTS"); p != "" {
		return p
	}
	return "../target/settings_results.tsv"
}

func unescape(s string) string {
	var b strings.Builder
	for i := 0; i < len(s); i++ {
		if s[i] != '\\' || i+1 == len(s) {
			b.WriteByte(s[i])
			continue
		}
		i++
		switch s[i] {
		case 'n':
			b.WriteByte('\n')
		case 't':
			b.WriteByte('\t')
		case 'r':
			b.WriteByte('\r')
		default:
			b.WriteByte(s[i])
		}
	}
	return b.String()
}

func TestSettingsFingerprintOfDefaultsEqualsRust(t *testing.T) {
	results := readLines(t, resultsPath())
	d := DefaultSettings()
	if got, want := fmt.Sprintf("default\t%016x", d.Fingerprint()), results[0]; got != want {
		t.Fatalf("fingerprint %q, Rust %q", got, want)
	}
}

func TestSettingsConfigCasesGiveTheRustAnswers(t *testing.T) {
	cases := readLines(t, "../tools/settings_cases/cases.tsv")
	results := readLines(t, resultsPath())
	if len(results) < len(cases)+1 {
		t.Fatalf("%d answers for %d cases", len(results)-1, len(cases))
	}
	for i, line := range cases {
		mode, rest, _ := strings.Cut(line, "\t")
		s := DefaultSettings()
		fresh := DefaultSettings()
		var n int
		var err error
		switch mode {
		case "yaml":
			n, err = s.ApplyYAML(unescape(rest))
		case "env":
			n, err = s.ApplyEnvText(unescape(rest))
		case "set":
			k, v, _ := strings.Cut(rest, "\t")
			f, perr := strconv.ParseFloat(v, 64)
			if perr != nil {
				f = 0
			}
			if err = s.Set(k, f); err == nil {
				n = 1
			}
		default:
			k, v, _ := strings.Cut(rest, "\t")
			if err = s.SetNamed(k, v); err == nil {
				n = 1
			}
		}
		var got string
		var ce *ConfigError
		switch {
		case errors.As(err, &ce):
			got = fmt.Sprintf("err\t%s\t%d\t%d\t%d", ce.Kind, ce.Line, ce.Start, ce.End)
			if s.Fingerprint() != fresh.Fingerprint() {
				t.Errorf("case %d: an error changed the settings", i)
			}
		case err != nil:
			t.Fatalf("case %d: %v", i, err)
		default:
			got = fmt.Sprintf("ok\t%d\t%016x", n, s.Fingerprint())
		}
		if got != results[i+1] {
			t.Errorf("case %d %q: got %q, Rust %q", i, line, got, results[i+1])
		}
	}
}

func TestSettingsWrittenTextGivesEqualSettings(t *testing.T) {
	s, err := SettingsFromYAML("astroobs:\n  dust_curve: calzetti00\n  ab_zero_point: 48.5\n  velocity_convention: radio\n")
	if err != nil {
		t.Fatal(err)
	}
	back, err := SettingsFromYAML(s.YAML())
	if err != nil || back.Fingerprint() != s.Fingerprint() {
		t.Fatalf("round trip: %v", err)
	}
	if v, gerr := s.Get("ab_zero_point"); gerr != nil || v != 48.5 {
		t.Fatalf("get %v", v)
	}
	if n, gerr := s.GetNamed("dust_curve"); gerr != nil || n != "calzetti00" {
		t.Fatalf("name %q", n)
	}
	if verr := s.Validate(); verr != nil {
		t.Fatal(verr)
	}
	if len(Info()) != 11 {
		t.Fatal("table of keys")
	}
}

func TestSettingsFromFileAndEnv(t *testing.T) {
	path := t.TempDir() + "/a.yml"
	if err := os.WriteFile(path, []byte("astroobs:\n  dawes_coefficient: 120\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	s, err := SettingsFromFile(path)
	if err != nil || s.DawesCoefficient != 120 {
		t.Fatalf("file: %v %v", s.DawesCoefficient, err)
	}
	if _, nerr := SettingsFromFile(path + ".none"); nerr == nil {
		t.Fatal("a missing file must fail")
	}
	t.Setenv("RICEMATH_ASTROOBS_RAYLEIGH_EXPONENT", "3.5")
	e, err := SettingsFromEnv()
	if err != nil || e.RayleighExponent != 3.5 {
		t.Fatalf("env: %v %v", e.RayleighExponent, err)
	}
}

func TestSettingsWithFunctionsDefaultAndChanged(t *testing.T) {
	d := DefaultSettings()
	plain, e1 := AbMagnitude(2.0)
	with, e2 := AbMagnitudeWith(&d, 2.0)
	if math.Float64bits(plain) != math.Float64bits(with) {
		t.Fatalf("default AB: %v and %v", plain, with)
	}
	r1, e3 := DustExtinctionMagnitude(Ccm89ODonnell94, 0.5, 3.1, 0.2)
	r2, e4 := DustExtinctionMagnitudeWith(&d, 0.5, 0.2)
	if err := errors.Join(e1, e2, e3, e4); err != nil {
		t.Fatal(err)
	}
	if math.Float64bits(r1) != math.Float64bits(r2) {
		t.Fatalf("default dust: %v and %v", r1, r2)
	}
	c := DefaultSettings()
	if err := c.Set("ab_zero_point", 48.5); err != nil {
		t.Fatal(err)
	}
	changed, e5 := AbMagnitudeWith(&c, 2.0)
	if e5 != nil {
		t.Fatal(e5)
	}
	if math.Abs(changed-(plain+0.1)) > 1e-12 {
		t.Fatalf("changed AB %v, want %v", changed, plain+0.1)
	}
}
