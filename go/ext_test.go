package finitefieldscodes

import (
	"errors"
	"fmt"
	"math/big"
	"slices"
	"testing"
)

func TestExtFieldReplay(t *testing.T) {
	for name, counts := range map[string][2]int{"new": {8, 5}, "add": {49, 1}, "sub": {49, 0}, "mul": {49, 1}, "inv": {37, 12}, "pow": {196, 0}, "frobenius": {49, 0}, "trace": {49, 0}, "norm": {49, 0}} {
		report := replay(t.Errorf, "ext::"+name, func(r row) (string, error) {
			f, e := NewExtField(r.field(), r.list("modulus"))
			if e != nil || name == "new" {
				return fmt.Sprintf("m=%d", f.Degree()), e
			}
			a, out := r.list("a"), slices.Repeat([]uint32{7}, 40)
			switch name {
			case "trace", "norm":
				v, err := map[string]func([]uint32) (uint32, error){"trace": f.Trace, "norm": f.Norm}[name](a)
				return value(v), err
			case "add", "sub", "mul":
				e = map[string]func([]uint32, []uint32, []uint32) error{"add": f.Add, "sub": f.Sub, "mul": f.Mul}[name](a, r.list("b"), out)
			default:
				e = map[string]func([]uint32, []uint32) error{"inv": f.Inv, "frobenius": f.Frobenius, "pow": func(a, out []uint32) error { return f.Pow(a, r.u64("e"), out) }}[name](a, out)
			}
			require(t, e != nil || Degree(out[f.Degree():]) == -1, "tail")
			return outList(out[:f.Degree()]), e
		})
		t.Logf("%s: %+v", name, report)
		require(t, report.Rows == counts[0] && report.ErrorRows == counts[1], report)
	}
}

func extElement(n, p uint32, m int) []uint32 {
	a := make([]uint32, m)
	for i := range a {
		a[i], n = n%p, n/p
	}
	return a
}

func TestExtFieldExhaustiveSmallFieldsAndLaws(t *testing.T) {
	fields := 0
	for _, r := range rows("ext::new") {
		if r[3] != "-" {
			continue
		}
		f, p := must(NewExtField(r.field(), r.list("modulus"))), r.u32("p")
		q := new(big.Int).Exp(big.NewInt(int64(p)), big.NewInt(int64(f.Degree())), nil)
		if q.Cmp(big.NewInt(2000)) >= 0 || extReducible(f) {
			continue
		}
		fields++
		m, count := f.Degree(), narrow(q.Uint64())
		for n := uint32(0); n < count; n++ {
			a, inverse, out := extElement(n, p, m), make([]uint32, m), make([]uint32, m)
			if n != 0 {
				require(t, f.Inv(a, inverse) == nil && f.Mul(a, inverse, out) == nil, a)
				require(t, slices.Equal(out, extElement(1, p, m)), out)
			}
			require(t, f.Pow(a, uint64(count), out) == nil && slices.Equal(out, a), a)
		}
		for n := uint32(0); n < 20; n++ {
			a, b := extElement(n%count, p, m), extElement((n*7+3)%count, p, m)
			sum, product, orbit, out := make([]uint32, m), make([]uint32, m), slices.Clone(a), make([]uint32, m)
			require(t, f.Add(a, b, sum) == nil && f.Mul(a, b, product) == nil, n)
			require(t, must(f.Trace(sum)) == f.field.Add(must(f.Trace(a)), must(f.Trace(b))), n)
			require(t, must(f.Norm(product)) == f.field.Mul(must(f.Norm(a)), must(f.Norm(b))), n)
			require(t, f.Pow(a, uint64(p), sum) == nil && f.Frobenius(a, out) == nil && slices.Equal(sum, out), n)
			for range m {
				require(t, f.Frobenius(orbit, out) == nil, n)
				copy(orbit, out)
			}
			require(t, slices.Equal(orbit, a), n)
		}
	}
	require(t, fields >= 3, fields)
}

func extReducible(f ExtField) bool {
	// Trial division independently selects irreducible small fixture moduli.
	for d := 1; d <= f.Degree()/2; d++ {
		count := uint32(1)
		for range d {
			count *= f.field.p
		}
		for n := uint32(0); n < count; n++ {
			divisor := append(extElement(n, f.field.p, d), 1)
			if must(Rem(f.field, f.modulus, divisor, make([]uint32, 40))) == 0 {
				return true
			}
		}
	}
	return false
}

func TestExtFieldInputOrderAndReducibleModuli(t *testing.T) {
	f := must(NewExtField(must(NewFp(7)), []uint32{6, 0, 1, 0, 0}))
	require(t, errors.Is(f.Inv([]uint32{1, 1}, make([]uint32, 3)), ErrNoInverse), "zero divisor")
	binary := []func([]uint32, []uint32, []uint32) error{f.Add, f.Sub, f.Mul}
	unary := []func([]uint32, []uint32) error{f.Inv, f.Frobenius, func(a, out []uint32) error { return f.Pow(a, 0, out) }}
	invalid := func(err error, name string) {
		t.Helper()
		var e *InvalidInputError
		require(t, errors.As(err, &e) && e.Name == name, err)
	}
	for _, bad := range [][]uint32{nil, {0}, {0, 0, 0}, {7, 0}} {
		for _, op := range binary {
			invalid(op(bad, bad, nil), "a")
			invalid(op([]uint32{0, 0}, bad, nil), "b")
		}
		for _, op := range unary {
			invalid(op(bad, nil), "a")
		}
		_, err := f.Trace(bad)
		invalid(err, "a")
		_, err = f.Norm(bad)
		invalid(err, "a")
	}
	short := func(err error) {
		t.Helper()
		var e *BufferTooSmallError
		require(t, errors.As(err, &e) && e.Name == "out" && e.Needed == 2, err)
	}
	for _, op := range binary {
		short(op([]uint32{0, 0}, []uint32{0, 0}, nil))
	}
	for _, op := range unary {
		short(op([]uint32{0, 0}, nil))
	}
	for _, modulus := range [][]uint32{nil, make([]uint32, 40), {1}, {1, 2}, slices.Repeat([]uint32{1}, 34), {1, 1, 7}} {
		_, err := NewExtField(f.field, modulus)
		invalid(err, "modulus")
	}
}
