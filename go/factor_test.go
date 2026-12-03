package finitefieldscodes

import (
	"slices"
	"testing"
)

func TestNewFactorEqualDegreeFactorizationReplay(t *testing.T) {
	for _, name := range []string{"equal_degree_factorization", "factor"} {
		report := replay(t.Errorf, "factor::"+name, func(r row) (string, error) {
			out := make([]Factor, 70)
			var n int
			var e error
			if name == "factor" {
				n, e = NewFactor(r.field(), r.list("f"), out)
			} else {
				n, e = EqualDegreeFactorization(r.field(), r.list("f"), r.usize("d"), out)
			}
			return factors(out, n), e
		})
		t.Logf("%s: %+v", name, report)
	}
}

func trialFactor(t *testing.T, f Fp, a []uint32) {
	t.Helper()
	for d := 1; d <= (len(a)-1)/2; d++ {
		b := make([]uint32, d+1)
		b[d] = 1
		for {
			_, r := polyDiv(f, a, b)
			require(t, len(r) > 0, b)
			i := 0
			for i < d && b[i] == f.p-1 {
				b[i] = 0
				i++
			}
			if i == d {
				break
			}
			b[i]++
		}
	}
}

func verifyFactor(t *testing.T, f Fp, a []uint32, trial bool) []Factor {
	t.Helper()
	out := verifyParts(t, f, a, NewFactor, true)
	for i, g := range out {
		if trial {
			trialFactor(t, f, g.Poly())
		}
		if i > 0 {
			require(t, factorLess(out[i-1], g), out)
		}
	}
	return out
}

func TestNewFactorSeededReconstructionAndTrialDivision(t *testing.T) {
	for _, p := range []uint32{2, 5, 65521} {
		f := must(NewFp(p))
		seed := uint32(17)
		for n := 0; n < 20; n++ {
			a := []uint32{1}
			var coefficients []uint32
			for i := 0; i < 1+n%8; i++ {
				seed = seed*1664525 + 1013904223
				c := seed % p
				coefficients = append(coefficients, c)
				a = polyMul(f, a, []uint32{c, 1})
			}
			if p != 65521 {
				a = append(coefficients, 1)
			}
			for i := range a {
				a[i] = f.Mul(a[i], 1+seed%(p-1))
			}
			verifyFactor(t, f, a, true)
		}
	}
}

func TestEqualDegreeFactorizationMultiplicationOrder(t *testing.T) {
	f := must(NewFp(5))
	a, b := []uint32{1}, []uint32{1}
	for i := uint32(0); i < 4; i++ {
		a = polyMul(f, a, []uint32{i, 1})
		b = polyMul(f, b, []uint32{3 - i, 1})
	}
	want := verifyFactor(t, f, a, true)
	require(t, slices.Equal(want, verifyFactor(t, f, b, true)), want)
	out := make([]Factor, 70)
	n, e := EqualDegreeFactorization(f, a, 1, out)
	require(t, e == nil && slices.Equal(out[:n], want), e)
	for _, g := range out[n:] {
		require(t, g == Factor{}, g)
	}
}

func TestNewFactorStructuredDegree64(t *testing.T) {
	a := make([]uint32, 65)
	a[0], a[1], a[64] = 1, 1, 1
	verifyFactor(t, must(NewFp(2)), a, true)
}

func TestEqualDegreeFactorizationOddCharacteristic(t *testing.T) {
	f := must(NewFp(2147483647))
	var pieces [][]uint32
	for a := uint32(2); len(pieces) < 2; a++ {
		if f.Pow(a, uint64((f.p-1)/3)) != 1 {
			pieces = append(pieces, []uint32{f.Neg(a), 0, 0, 1})
		}
	}
	a := polyMul(f, pieces[0], pieces[1])
	out := make([]Factor, 3)
	n, e := EqualDegreeFactorization(f, a, 3, out)
	require(t, e == nil && n == 2, e)
	require(t, slices.Equal(out[:n], verifyFactor(t, f, a, false)), out)
	for _, g := range pieces {
		require(t, slices.ContainsFunc(out[:n], func(h Factor) bool { return slices.Equal(h.Poly(), g) && h.Multiplicity == 1 }), g)
	}
}

func TestEqualDegreeFactorizationInputChecks(t *testing.T) {
	f := must(NewFp(2))
	for _, tc := range []struct {
		a    []uint32
		d    int
		name string
	}{{[]uint32{0}, 0, "f"}, {[]uint32{1}, 0, "f"}, {[]uint32{1, 1, 1}, 0, "d"}, {[]uint32{1, 0, 0, 1}, 2, "d"}, {[]uint32{1, 1}, 2, "d"}, {[]uint32{1, 0, 1}, 1, "f"}, {[]uint32{0, 1, 1, 1}, 1, "f"}} {
		_, e := EqualDegreeFactorization(f, tc.a, tc.d, nil)
		require(t, errorText(e) == "InvalidInput:"+tc.name, e)
	}
	_, e := EqualDegreeFactorization(f, []uint32{0, 1, 1}, 1, make([]Factor, 1))
	require(t, errorText(e) == "BufferTooSmall:out", e)
	_, e = NewFactor(f, []uint32{0, 1, 1}, make([]Factor, 1))
	require(t, errorText(e) == "BufferTooSmall:out", e)
}
