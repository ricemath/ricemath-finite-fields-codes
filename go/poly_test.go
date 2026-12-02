// Polynomial fixture replays and identities over prime fields.
package finitefieldscodes

import (
	"errors"
	"fmt"
	"slices"
	"testing"
)

func polyBuffer() []uint32 {
	a := make([]uint32, 2*MaxLen+3)
	for i := range a {
		a[i] = 7
	}
	return a
}

func polyResult(t *testing.T, a []uint32, n int, err error) (string, error) {
	t.Helper()
	if err != nil {
		return "", err
	}
	for _, c := range a[n:] {
		require(t, c == 0, "uncleared tail")
	}
	return outList(a[:n]), nil
}

func TestDegreeAddDerivativeReplayPoly(t *testing.T) {
	binary := map[string]func(Fp, []uint32, []uint32, []uint32) (int, error){"add": Add, "sub": Sub, "mul": Mul, "gcd": Gcd, "rem": Rem}
	unary := map[string]func(Fp, []uint32, []uint32) (int, error){"monic": Monic, "derivative": Derivative}
	for name, fn := range binary {
		t.Logf("%s: %+v", name, replay(t.Errorf, "poly::"+name, func(r row) (string, error) {
			out := polyBuffer()
			n, e := fn(r.field(), r.list("a"), r.list("b"), out)
			return polyResult(t, out, n, e)
		}))
	}
	for name, fn := range unary {
		t.Logf("%s: %+v", name, replay(t.Errorf, "poly::"+name, func(r row) (string, error) {
			out := polyBuffer()
			n, e := fn(r.field(), r.list("a"), out)
			return polyResult(t, out, n, e)
		}))
	}
	for _, name := range []string{"degree", "div_rem", "scale", "eval", "mul_mod", "pow_mod"} {
		report := replay(t.Errorf, "poly::"+name, func(r row) (string, error) {
			if name == "degree" {
				d := Degree(r.list("a"))
				if d < 0 {
					return value("none"), nil
				}
				return value(d), nil
			}
			f, a := r.field(), r.list("a")
			out := polyBuffer()
			var n int
			var e error
			switch name {
			case "eval":
				v, err := Eval(f, a, r.u32("x"))
				return value(v), err
			case "div_rem":
				q := polyBuffer()
				nq, nr, err := DivRem(f, a, r.list("b"), q, out)
				if err != nil {
					return "", err
				}
				_, err = polyResult(t, q, nq, nil)
				if err != nil {
					return "", err
				}
				_, err = polyResult(t, out, nr, nil)
				return fmt.Sprintf("q=%s;r=%s", list(q[:nq]), list(out[:nr])), err
			case "scale":
				n, e = Scale(f, a, r.u32("c"), out)
			case "mul_mod":
				n, e = MulMod(f, a, r.list("b"), r.list("m"), out)
			case "pow_mod":
				n, e = PowMod(f, a, r.u64("e"), r.list("m"), out)
			}
			return polyResult(t, out, n, e)
		})
		t.Logf("%s: %+v", name, report)
	}
}

func TestAddInputChecksAndBuffers(t *testing.T) {
	f := must(NewFp(5))
	out := []uint32{9, 9}
	long := make([]uint32, 66)
	long[65] = 1
	for _, tc := range []struct {
		a, b []uint32
		name string
	}{{[]uint32{1, 5}, []uint32{5}, "a"}, {[]uint32{1}, []uint32{5}, "b"}, {long, nil, "a"}} {
		_, err := Add(f, tc.a, tc.b, nil)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == tc.name, err)
	}
	_, err := Mul(f, []uint32{1, 1}, []uint32{1, 1}, out)
	var small *BufferTooSmallError
	require(t, errors.As(err, &small) && small.Name == "out" && small.Needed == 3, err)
	require(t, slices.Equal(out, []uint32{9, 9}), out)
	_, _, err = DivRem(f, []uint32{1, 2, 3}, []uint32{1, 1}, out[:1], out)
	require(t, errors.As(err, &small) && small.Name == "q" && small.Needed == 2, err)
	_, err = Eval(f, long, 1)
	require(t, errors.Is(err, ErrInvalidInput), err)
	n := must(Sub(f, []uint32{1, 2}, []uint32{1, 2}, out))
	require(t, n == 0 && slices.Equal(out, []uint32{0, 0}), out)
	_, _, err = DivRem(f, []uint32{1, 2, 3}, []uint32{1, 1}, out, nil)
	require(t, errors.As(err, &small) && small.Name == "r" && small.Needed == 1, err)
	require(t, slices.Equal(out, []uint32{4, 3}), out)
	n = must(PowMod(f, []uint32{1, 2}, 0, []uint32{2}, out))
	require(t, n == 0 && slices.Equal(out, []uint32{0, 0}), out)
}

func TestDivisionGcdDerivative(t *testing.T) {
	f := must(NewFp(13))
	a, b := []uint32{3, 0, 7, 1, 12, 5, 9}, []uint32{2, 11, 4, 6}
	q, r := polyBuffer(), polyBuffer()
	nq, nr, e := DivRem(f, a, b, q, r)
	require(t, e == nil && nr < 4, e)
	qb, back, g := polyBuffer(), polyBuffer(), polyBuffer()
	nb := must(Mul(f, q[:nq], b, qb))
	n := must(Add(f, qb[:nb], r[:nr], back))
	require(t, slices.Equal(back[:n], a), back[:n])
	ng := must(Gcd(f, a, b, g))
	require(t, g[ng-1] == 1, g)
	require(t, must(Rem(f, a, g[:ng], r)) == 0, "gcd a")
	require(t, must(Rem(f, b, g[:ng], r)) == 0, "gcd b")
	ab, d1, da, db, t1, t2, d2 := polyBuffer(), polyBuffer(), polyBuffer(), polyBuffer(), polyBuffer(), polyBuffer(), polyBuffer()
	nab := must(Mul(f, a, b, ab))
	n1 := must(Derivative(f, ab[:nab], d1))
	na := must(Derivative(f, a, da))
	nd := must(Derivative(f, b, db))
	nt1 := must(Mul(f, da[:na], b, t1))
	nt2 := must(Mul(f, a, db[:nd], t2))
	n2 := must(Add(f, t1[:nt1], t2[:nt2], d2))
	require(t, slices.Equal(d1[:n1], d2[:n2]), "product rule")
	n = must(PowMod(must(NewFp(7)), []uint32{0, 1}, 49, []uint32{1, 0, 1}, r))
	require(t, slices.Equal(r[:n], []uint32{0, 1}), "Frobenius")
}
