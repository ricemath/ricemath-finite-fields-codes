package finitefieldscodes

import (
	"errors"
	"reflect"
	"testing"
)

func TestReplayField(t *testing.T) {
	tests := []struct {
		name         string
		fn           func(row) (string, error)
		values, errs int
	}{
		{"new", func(r row) (string, error) { f, e := NewFp(r.u32("p")); return "p=" + number(f.Modulus()), e }, 5, 9},
		{"is_prime", func(r row) (string, error) { return value(IsPrime(r.u32("n"))), nil }, 14, 0},
		{"add", func(r row) (string, error) { return value(r.field().Add(r.u32("a"), r.u32("b"))), nil }, 63, 0},
		{"sub", func(r row) (string, error) { return value(r.field().Sub(r.u32("a"), r.u32("b"))), nil }, 63, 0},
		{"mul", func(r row) (string, error) { return value(r.field().Mul(r.u32("a"), r.u32("b"))), nil }, 63, 0},
		{"div", func(r row) (string, error) { v, e := r.field().Div(r.u32("a"), r.u32("b")); return value(v), e }, 51, 12},
		{"neg", func(r row) (string, error) { return value(r.field().Neg(r.u32("a"))), nil }, 54, 0},
		{"inv", func(r row) (string, error) { v, e := r.field().Inv(r.u32("a")); return value(v), e }, 34, 20},
		{"order", func(r row) (string, error) { v, e := r.field().Order(r.u32("a")); return value(v), e }, 34, 20},
		{"pow", func(r row) (string, error) { return value(r.field().Pow(r.u32("a"), r.u64("e"))), nil }, 54, 0},
		{"primitive_root", func(r row) (string, error) { return value(r.field().PrimitiveRoot()), nil }, 9, 0},
	}
	for _, tc := range tests {
		report := replay(t, "field::"+tc.name, tc.fn)
		t.Logf("%s: %+v", tc.name, report)
		require(t, report.Rows == tc.values && report.ErrorRows == tc.errs, report)
	}
}

func TestFpFieldLaws(t *testing.T) {
	for _, p := range []uint32{2, 3, 7, 65521, 4294967291} {
		f, err := NewFp(p)
		require(t, err == nil, err)
		xs := []uint32{0, 1, 2 % p, p - 1, p / 2, 123456789 % p}
		for _, a := range xs {
			require(t, f.Add(a, f.Neg(a)) == 0 && f.Sub(a, a) == 0 && f.Pow(a, uint64(p)) == a, []uint32{p, a})
			if a != 0 {
				inv, e := f.Inv(a)
				order, oe := f.Order(a)
				require(t, e == nil && oe == nil && f.Mul(a, inv) == 1 && uint64(p-1)%order == 0, "inverse/order")
			}
			for _, b := range xs {
				require(t, f.Mul(a, b) == f.Mul(b, a) && f.Add(f.Mul(a, b), a) == f.Mul(a, f.Add(b, 1)), "distributivity")
			}
		}
		order, err := f.Order(f.PrimitiveRoot())
		require(t, err == nil && order == uint64(p-1), "primitive root")
	}
	f, _ := NewFp(7)
	_, err := f.Inv(0)
	require(t, errors.Is(err, ErrNoInverse), err)
	_, err = f.Order(14)
	require(t, errors.Is(err, ErrInvalidInput), err)
	_, a := NewFp(4)
	_, b := NewFp(1)
	require(t, reflect.DeepEqual(a, b), "invalid modulus")
}

func TestIsPrimeSmallAndPseudoprimes(t *testing.T) {
	for n := uint32(0); n < 2000; n++ {
		want := n >= 2
		for d := uint32(2); d*d <= n; d++ {
			if n%d == 0 {
				want = false
				break
			}
		}
		require(t, IsPrime(n) == want, n)
	}
	for _, n := range []uint32{561, 1105, 1729, 25326001, 3215031751, 4294967295} {
		require(t, !IsPrime(n), n)
	}
}

func TestFpFactorsOfKnownNumbersAndPrimesU64(t *testing.T) {
	for _, tc := range []struct {
		n    uint64
		want []uint64
	}{{1, []uint64{}}, {360, []uint64{2, 3, 5}}, {^uint64(0), []uint64{3, 5, 17, 257, 641, 65537, 6700417}}, {uint64(2147483647) * 2147483629, []uint64{2147483629, 2147483647}}, {uint64(65537) * 65537 * 1000003, []uint64{65537, 1000003}}} {
		var out [maxPrimeFactors]uint64
		n := distinctPrimeFactors(tc.n, &out)
		require(t, reflect.DeepEqual(out[:n], tc.want), tc.n)
	}
	require(t, isPrimeU64(18446744073709551557) && !isPrimeU64(3825123056546413051) && isPrimeU64(2305843009213693951) && !isPrimeU64(1) && powModU64(5, 0, 1) == 0, "u64 primes")
}
