package finitefieldscodes

import (
	"errors"
	"slices"
	"testing"
)

func TestSquarefreeFactorizationReplay(t *testing.T) {
	for name, fn := range map[string]func(Fp, []uint32, []Factor) (int, error){"squarefree_factorization": SquarefreeFactorization, "distinct_degree_factorization": DistinctDegreeFactorization} {
		report := replay(t.Errorf, "sqfree::"+name, func(r row) (string, error) {
			out := make([]Factor, 70)
			n, e := fn(r.field(), r.list("f"), out)
			return factors(out, n), e
		})
		t.Logf("%s: %+v", name, report)
	}
}

func factorSeed(f Fp, seed *uint32, degree int) []uint32 {
	a := make([]uint32, degree+1)
	for i := range a[:degree] {
		*seed = uint32(*seed*1664525) + 1013904223
		a[i] = (*seed >> 16) % f.p
	}
	a[degree] = 1 + *seed%(f.p-1)
	return a
}

func verifyParts(t *testing.T, f Fp, a []uint32, fn func(Fp, []uint32, []Factor) (int, error), powered bool) []Factor {
	t.Helper()
	out := make([]Factor, 70)
	for i := range out {
		out[i].Multiplicity = 99
	}
	n, e := fn(f, a, out)
	require(t, e == nil, e)
	rebuilt := []uint32{a[Degree(a)]}
	for _, g := range out[:n] {
		require(t, g.Coeffs[g.Len-1] == 1 && g.Multiplicity > 0, g)
		require(t, slices.Equal(g.Coeffs[g.Len:], make([]uint32, MaxLen-g.Len)), g)
		m := uint32(1)
		if powered {
			m = g.Multiplicity
		}
		for j := uint32(0); j < m; j++ {
			rebuilt = polyMul(f, rebuilt, g.Poly())
		}
	}
	require(t, slices.Equal(rebuilt, trimPoly(a)), rebuilt)
	for _, g := range out[n:] {
		require(t, g == Factor{}, g)
	}
	return out[:n]
}

func TestSquarefreeFactorizationSeededProperties(t *testing.T) {
	for _, p := range []uint32{2, 3, 7} {
		f := must(NewFp(p))
		seed := uint32(17)
		for i := 0; i < 20; i++ {
			a := factorSeed(f, &seed, 1+i%12)
			parts := verifyParts(t, f, a, SquarefreeFactorization, true)
			radical := []uint32{1}
			for j, g := range parts {
				d := polyCalc(f, "derivative", 0, [3][]uint32{g.Poly()})
				require(t, len(polyCalc(f, "gcd", 0, [3][]uint32{g.Poly(), d})) == 1, g)
				if j > 0 {
					require(t, parts[j-1].Multiplicity < g.Multiplicity, g)
				}
				for _, h := range parts[:j] {
					require(t, len(polyCalc(f, "gcd", 0, [3][]uint32{g.Poly(), h.Poly()})) == 1, g)
				}
				radical = polyMul(f, radical, g.Poly())
			}
			groups := verifyParts(t, f, radical, DistinctDegreeFactorization, false)
			for j, g := range groups {
				require(t, (g.Len-1)%int(g.Multiplicity) == 0, g)
				if j > 0 {
					require(t, groups[j-1].Multiplicity < g.Multiplicity, g)
				}
			}
		}
	}
}

func TestSquarefreeFactorizationCharacteristicRoots(t *testing.T) {
	a := make([]uint32, 65)
	a[0], a[64] = 1, 1
	parts := verifyParts(t, must(NewFp(2)), a, SquarefreeFactorization, true)
	require(t, len(parts) == 1 && parts[0].Multiplicity == 64 && slices.Equal(parts[0].Poly(), []uint32{1, 1}), parts)
	parts = verifyParts(t, must(NewFp(3)), []uint32{2, 0, 0, 1, 0, 0, 1}, SquarefreeFactorization, true)
	require(t, len(parts) == 1 && parts[0].Multiplicity == 3 && slices.Equal(parts[0].Poly(), []uint32{2, 1, 1}), parts)
}

func TestSquarefreeFactorizationInputChecks(t *testing.T) {
	f := must(NewFp(3))
	for _, fn := range []func(Fp, []uint32, []Factor) (int, error){SquarefreeFactorization, DistinctDegreeFactorization, NewFactor} {
		for _, a := range [][]uint32{nil, {0, 0}, {3, 1}, make([]uint32, 66)} {
			if len(a) == 66 {
				a[65] = 1
			}
			_, e := fn(f, a, nil)
			var bad *InvalidInputError
			require(t, errors.As(e, &bad) && bad.Name == "f", e)
		}
		_, e := fn(f, []uint32{1, 1}, nil)
		var room *BufferTooSmallError
		require(t, errors.As(e, &room) && room.Name == "out" && room.Needed == 1, e)
		out := []Factor{{Multiplicity: 9}}
		n, e := fn(f, []uint32{2, 0, 0}, out)
		require(t, e == nil && n == 0 && out[0] == (Factor{}), out)
	}
	for _, tc := range []struct {
		fn func(Fp, []uint32, []Factor) (int, error)
		a  []uint32
	}{{SquarefreeFactorization, []uint32{0, 0, 2, 1}}, {DistinctDegreeFactorization, []uint32{0, 1, 0, 1}}} {
		_, e := tc.fn(f, tc.a, make([]Factor, 1))
		var room *BufferTooSmallError
		require(t, errors.As(e, &room) && room.Needed == 2, e)
	}
	_, e := DistinctDegreeFactorization(f, []uint32{1, 2, 1}, nil)
	require(t, errorText(e) == "InvalidInput:f", e)
}
