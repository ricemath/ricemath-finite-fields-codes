// Polynomial fixture replays, exact outputs, tails and validation order.
package finitefieldscodes

import (
	"errors"
	"fmt"
	"slices"
	"testing"
)

func TestDegreeAddDerivativeReplayPoly(t *testing.T) {
	out, q := make([]uint32, 2*MaxLen+3), make([]uint32, 2*MaxLen+3)
	result := func(n int, e error) (string, error) {
		if e == nil {
			require(t, slices.IndexFunc(out[n:], func(c uint32) bool { return c != 0 }) < 0, "tail")
		}
		return outList(out[:n]), e
	}
	for name, fn := range map[string]func(row) (string, error){
		"add":        func(r row) (string, error) { return result(Add(r.field(), r.list("a"), r.list("b"), out)) },
		"sub":        func(r row) (string, error) { return result(Sub(r.field(), r.list("a"), r.list("b"), out)) },
		"mul":        func(r row) (string, error) { return result(Mul(r.field(), r.list("a"), r.list("b"), out)) },
		"gcd":        func(r row) (string, error) { return result(Gcd(r.field(), r.list("a"), r.list("b"), out)) },
		"rem":        func(r row) (string, error) { return result(Rem(r.field(), r.list("a"), r.list("b"), out)) },
		"scale":      func(r row) (string, error) { return result(Scale(r.field(), r.list("a"), r.u32("c"), out)) },
		"monic":      func(r row) (string, error) { return result(Monic(r.field(), r.list("a"), out)) },
		"derivative": func(r row) (string, error) { return result(Derivative(r.field(), r.list("a"), out)) },
		"mul_mod": func(r row) (string, error) {
			return result(MulMod(r.field(), r.list("a"), r.list("b"), r.list("m"), out))
		},
		"pow_mod": func(r row) (string, error) {
			return result(PowMod(r.field(), r.list("a"), r.u64("e"), r.list("m"), out))
		},
		"eval": func(r row) (string, error) { v, e := Eval(r.field(), r.list("a"), r.u32("x")); return value(v), e },
		"degree": func(r row) (string, error) {
			d := Degree(r.list("a"))
			if d < 0 {
				return value("none"), nil
			}
			return value(d), nil
		},
		"div_rem": func(r row) (string, error) {
			nq, nr, e := DivRem(r.field(), r.list("a"), r.list("b"), q, out)
			if e == nil {
				must(result(nr, nil))
				require(t, slices.IndexFunc(q[nq:], func(c uint32) bool { return c != 0 }) < 0, "q tail")
			}
			return fmt.Sprintf("q=%s;r=%s", list(q[:nq]), list(out[:nr])), e
		},
	} {
		t.Logf("%s: %+v", name, replay(t.Errorf, "poly::"+name, func(r row) (string, error) {
			for i := range out {
				out[i] = 7
				q[i] = 7
			}
			return fn(r)
		}))
	}
}

func TestAddInputChecksAndBuffers(t *testing.T) {
	f := must(NewFp(5))
	long := make([]uint32, 66)
	long[65] = 1
	for _, c := range []struct {
		a, b []uint32
		name string
	}{{[]uint32{5}, []uint32{5}, "a"}, {nil, []uint32{5}, "b"}, {long, nil, "a"}} {
		_, e := Add(f, c.a, c.b, nil)
		var invalid *InvalidInputError
		require(t, errors.As(e, &invalid) && invalid.Name == c.name, e)
	}
	out := []uint32{9, 9}
	_, e := Mul(f, []uint32{1, 1}, []uint32{1, 1}, out)
	var small *BufferTooSmallError
	require(t, errors.As(e, &small) && small.Name == "out" && small.Needed == 3 && slices.Equal(out, []uint32{9, 9}), e)
}
