package finitefieldscodes

import "testing"

func TestNewFactorEqualDegreeFactorization(t *testing.T) {
	replayFactor(t, "factor::factor", func(r row, out []Factor) (int, error) { return NewFactor(r.field(), r.list("f"), out) })
	replayFactor(t, "factor::equal_degree_factorization", func(r row, out []Factor) (int, error) {
		return EqualDegreeFactorization(r.field(), r.list("f"), r.usize("d"), out)
	})
}
