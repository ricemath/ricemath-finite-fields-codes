package finitefieldscodes

import (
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
	order := func(r row) (string, error) { v, e := OrderOfX(r.field(), r.list("f")); return value(v), e }
	cases := []struct {
		name       string
		fn         func(row) (string, error)
		rows, errs int
	}{
		{"irreducible::is_irreducible", boolRow(IsIrreducible), 66, 4},
		{"irreducible::order_of_x", order, 24, 46},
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

func candidate(code, p uint32, n int) []uint32 {
	f := make([]uint32, n+1)
	for i := range n {
		f[i], code = code%p, code/p
	}
	f[n] = 1
	return f
}

func intPow(p uint32, n int) uint32 {
	return uint32(new(big.Int).Exp(big.NewInt(int64(p)), big.NewInt(int64(n)), nil).Uint64())
}

func TestCountIrreducibleGaussCounts(t *testing.T) {
	for _, p := range []uint32{2, 3} {
		field := must(NewFp(p))
		for m := 1; m <= 7; m++ {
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

func TestCountIrreducibleProductsAreReducible(t *testing.T) {
	field, seed := must(NewFp(7)), uint32(17)
	for i := range 20 {
		seed = (seed*109 + 89) % 65521
		a, b := candidate(seed, 7, 1+i%4), candidate(seed/7, 7, 1+i%3)
		product := make([]uint32, 10)
		n := must(Mul(field, a, b, product))
		require(t, !must(IsIrreducible(field, product[:n])), product)
	}
}

func TestFirstPrimitiveOrdersAndFirstPrimitive(t *testing.T) {
	for _, c := range [][2]uint32{{2, 4}, {3, 3}, {5, 2}} {
		field, n := must(NewFp(c[0])), int(c[1])
		first := make([]uint32, 70)
		f := first[:must(FirstPrimitive(field, n, first))]
		require(t, must(IsPrimitive(field, f)) && must(IsIrreducible(field, f)), first)
		require(t, uint64(intPow(c[0], n)-1) == must(OrderOfX(field, f)), first)
	}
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
	var invalid *InvalidInputError
	_, err := OrderOfX(field, []uint32{0, 1})
	require(t, errors.As(err, &invalid) && invalid.Name == "f", err)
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
		if f[0] == "irreducible::count_irreducible" {
			var v *big.Int
			v, err = CountIrreducible(field, m)
			text = value(v)
		} else {
			var v uint64
			v, err = CountPrimitive(field, m)
			text = value(v)
		}
		if err == nil {
			require(t, f[3] == "-" && text == f[4], f)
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
	for p, phi := range map[uint32]uint64{2: 1, 3: 1, 5: 2, 7: 2, 251: 100, 65521: 16384} {
		field := must(NewFp(p))
		require(t, must(CountIrreducible(field, 1)).Cmp(big.NewInt(int64(p))) == 0, p)
		require(t, must(CountPrimitive(field, 1)) == phi, p)
	}
}
