package finitefieldscodes

import (
	"fmt"
	"slices"
	"testing"
)

func TestExtFieldReplay(t *testing.T) {
	for name, counts := range map[string][2]int{"new": {8, 5}, "add": {49, 1}, "sub": {49, 0}, "mul": {49, 1}, "inv": {37, 12}, "pow": {196, 0}, "frobenius": {49, 0}, "trace": {49, 0}, "norm": {49, 0}} {
		report := replay(t.Errorf, "ext::"+name, func(r row) (string, error) {
			f, e := NewExtField(r.field(), r.list("modulus"))
			if e != nil {
				return "", e
			}
			if name == "new" {
				return fmt.Sprintf("m=%d", f.Degree()), nil
			}
			a, out := r.list("a"), slices.Repeat([]uint32{7}, 40)
			switch name {
			case "trace", "norm":
				v, e := map[string]func([]uint32) (uint32, error){"trace": f.Trace, "norm": f.Norm}[name](a)
				return value(v), e
			case "add", "sub", "mul":
				e = map[string]func([]uint32, []uint32, []uint32) error{"add": f.Add, "sub": f.Sub, "mul": f.Mul}[name](a, r.list("b"), out)
			default:
				e = map[string]func([]uint32, []uint32) error{"inv": f.Inv, "frobenius": f.Frobenius, "pow": func(a, out []uint32) error { return f.Pow(a, r.u64("e"), out) }}[name](a, out)
			}
			if e == nil {
				require(t, Degree(out[f.Degree():]) == -1, "tail")
			}
			return outList(out[:f.Degree()]), e
		})
		t.Logf("%s: %+v", name, report)
		require(t, report.Rows == counts[0] && report.ErrorRows == counts[1], report)
	}
}
