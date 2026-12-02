package finitefieldscodes

import (
	"errors"
	"fmt"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-finite-fields-codes-rust/go/internal/fixture"
)

func TestExtFieldReplay(t *testing.T) {
	for _, c := range []struct {
		name       string
		rows, errs int
	}{{"new", 8, 5}, {"add", 49, 1}, {"sub", 49, 0}, {"mul", 49, 1}, {"inv", 37, 12}, {"pow", 196, 0}, {"frobenius", 49, 0}, {"trace", 49, 0}, {"norm", 49, 0}} {
		report := replay(t.Errorf, "ext::"+c.name, func(r row) (string, error) {
			f, e := NewExtField(r.field(), r.list("modulus"))
			if e != nil {
				return "", e
			}
			if c.name == "new" {
				return fmt.Sprintf("m=%d", f.Degree()), nil
			}
			a, out := r.list("a"), make([]uint32, 40)
			for i := range out {
				out[i] = 7
			}
			switch c.name {
			case "trace":
				v, e := f.Trace(a)
				return value(v), e
			case "norm":
				v, e := f.Norm(a)
				return value(v), e
			case "add":
				e = f.Add(a, r.list("b"), out)
			case "sub":
				e = f.Sub(a, r.list("b"), out)
			case "mul":
				e = f.Mul(a, r.list("b"), out)
			case "inv":
				e = f.Inv(a, out)
			case "pow":
				e = f.Pow(a, r.u64("e"), out)
			default:
				e = f.Frobenius(a, out)
			}
			if e == nil {
				require(t, Degree(out[f.Degree():]) == -1, "tail")
			}
			return outList(out[:f.Degree()]), e
		})
		t.Logf("%s: %+v", c.name, report)
		require(t, report.Rows == c.rows && report.ErrorRows == c.errs, report)
	}
}

func TestExtFieldMinPolyOrderReplay(t *testing.T) {
	table := must(fixture.Read("../tests/data/ext_minpoly.tsv"))
	counts := [4]int{}
	for _, cols := range table.Rows {
		r := row(cols)
		f := must(NewExtField(r.field(), r.list("modulus")))
		a := r.list("a")
		var text string
		var e error
		if r[0] == "ext::min_poly" {
			counts[0]++
			room := f.Degree() + 4
			if strings.Contains(r[2], "room=") {
				room = r.usize("room")
			}
			out := make([]uint32, room)
			var n int
			n, e = f.MinPoly(a, out)
			if e == nil {
				text = outList(out[:n])
				require(t, Degree(out[n:]) == -1, "tail")
			}
		} else {
			counts[1]++
			var v uint64
			v, e = f.Order(a)
			text = value(v)
		}
		if e != nil {
			counts[3]++
			require(t, errorText(e) == r[3], r)
		} else {
			counts[2]++
			require(t, r[3] == "-" && text == r[4], r)
		}
	}
	t.Logf("minpoly/order: %v", counts)
	require(t, counts == [4]int{64, 63, 72, 55}, counts)
}
