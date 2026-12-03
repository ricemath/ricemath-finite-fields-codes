package finitefieldscodes

import (
	"reflect"
	"testing"
)

var rsCodes = [][4]uint32{{7, 6, 2, 3}, {13, 12, 6, 2}, {17, 16, 8, 3}, {13, 6, 2, 4}}

func rsResult(t *testing.T, out []uint32, n int) string {
	t.Helper()
	require(t, reflect.DeepEqual(out[n:], make([]uint32, len(out)-n)), out)
	return outList(out[:n])
}

func rsEncoded(f Fp, n, k int, a uint32, m []uint32) []uint32 {
	v := make([]uint32, n)
	must(0, RsEncode(f, n, k, a, m, v))
	return v
}

func rsSeed(s *uint64, p uint32) uint32 {
	*s = *s*6364136223846793005 + 1442695040888963407
	return narrow(*s >> 33 % uint64(p))
}

func TestRsGeneratorRsEncodeRsSyndromesReplay(t *testing.T) {
	for _, c := range []struct {
		name      string
		good, bad int
	}{{"rs_generator", 9, 7}, {"rs_encode", 27, 1}, {"rs_syndromes", 123, 1}} {
		report := replay(t.Errorf, "reed_solomon::"+c.name, func(r row) (string, error) {
			out := make([]uint32, 70)
			for i := range out {
				out[i] = 7
			}
			n, k, a, f := r.usize("n"), r.usize("k"), r.u32("alpha"), r.field()
			var e error
			length := n
			switch c.name {
			case "rs_generator":
				length, e = RsGenerator(f, n, k, a, out)
			case "rs_encode":
				e = RsEncode(f, n, k, a, r.list("message"), out)
			case "rs_syndromes":
				length = n - k
				e = RsSyndromes(f, n, k, a, r.list("word"), out)
			}
			if e != nil {
				return "", e
			}
			return rsResult(t, out, length), nil
		})
		t.Logf("%s: %+v", c.name, report)
		require(t, report.Rows == c.good && report.ErrorRows == c.bad, report)
	}
}

func TestRsEncodeZeroSyndromesLinearityAndRsGeneratorRoots(t *testing.T) {
	seed := uint64(1)
	for _, c := range rsCodes {
		f, n, k, a := must(NewFp(c[0])), int(c[1]), int(c[2]), c[3]
		g := make([]uint32, n-k+1)
		require(t, must(RsGenerator(f, n, k, a, g)) == len(g), g)
		for j := 1; j <= n-k; j++ {
			require(t, must(Eval(f, g, f.Pow(a, uint64(j)))) == 0, g)
		}
		for range 20 {
			x, y, sum := make([]uint32, k), make([]uint32, k), make([]uint32, k)
			for i := range x {
				x[i] = rsSeed(&seed, c[0])
				y[i] = rsSeed(&seed, c[0])
				sum[i] = f.Add(x[i], y[i])
			}
			cx, cy, cs := rsEncoded(f, n, k, a, x), rsEncoded(f, n, k, a, y), rsEncoded(f, n, k, a, sum)
			require(t, reflect.DeepEqual(cx[n-k:], x), cx)
			s := make([]uint32, n-k)
			require(t, RsSyndromes(f, n, k, a, cx, s) == nil && Degree(s) == -1, s)
			for i := range cs {
				require(t, cs[i] == f.Add(cx[i], cy[i]), cs)
			}
		}
	}
}

func TestRsEncodeMinimumDistanceSixTwoOverGF7(t *testing.T) {
	f, best := must(NewFp(7)), 7
	for a := uint32(0); a < 7; a++ {
		for b := uint32(0); b < 7; b++ {
			if a|b == 0 {
				continue
			}
			weight := 0
			for _, v := range rsEncoded(f, 6, 2, 3, []uint32{a, b}) {
				if v != 0 {
					weight++
				}
			}
			best = min(best, weight)
		}
	}
	require(t, best == 5, best)
}

func TestRsEncodeRsSyndromesInputChecksInOrder(t *testing.T) {
	f := must(NewFp(7))
	for _, c := range []struct {
		n, k int
		a    uint32
		m    []uint32
		room int
		want string
	}{{1, 5, 2, nil, 6, "InvalidInput:n"}, {6, 0, 2, nil, 6, "InvalidInput:k"}, {6, 2, 2, nil, 6, "InvalidInput:alpha"}, {6, 2, 3, []uint32{1}, 6, "InvalidInput:message"}, {6, 2, 3, []uint32{1, 7}, 6, "InvalidInput:message"}, {6, 2, 3, []uint32{1, 2}, 5, "BufferTooSmall:out"}} {
		e := RsEncode(f, c.n, c.k, c.a, c.m, make([]uint32, c.room))
		require(t, errorText(e) == c.want, e)
	}
	for _, n := range []int{5, 6} {
		e := RsSyndromes(f, 6, 2, 3, make([]uint32, n), make([]uint32, 3))
		want := "BufferTooSmall:out"
		if n == 5 {
			want = "InvalidInput:word"
		}
		require(t, errorText(e) == want, e)
	}
}
