package finitefieldscodes

import (
	"errors"
	"testing"
)

func replayFactor(t *testing.T, name string, fn func(row, []Factor) (int, error)) {
	t.Helper()
	t.Logf("%s: %+v", name, replay(t.Errorf, name, func(r row) (string, error) {
		out := make([]Factor, 70)
		n, e := fn(r, out)
		return factors(out, n), e
	}))
}

func TestSquarefreeFactorizationDistinctDegreeFactorization(t *testing.T) {
	for name, fn := range map[string]func(Fp, []uint32, []Factor) (int, error){"squarefree_factorization": SquarefreeFactorization, "distinct_degree_factorization": DistinctDegreeFactorization} {
		replayFactor(t, "sqfree::"+name, func(r row, out []Factor) (int, error) { return fn(r.field(), r.list("f"), out) })
		for _, a := range [][]uint32{nil, {0, 0}, {3, 1}, {1, 1}, append(make([]uint32, 65), 1)} {
			_, e := fn(must(NewFp(3)), a, nil)
			var bad *InvalidInputError
			var room *BufferTooSmallError
			require(t, errors.As(e, &bad) && bad.Name == "f" || errors.As(e, &room) && room.Name == "out" && room.Needed == 1 && len(a) == 2 && a[0] == 1, e)
		}
	}
}
