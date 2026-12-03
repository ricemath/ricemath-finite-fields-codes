package finitefieldscodes

import (
	"cmp"
	"errors"
	"math/big"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-finite-fields-codes-rust/go/internal/fixture"
)

type searchFn func(Fp, int, []uint32) (int, error)

func searchResult(r row, search searchFn) (string, error) {
	out := slices.Repeat([]uint32{7}, 70)
	n, err := search(r.field(), r.usize("m"), out)
	if err != nil {
		return "", err
	}
	if n != r.usize("m")+1 || slices.ContainsFunc(out[n:], func(c uint32) bool { return c != 0 }) {
		panic("search result length or cleared tail")
	}
	return outList(out[:n]), nil
}

func TestFirstIrreducibleReplay(t *testing.T) {
	boolRow := func(f func(Fp, []uint32) (bool, error)) func(row) (string, error) {
		return func(r row) (string, error) { v, e := f(r.field(), r.list("f")); return value(v), e }
	}
	cases := []struct {
		name       string
		fn         func(row) (string, error)
		rows, errs int
	}{
		{"irreducible::is_irreducible", boolRow(IsIrreducible), 66, 4},
		{"irreducible::order_of_x", func(r row) (string, error) {
			v, e := OrderOfX(r.field(), r.list("f"))
			return value(v), e
		}, 24, 46},
		{"irreducible::is_primitive", boolRow(IsPrimitive), 66, 4},
		{"irreducible::first_irreducible", func(r row) (string, error) { return searchResult(r, FirstIrreducible) }, 17, 2},
		{"irreducible::first_primitive", func(r row) (string, error) { return searchResult(r, FirstPrimitive) }, 16, 3},
	}
	for _, c := range cases {
		report := replay(t.Errorf, c.name, c.fn)
		t.Logf("%s: %+v", c.name, report)
		require(t, report.Rows == c.rows && report.ErrorRows == c.errs, report)
	}
}

func candidate(code uint32, p uint32, n int) []uint32 {
	f := make([]uint32, n+1)
	for i := range n {
		f[i], code = code%p, code/p
	}
	f[n] = 1
	return f
}

func intPow(p uint32, n int) uint32 {
	r := uint32(1)
	for range n {
		r *= p
	}
	return r
}

func mobius(n int) int {
	sign := 1
	for q := 2; q <= n; q++ {
		if n%q == 0 {
			n /= q
			sign = -sign
			if n%q == 0 {
				return 0
			}
		}
	}
	return sign
}

func TestCountIrreducibleGaussCounts(t *testing.T) {
	for _, c := range [][2]uint32{{2, 8}, {3, 5}} {
		p, field := c[0], must(NewFp(c[0]))
		for n := 1; n <= int(c[1]); n++ {
			count := 0
			for code := range intPow(p, n) {
				if must(IsIrreducible(field, candidate(code, p, n))) {
					count++
				}
			}
			sum := 0
			for d := 1; d <= n; d++ {
				if n%d == 0 {
					sum += mobius(d) * int(intPow(p, n/d))
				}
			}
			require(t, count == sum/n, [3]int{int(p), n, count})
		}
	}
}

func TestCountIrreducibleProductsAreReducible(t *testing.T) {
	field, seed := must(NewFp(7)), uint32(17)
	for i := range 20 {
		seed = (seed*109 + 89) % 65521
		a := candidate(seed, 7, 1+i%4)
		seed = (seed*109 + 89) % 65521
		b := candidate(seed, 7, 1+i%3)
		product := make([]uint32, 10)
		n := must(Mul(field, a, b, product))
		require(t, !must(IsIrreducible(field, product[:n])), product)
	}
}

func heightKey(f []uint32, n int) (uint32, []uint32) {
	return slices.Max(f[:n]), slices.Clone(f[:n])
}

func TestFirstPrimitiveOrdersAndFirstPrimitive(t *testing.T) {
	count := 0
	for _, c := range [][2]uint32{{2, 4}, {3, 3}, {5, 2}} {
		p, n := c[0], int(c[1])
		field := must(NewFp(p))
		earlier := make([][]uint32, 0)
		for code := range intPow(p, n) {
			earlier = append(earlier, candidate(code, p, n))
		}
		slices.SortFunc(earlier, func(a, b []uint32) int {
			ha, la := heightKey(a, n)
			hb, lb := heightKey(b, n)
			slices.Reverse(la)
			slices.Reverse(lb)
			return cmp.Or(cmp.Compare(ha, hb), slices.Compare(la, lb))
		})
		first := make([]uint32, 70)
		length := must(FirstPrimitive(field, n, first))
		require(t, must(IsIrreducible(field, first[:length])) && must(IsPrimitive(field, first[:length])), first)
		for _, f := range earlier {
			if slices.Equal(f, first[:length]) {
				break
			}
			require(t, !must(IsPrimitive(field, f)), f)
		}
		count += checkOrders(t, field, earlier, intPow(p, n)-1, 10-count)
	}
	require(t, count == 10, count)
}

