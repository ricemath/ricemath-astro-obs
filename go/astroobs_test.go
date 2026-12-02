package astroobs

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-astro-obs-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatalf("Version %q differs from Cargo.toml", Version)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "zenith", Reason: "must be finite"}
	noValue := &NoValueError{Reason: "no finite result"}
	for _, tc := range []struct {
		err        error
		own, other error
		text       string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input zenith: must be finite"},
		{noValue, ErrNoValue, ErrInvalidInput, "no value: no finite result"},
	} {
		wrapped := fmt.Errorf("context: %w", tc.err)
		if !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New("unrelated")) {
			t.Fatalf("sentinel matching failed for %v", wrapped)
		}
		if tc.err.Error() != tc.text {
			t.Fatalf("got %q, want %q", tc.err.Error(), tc.text)
		}
	}
	var gotInvalid *InvalidInputError
	var gotNoValue *NoValueError
	if !errors.As(fmt.Errorf("context: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	if !errors.As(fmt.Errorf("context: %w", noValue), &gotNoValue) || *gotNoValue != *noValue {
		t.Fatal("NoValueError fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Split("function variant a1 a2 a3 a4 a5 a6 a7 a8 error o scale k x", " ")
	for name, count := range map[string]int{"values.tsv": 1821, "values_f32.tsv": 1812} {
		table, err := fixture.Read("../tests/fixtures/" + name)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != count || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("%s: got %d rows and columns %v", name, len(table.Rows), table.Columns)
		}
		for i, col := range columns {
			if table.Col(col) != i {
				t.Fatalf("column %s: wrong index", col)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("absent column found")
		}
	}
}

func TestFixtureInvalidTables(t *testing.T) {
	for _, data := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# comment only\n", "a\n" + strings.Repeat("x", 70_000)} {
		path := filepath.Join(t.TempDir(), "invalid.tsv")
		if err := os.WriteFile(path, []byte(data), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("invalid table accepted")
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing.tsv")); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if ok || err != nil {
				t.Fatal("missing value parsed")
			}
		case "bad":
			if err == nil {
				t.Fatal("invalid number accepted")
			}
		default:
			if !ok || err != nil {
				t.Fatalf("%s: %v", field, err)
			}
			if field == "nan" && !math.IsNaN(v) || field == "inf" && !math.IsInf(v, 1) || field == "-inf" && !math.IsInf(v, -1) || field == "1.25" && v != 1.25 {
				t.Fatalf("%s: %v", field, v)
			}
		}
	}
}

func TestFixtureLists(t *testing.T) {
	values, err := fixture.Floats("1.25;-2.5", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, -2.5}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatal("missing list parsed")
	}
	for _, field := range []string{"1,bad", "1,-", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("invalid list accepted: %q", field)
		}
	}
}
