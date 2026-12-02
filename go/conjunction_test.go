package conjunction

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-conjunction-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "version = \""+Version+"\"") {
		t.Fatal("version differs from Cargo.toml")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-conjunction-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module declaration")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		err      error
		sentinel error
		text     string
	}{
		{&InvalidInputError{Name: "r", Reason: "must be positive"}, ErrInvalidInput, "invalid input r: must be positive"},
		{&NoValueError{Reason: "same velocity"}, ErrNoValue, "no value: same velocity"},
		{&NoConvergenceError{Reason: "series"}, ErrNoConvergence, "no convergence: series"},
	}
	for _, tc := range cases {
		t.Run(tc.text, func(t *testing.T) {
			if tc.err.Error() != tc.text {
				t.Fatal(tc.err)
			}
			wrapped := fmt.Errorf("wrapped: %w", tc.err)
			for _, sentinel := range []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence} {
				if errors.Is(wrapped, sentinel) != (sentinel == tc.sentinel) {
					t.Fatalf("wrong sentinel match: %v", sentinel)
				}
			}
			checkErrorFields(t, wrapped, tc.err)
		})
	}
}

func checkErrorFields(t *testing.T, wrapped, original error) {
	t.Helper()
	switch expected := original.(type) {
	case *InvalidInputError:
		var got *InvalidInputError
		if !errors.As(wrapped, &got) || *got != *expected {
			t.Fatal("invalid input fields lost")
		}
	case *NoValueError:
		var got *NoValueError
		if !errors.As(wrapped, &got) || *got != *expected {
			t.Fatal("no value fields lost")
		}
	case *NoConvergenceError:
		var got *NoConvergenceError
		if !errors.As(wrapped, &got) || *got != *expected {
			t.Fatal("no convergence fields lost")
		}
	default:
		t.Fatalf("unexpected error type %T", original)
	}
}

func TestFixtureTables(t *testing.T) {
	for name, count := range map[string]int{"values.tsv": 757, "values_f32.tsv": 743} {
		t.Run(name, func(t *testing.T) {
			table, err := fixture.Read(filepath.Join("../tests/fixtures", name))
			if err != nil {
				t.Fatal(err)
			}
			columns := strings.Fields("function variant args error o scale k x")
			if !reflect.DeepEqual(table.Columns, columns) || len(table.Rows) != count {
				t.Fatalf("columns %v, rows %d", table.Columns, len(table.Rows))
			}
			for i, column := range columns {
				if table.Col(column) != i {
					t.Fatal(column)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("missing column found")
			}
		})
	}
}

func TestFixtureReadErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	if _, err := fixture.Read(path); err == nil {
		t.Fatal("missing file accepted")
	}
	for _, data := range []string{"", "# comment\n", "a\tb\n1\n", "a\tb\n1\t2\t3\n"} {
		if err := os.WriteFile(path, []byte(data), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("invalid table accepted: %q", data)
		}
	}
	if err := os.WriteFile(path, []byte("# comment\r\na\tb\r\n1\t\r\n# trailing comment\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil || !reflect.DeepEqual(table.Rows, [][]string{{"1", ""}}) {
		t.Fatalf("table %v, error %v", table, err)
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
		case "nan":
			if !ok || err != nil || !math.IsNaN(v) {
				t.Fatal("NaN lost")
			}
		case "inf", "-inf":
			if !ok || err != nil || !math.IsInf(v, 0) || math.Signbit(v) != (field == "-inf") {
				t.Fatal("infinity lost")
			}
		case "bad":
			if err == nil {
				t.Fatal("bad number accepted")
			}
		default:
			if !ok || err != nil || v != 1.25 {
				t.Fatal("number lost")
			}
		}
	}
	for field, sep := range map[string]string{"1 2": " ", "1,2": ","} {
		got, err := fixture.Floats(field, sep)
		if err != nil || !reflect.DeepEqual(got, []float64{1, 2}) {
			t.Fatalf("list %v: %v", got, err)
		}
	}
	if got, err := fixture.Floats("-", " "); err != nil || len(got) != 0 {
		t.Fatal("missing list parsed")
	}
	for _, field := range []string{"1 bad", "1 -", "1  2"} {
		if _, err := fixture.Floats(field, " "); err == nil {
			t.Fatal("bad list accepted")
		}
	}
}
