package finitefieldscodes

import (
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