func checkOrders(t *testing.T, field Fp, earlier [][]uint32, size uint32, limit int) int {
	taken := 0
	for _, f := range earlier {
		if taken == min(4, limit) {
			break
		}
		if f[0] == 0 || !must(IsIrreducible(field, f)) {
			continue
		}
		order := must(OrderOfX(field, f))
		require(t, uint64(size)%order == 0 && must(IsPrimitive(field, f)) == (order == uint64(size)), f)
		taken++
	}
	return taken
}

func TestFirstIrreducibleCheckOrderAndOutputRoom(t *testing.T) {
	field := must(NewFp(2))
	for _, search := range []searchFn{FirstIrreducible, FirstPrimitive} {
		var invalid *InvalidInputError
		var room *BufferTooSmallError
		_, err := search(field, 0, nil)
		require(t, errors.As(err, &invalid) && invalid.Name == "m", err)
		_, err = search(field, 3, []uint32{7, 7, 7})
		require(t, errors.As(err, &room) && room.Name == "out" && room.Needed == 4, err)
	}
	require(t, must(IsIrreducible(field, []uint32{0, 1, 0})), "x is irreducible")
	require(t, !must(IsPrimitive(field, []uint32{0, 1})), "x is not primitive")
	var invalid *InvalidInputError
	_, err := OrderOfX(field, []uint32{0, 1})
	require(t, errors.As(err, &invalid) && invalid.Name == "f", err)
	_, err = IsIrreducible(field, []uint32{1})
	require(t, errors.As(err, &invalid) && invalid.Name == "f", err)
}

func TestCountIrreducibleEnumerated(t *testing.T) {
	for _, p := range []uint32{2, 3} {
		field := must(NewFp(p))
		for m := 1; m <= 8; m++ {
			irreducible, primitive := int64(0), uint64(0)
			for code := range intPow(p, m) {
				f := candidate(code, p, m)
				if must(IsIrreducible(field, f)) {
					irreducible++
				}
				if must(IsPrimitive(field, f)) {
					primitive++
				}
			}
			require(t, must(CountIrreducible(field, m)).Cmp(big.NewInt(irreducible)) == 0, [2]int{int(p), m})
			require(t, must(CountPrimitive(field, m)) == primitive && int64(primitive) <= irreducible, [2]int{int(p), m})
		}
	}
}

func TestCountPrimitiveReplay(t *testing.T) {
	table := must(fixture.Read("../tests/data/poly_counts.tsv"))
	require(t, strings.Join(table.Columns, "\t") == "function\tcase\targs\terror\tout\troutes", table.Columns)
	var counts [3]int
	for _, f := range table.Rows {
		ps, ms, _ := strings.Cut(f[2], ";")
		p := must(strconv.ParseUint(strings.TrimPrefix(ps, "p="), 10, 32))
		m := must(strconv.Atoi(strings.TrimPrefix(ms, "m=")))
		field := must(NewFp(uint32(p)))
		var text string
		var err error
		switch f[0] {
		case "irreducible::count_irreducible":
			var v *big.Int
			v, err = CountIrreducible(field, m)
			text = value(v)
		case "irreducible::count_primitive":
			var v uint64
			v, err = CountPrimitive(field, m)
			text = value(v)
		default:
			t.Fatalf("unknown function %s", f[0])
		}
		if err == nil {
			require(t, f[3] == "-" && text == f[4] && strings.Count(f[5], ",") >= 1, f)
			counts[0]++
			continue
		}
		require(t, errorText(err) == f[3] && f[4] == "-", f)
		counts[map[bool]int{true: 1, false: 2}[f[3] == "Overflow"]]++
	}
	t.Logf("poly counts: %v", counts)
	require(t, counts == [3]int{77, 11, 4}, counts)
}

func TestCountPrimitiveDegreeOne(t *testing.T) {
	for _, p := range []uint32{2, 3, 5, 7, 251, 65521} {
		field, n, phi := must(NewFp(p)), p-1, p-1
		for q := uint32(2); q < p; q++ {
			if n%q == 0 {
				phi = phi / q * (q - 1)
				for n%q == 0 {
					n /= q
				}
			}
		}
		require(t, must(CountIrreducible(field, 1)).Cmp(big.NewInt(int64(p))) == 0, p)
		require(t, must(CountPrimitive(field, 1)) == uint64(phi), p)
	}
}
