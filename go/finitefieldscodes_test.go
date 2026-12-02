package finitefieldscodes

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-finite-fields-codes-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "version = \""+Version+"\"") {
		t.Fatalf("version %q differs from Cargo.toml", Version)
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		err, sentinel error
		target        any
		text          string
	}{
		{&InvalidInputError{Name: "p", Reason: "not prime"}, ErrInvalidInput, new(*InvalidInputError), "invalid input p: not prime"},
		{&BufferTooSmallError{Name: "out", Needed: 3}, ErrBufferTooSmall, new(*BufferTooSmallError), "output out is too short: 3 entries needed"},
		{&NoInverseError{}, ErrNoInverse, new(*NoInverseError), "no inverse"},
		{&NoValueError{Reason: "undefined"}, ErrNoValue, new(*NoValueError), "no value: undefined"},
		{&OverflowError{Reason: "result"}, ErrOverflow, new(*OverflowError), "overflow: result"},
		{&DecodingFailureError{}, ErrDecodingFailure, new(*DecodingFailureError), "no codeword within the correction radius"},
	}
	for _, tc := range cases {
		t.Run(tc.text, func(t *testing.T) {
			wrapped := fmt.Errorf("context: %w", tc.err)
			if tc.err.Error() != tc.text {
				t.Fatalf("text: %q", tc.err.Error())
			}
			for _, other := range cases {
				if errors.Is(wrapped, other.sentinel) != errors.Is(other.sentinel, tc.sentinel) {
					t.Fatalf("sentinel %v", other.sentinel)
				}
			}
			if errors.Is(wrapped, errors.New("unrelated")) {
				t.Fatal("matched unrelated error")
			}
			if !errors.As(wrapped, tc.target) || !reflect.DeepEqual(reflect.ValueOf(tc.target).Elem().Interface(), tc.err) {
				t.Fatal("typed error fields differ")
			}
		})
	}
}

func TestFixtureRead(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	columns := []string{"function", "case", "args", "error", "out", "routes"}
	if !reflect.DeepEqual(table.Columns, columns) || len(table.Rows) != 3755 {
		t.Fatalf("columns %v; rows %d", table.Columns, len(table.Rows))
	}
	for i, name := range columns {
		if table.Col(name) != i {
			t.Fatalf("column %s", name)
		}
	}
	if table.Col("absent") != -1 {
		t.Fatal("missing column found")
	}
	for _, row := range table.Rows {
		if len(row) != len(columns) {
			t.Fatal("wrong row width")
		}
	}
}

func TestFixtureReadEdges(t *testing.T) {
	for _, tc := range []struct {
		name, data string
		fail       bool
		rows       int
	}{
		{"comments", "# comment\na\tb\n# skipped\nx\t\n", false, 1},
		{"missing", "a\tb\nx\n", true, 0},
		{"extra", "a\tb\nx\ty\tz\n", true, 0},
		{"empty", "# no header\n", true, 0},
		{"long", "a\n" + strings.Repeat("x", 70000) + "\n", false, 1},
	} {
		t.Run(tc.name, func(t *testing.T) {
			path := filepath.Join(t.TempDir(), "table.tsv")
			if err := os.WriteFile(path, []byte(tc.data), 0o600); err != nil {
				t.Fatal(err)
			}
			table, err := fixture.Read(path)
			if (err != nil) != tc.fail {
				t.Fatalf("Read: %v", err)
			}
			if err == nil && len(table.Rows) != tc.rows {
				t.Fatalf("rows: %d", len(table.Rows))
			}
		})
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, tc := range []struct {
		field    string
		want     float64
		ok, fail bool
	}{
		{"-", 0, false, false},
		{"1.25", 1.25, true, false},
		{"nan", math.NaN(), true, false},
		{"inf", math.Inf(1), true, false},
		{"-inf", math.Inf(-1), true, false},
		{"bad", 0, false, true},
	} {
		value, ok, err := fixture.Float(tc.field)
		if (err != nil) != tc.fail || ok != tc.ok {
			t.Fatalf("Float(%q): %v %v", tc.field, ok, err)
		}
		if tc.ok && value != tc.want && !(math.IsNaN(value) && math.IsNaN(tc.want)) {
			t.Fatalf("Float(%q): %v", tc.field, value)
		}
	}
	values, err := fixture.Floats("1.25;2.5", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, 2.5}) {
		t.Fatalf("Floats: %v %v", values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatalf("absent list: %v %v", values, err)
	}
	for _, field := range []string{"bad", "1,-", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("invalid list %q accepted", field)
		}
	}
}
