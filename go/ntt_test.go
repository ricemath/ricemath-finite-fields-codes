package finitefieldscodes

import (
	"errors"
	"fmt"
	"strings"
	"testing"

	"ricemath.com/finite-fields-codes/internal/fixture"
)

func nttRows(t *testing.T, function string, fn func(row) (string, error)) {
	t.Helper()
	table := must(fixture.Parse(repoFile(t, "tests/data/ntt.tsv")))
	count := 0
	for _, cols := range table.Rows {
		r := row(cols)
		if r[0] != function {
			continue
		}
		count++
		s, e := fn(r)
		et := "-"
		if e != nil {
			et, s = errorText(e), "-"
		}
		require(t, s == r[4] && et == r[3], []any{r, s, et})
	}
	require(t, count > 0, function)
}

func transformRow(run func(Fp, []uint32, uint32) error) func(row) (string, error) {
	return func(r row) (string, error) {
		f, e := NewFp(r.u32("p"))
		if e != nil {
			return "", e
		}
		data := r.list("data")
		e = run(f, data, r.u32("root"))
		return outList(data), e
	}
}

func TestNttReplay(t *testing.T)  { nttRows(t, "ntt::ntt", transformRow(Ntt)) }
func TestInttReplay(t *testing.T) { nttRows(t, "ntt::intt", transformRow(Intt)) }

func TestConvolveModReplay(t *testing.T) {
	nttRows(t, "ntt::convolve_mod", func(r row) (string, error) {
		f, e := NewFp(r.u32("p"))
		if e != nil {
			return "", e
		}
		a, b := r.list("a"), r.list("b")
		out, scratch := make([]uint32, 1<<10), make([]uint32, 1<<10)
		m, e := ConvolveMod(f, a, b, out, scratch)
		if e != nil {
			return "", e
		}
		return outList(out[:m]), nil
	})
}

// Values near 2^32 are exact; a value above the modulus is an error, never rounded.
func TestNttLargePrimeExactAndNoRounding(t *testing.T) {
	f, e := NewFp(2013265921) // 15 * 2^27 + 1, a prime
	if e != nil {
		t.Fatal(e)
	}
	root, e := nttRoot(f, 4)
	require(t, e == nil, e)
	data := []uint32{f.p - 1, f.p - 2, f.p - 3, f.p - 4}
	want := append([]uint32(nil), data...)
	require(t, Ntt(f, data, root) == nil && Intt(f, data, root) == nil, data)
	require(t, data[0] == want[0] && data[1] == want[1] && data[2] == want[2] && data[3] == want[3], data)
	require(t, Ntt(f, []uint32{f.p}, 1) != nil, "value at p must fail")
	require(t, f.Mul(f.p-1, f.p-1) == 1, f.p)
}

// The examples of the Go page give the printed results that the code gives.
func TestNttPageExamples(t *testing.T) {
	page := string(repoFile(t, "go/README.md"))
	f := must(NewFp(17))
	data := []uint32{1, 2, 3, 4}
	require(t, Ntt(f, data, 4) == nil && sprint(data)+" <nil>" == "[10 7 15 6] <nil>", data)
	require(t, strings.Contains(page, "```text\n[10 7 15 6] <nil>\n```"), "page: Ntt")
	require(t, Intt(f, data, 4) == nil && sprint(data) == "[1 2 3 4]", data)
	require(t, strings.Contains(page, "```text\n[1 2 3 4] <nil>\n```"), "page: Intt")
	out, scratch := make([]uint32, 4), make([]uint32, 4)
	n, e := ConvolveMod(f, []uint32{1, 6}, []uint32{16, 4, 9}, out, scratch)
	require(t, e == nil && sprint(out[:n]) == "[16 15 16 3]", out)
	require(t, strings.Contains(page, "```text\n[16 15 16 3] <nil>\n```"), "page: ConvolveMod")
}

func sprint(v []uint32) string { return fmt.Sprint(v) }

// TestConvolveCyclicModReplay replays the rows of tests/data/ntt_more.tsv.
func TestConvolveCyclicModReplay(t *testing.T) {
	table := must(fixture.Parse(repoFile(t, "tests/data/ntt_more.tsv")))
	count := 0
	for _, cols := range table.Rows {
		r := row(cols)
		if r[0] != "ntt::convolve_cyclic_mod" {
			continue
		}
		count++
		f, e := NewFp(r.u32("p"))
		got, et := "-", "-"
		if e == nil {
			a, b := r.list("a"), r.list("b")
			out, scratch := make([]uint32, 64), make([]uint32, 64)
			if e = ConvolveCyclicMod(f, a, b, out, scratch); e == nil {
				got = "out=" + outList(out[:len(a)])
			}
		}
		if e != nil {
			et = errorText(e)
		}
		require(t, got == r[4] && et == r[3], []any{r, got, et})
	}
	require(t, count > 0, "no rows")
}

func TestConvolveCyclicModBuffers(t *testing.T) {
	f := must(NewFp(17))
	e := ConvolveCyclicMod(f, []uint32{1, 2}, []uint32{3, 4}, make([]uint32, 1), make([]uint32, 2))
	var room *BufferTooSmallError
	require(t, errors.As(e, &room) && room.Name == "out", e)
	e = ConvolveCyclicMod(f, []uint32{1, 2}, []uint32{3, 4}, make([]uint32, 2), make([]uint32, 1))
	require(t, errors.As(e, &room) && room.Name == "scratch", e)
}
