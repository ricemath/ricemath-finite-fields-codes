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
		_, small := fn(r, out[:max(n-1, 0)])
		require(t, e != nil || n == 0 && small == nil || errorText(small) == "BufferTooSmall:out", small)
		if r[3] == "InvalidInput:f" {
			var bad *InvalidInputError
			require(t, errors.As(e, &bad) && bad.Name == "f", e)
		}
		return factors(out, n), e
	}))
}

func TestSquarefreeFactorizationDistinctDegreeFactorization(t *testing.T) {
	for name, fn := range map[string]func(Fp, []uint32, []Factor) (int, error){"squarefree_factorization": SquarefreeFactorization, "distinct_degree_factorization": DistinctDegreeFactorization} {
		replayFactor(t, "sqfree::"+name, func(r row, out []Factor) (int, error) { return fn(r.field(), r.list("f"), out) })
	}
}
