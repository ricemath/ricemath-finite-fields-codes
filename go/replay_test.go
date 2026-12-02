package finitefieldscodes

import (
	"errors"
	"fmt"
	"reflect"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-finite-fields-codes-rust/go/internal/fixture"
)

type row struct {
	function, caseName, error, out, routes string
	args                                   map[string]string
}

func (r row) arg(name string) string {
	s, ok := r.args[name]
	if !ok {
		panic("missing argument " + name)
	}
	return s
}

func parseInteger(s string, bits int) uint64 {
	n, e := strconv.ParseUint(s, 10, bits)
	if e != nil {
		panic(e)
	}
	return n
}
func (r row) u32(name string) uint32 { return uint32(parseInteger(r.arg(name), 32)) }
func (r row) u64(name string) uint64 { return parseInteger(r.arg(name), 64) }
func (r row) usize(name string) int  { return int(parseInteger(r.arg(name), strconv.IntSize-1)) }
func parseList[T ~uint32 | ~uint64](s string) []T {
	if !strings.HasPrefix(s, "[") || !strings.HasSuffix(s, "]") {
		panic("not a list: " + s)
	}
	v := []T{}
	if s == "[]" {
		return v
	}
	for _, x := range strings.Split(s[1:len(s)-1], ",") {
		n := parseInteger(x, 64)
		v = append(v, T(n))
		if uint64(v[len(v)-1]) != n {
			panic("list integer overflow")
		}
	}
	return v
}
func (r row) list(name string) []uint32   { return parseList[uint32](r.arg(name)) }
func (r row) list64(name string) []uint64 { return parseList[uint64](r.arg(name)) }
func (r row) field() Fp {
	f, e := NewFp(r.u32("p"))
	if e != nil {
		panic(e)
	}
	return f
}

func allRows() []row {
	table, e := fixture.Read("../tests/fixtures/values.tsv")
	if e != nil {
		panic(e)
	}
	if !reflect.DeepEqual(table.Columns, []string{"function", "case", "args", "error", "out", "routes"}) {
		panic("values.tsv: column line")
	}
	out := make([]row, 0, len(table.Rows))
	for _, f := range table.Rows {
		r := row{function: f[0], caseName: f[1], error: f[3], out: f[4], routes: f[5], args: map[string]string{}}
		if f[2] != "-" {
			for _, kv := range strings.Split(f[2], ";") {
				k, v, ok := strings.Cut(kv, "=")
				if !ok {
					panic("bad argument " + kv)
				}
				r.args[k] = v
			}
		}
		out = append(out, r)
	}
	return out
}

func rows(function string) []row {
	out := []row{}
	for _, r := range allRows() {
		if r.function == function {
			out = append(out, r)
		}
	}
	return out
}

func errorText(e error) string {
	var invalid *InvalidInputError
	var room *BufferTooSmallError
	switch {
	case errors.As(e, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.As(e, &room):
		return "BufferTooSmall:" + room.Name
	case errors.Is(e, ErrNoInverse):
		return "NoInverse"
	case errors.Is(e, ErrNoValue):
		return "NoValue"
	case errors.Is(e, ErrOverflow):
		return "Overflow"
	case errors.Is(e, ErrDecodingFailure):
		return "DecodingFailure"
	default:
		return fmt.Sprint(e)
	}
}
func number[T any](v T) string { return fmt.Sprint(v) }
func value[T any](v T) string  { return "value=" + number(v) }
func list[T any](v []T) string {
	parts := make([]string, len(v))
	for i, x := range v {
		parts[i] = number(x)
	}
	return "[" + strings.Join(parts, ",") + "]"
}
func outList[T any](v []T) string { return "out=" + list(v) }
func factors(f []Factor, count int) string {
	parts := make([]string, count)
	for i := range parts {
		parts[i] = fmt.Sprintf("%s^%d", list(f[i].Poly()), f[i].Multiplicity)
	}
	if count == 0 {
		return "factors=-"
	}
	return "factors=" + strings.Join(parts, "|")
}

func decoded(d BinaryDecoded) string {
	return fmt.Sprintf("codeword=%d;message=%d;errors=%d", d.Codeword, d.Message, d.Errors)
}

type (
	replayReport struct{ Rows, ErrorRows, WorstError int }
	replayTester interface{ Errorf(string, ...any) }
)

// replay compares exact output text; WorstError is 1 on any mismatch, otherwise 0.
func replay(t replayTester, function string, fn func(row) (string, error)) replayReport {
	all := rows(function)
	failed := make([]string, 0)
	report := replayReport{}
	if len(all) == 0 {
		failed = append(failed, function+": no fixture rows")
	}
	for _, r := range all {
		text, err := fn(r)
		et := "-"
		if err != nil {
			et = errorText(err)
			text = "-"
		}
		if r.error == "-" {
			report.Rows++
		} else {
			report.ErrorRows++
		}
		if text != r.out || et != r.error {
			failed = append(failed, fmt.Sprintf("%s [%s] args %v: want (%s, %s), got (%s, %s)", function, r.caseName, r.args, r.error, r.out, et, text))
		}
	}
	if len(failed) > 0 {
		report.WorstError = 1
		t.Errorf("failed rows: %s: %d\n%s", function, len(failed), strings.Join(failed, "\n"))
	}
	return report
}

// replayWith accepts any argument shape A and result B through typed adapters.
func replayWith[A, B any](t replayTester, name string, args func(row) A, fn func(A) (B, error), format func(B) string) replayReport {
	return replay(t, name, func(r row) (string, error) { v, e := fn(args(r)); return format(v), e })
}

type replayCapture struct{ messages []string }

func (c *replayCapture) Errorf(f string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(f, args...))
}

func TestReplayGuardsAndHelpers(t *testing.T) {
	c := &replayCapture{}
	report := replay(c, "field::is_prime", func(r row) (string, error) { return value(!IsPrime(r.u32("n"))), nil })
	if len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows") || report.WorstError != 1 {
		t.Fatal(c, report)
	}
	c = &replayCapture{}
	replay(c, "absent", func(row) (string, error) { return "", nil })
	if len(c.messages) != 1 {
		t.Fatal("missing rows accepted")
	}
	c = &replayCapture{}
	replay(c, "field::add", func(r row) (string, error) {
		return value(float64(r.field().Add(r.u32("a"), r.u32("b"))) * (1 + 1e-6)), nil
	})
	if len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows") {
		t.Fatal("perturbed result accepted")
	}
	r := rows("poly::add")[0]
	if len(r.list("a")) == 0 || len(r.list64("b")) == 0 || r.usize("p") == 0 || r.routes == "" {
		t.Fatal(r)
	}
	if outList([]uint32{1, 2}) != "out=[1,2]" || factors(nil, 0) != "factors=-" || factors([]Factor{{Multiplicity: 2, Len: 1, Coeffs: [MaxLen]uint32{1}}}, 1) != "factors=[1]^2" {
		t.Fatal("formats")
	}
	report = replayWith(t, "field::is_prime", func(r row) uint32 { return r.u32("n") }, func(n uint32) (bool, error) { return IsPrime(n), nil }, value[bool])
	t.Logf("generic replay: %+v", report)
}
