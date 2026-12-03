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
