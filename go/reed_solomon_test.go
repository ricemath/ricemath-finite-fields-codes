package finitefieldscodes

import (
	"reflect"
	"testing"
)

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
