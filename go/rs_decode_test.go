package finitefieldscodes

import (
	"encoding/json"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"testing"
)

func TestRsDecodeReplay(t *testing.T) {
	report := replay(t.Errorf, "rs_decode::rs_decode", func(r row) (string, error) {
		out := make([]uint32, 70)
		for i := range out {
			out[i] = ^uint32(0)
		}
		n := r.usize("n")
		v, e := RsDecode(r.field(), n, r.usize("k"), r.u32("alpha"), r.list("word"), out)
		if e != nil {
			return "", e
		}
		return fmt.Sprintf("%s;errors=%d", rsResult(t, out, n), v), nil
	})
	t.Logf("RsDecode: %+v", report)
	require(t, report.Rows == 80 && report.ErrorRows == 44, report)
}

func TestRsDecodeExhaustiveOneAndTwoErrors(t *testing.T) {
	f := must(NewFp(7))
	for _, m := range [][]uint32{{0, 0}, {1, 1}, {1, 4}} {
		cw := rsEncoded(f, 6, 2, 3, m)
		check := func(w []uint32, count int) {
			out := make([]uint32, 8)
			v, e := RsDecode(f, 6, 2, 3, w, out)
			require(t, e == nil && v == count && reflect.DeepEqual(out[:6], cw) && Degree(out[6:]) == -1, []any{w, out, e})
		}
		for i := range 6 {
			for a := uint32(1); a < 7; a++ {
				w := slices.Clone(cw)
				w[i] = f.Add(w[i], a)
				check(w, 1)
				for j := i + 1; j < 6; j++ {
					for b := uint32(1); b < 7; b++ {
						w[j] = f.Add(cw[j], b)
						check(w, 2)
					}
					w[j] = cw[j]
				}
			}
		}
	}
}

func TestRsDecodeCodewordsUnchanged(t *testing.T) {
	for _, c := range [][4]uint32{{7, 6, 2, 3}, {7, 6, 5, 3}, {17, 16, 8, 3}} {
		f, n, k := must(NewFp(c[0])), int(c[1]), int(c[2])
		m := make([]uint32, k)
		for i := range m {
			m[i] = 1
		}
		cw := rsEncoded(f, n, k, c[3], m)
		out := make([]uint32, n+2)
		v, e := RsDecode(f, n, k, c[3], cw, out)
		require(t, e == nil && v == 0 && reflect.DeepEqual(out[:n], cw) && Degree(out[n:]) == -1, out)
	}
}

func TestRsDecodeInputChecksInOrder(t *testing.T) {
	f := must(NewFp(7))
	for _, c := range []struct {
		n, k int
		a    uint32
		word []uint32
		room int
		want string
	}{
		{-1, 0, 0, nil, 0, "InvalidInput:n"},
		{0, 0, 0, nil, 0, "InvalidInput:n"},
		{1, 0, 0, nil, 0, "InvalidInput:n"},
		{65, 0, 0, nil, 0, "InvalidInput:n"},
		{6, -1, 0, nil, 0, "InvalidInput:k"},
		{6, 0, 0, nil, 0, "InvalidInput:k"},
		{6, 6, 0, nil, 0, "InvalidInput:k"},
		{6, 7, 0, nil, 0, "InvalidInput:k"},
		{6, 2, 0, nil, 0, "InvalidInput:alpha"},
		{6, 2, 7, nil, 0, "InvalidInput:alpha"},
		{6, 2, 1, nil, 0, "InvalidInput:alpha"},
		{6, 2, 2, nil, 0, "InvalidInput:alpha"},
		{6, 2, 3, make([]uint32, 5), 0, "InvalidInput:word"},
		{6, 2, 3, make([]uint32, 7), 0, "InvalidInput:word"},
		{6, 2, 3, []uint32{0, 0, 0, 0, 0, 7}, 0, "InvalidInput:word"},
		{6, 2, 3, make([]uint32, 6), 5, "BufferTooSmall:out"},
	} {
		_, e := RsDecode(f, c.n, c.k, c.a, c.word, make([]uint32, c.room))
		require(t, errorText(e) == c.want, e)
	}
	cw := rsEncoded(f, 6, 2, 3, []uint32{1, 2})
	out := make([]uint32, 6)
	require(t, must(RsDecode(f, 6, 2, 10, cw, out)) == 0 && reflect.DeepEqual(out, cw), out)
}

func TestRsDecodeErasuresEverySmallPattern(t *testing.T) {
	f := must(NewFp(5))
	cw := rsEncoded(f, 4, 1, 2, []uint32{4})
	for mask := range 16 {
		erasures := make([]int, 0, 4)
		for i := range 4 {
			if mask>>i&1 != 0 {
				erasures = append(erasures, i)
			}
		}
		if len(erasures) > 3 {
			continue
		}
		for symbols := range 625 {
			w := []uint32{uint32(symbols % 5), uint32(symbols / 5 % 5), uint32(symbols / 25 % 5), uint32(symbols / 125)}
			outside, changed := 0, 0
			for i := range w {
				if w[i] != cw[i] {
					changed++
					if !slices.Contains(erasures, i) {
						outside++
					}
				}
			}
			out := make([]uint32, 6)
			if 2*outside+len(erasures) <= 3 {
				v, e := RsDecodeErasures(f, 4, 1, 2, w, erasures, out)
				require(t, e == nil && v == changed && reflect.DeepEqual(out[:4], cw) && Degree(out[4:]) == -1, []any{w, erasures, out, e})
			}
			if len(erasures) == 0 {
				plain := make([]uint32, 6)
				v, e := RsDecodeErasures(f, 4, 1, 2, w, nil, out)
				p, pe := RsDecode(f, 4, 1, 2, w, plain)
				require(t, v == p && errorText(e) == errorText(pe) && reflect.DeepEqual(out, plain), w)
			}
		}
	}
}

func TestRsDecodeErasuresGeneratedRows(t *testing.T) {
	replayData(t, "rs_erasures.tsv", 48, 13, func(r row) (string, error) {
		out := make([]uint32, r.usize("room"))
		for i := range out {
			out[i] = 9
		}
		var erasures []int
		require(t, json.Unmarshal([]byte(r.arg("erasures")), &erasures) == nil, r)
		v, e := RsDecodeErasures(r.field(), r.usize("n"), r.usize("k"), r.u32("alpha"), r.list("word"), erasures, out)
		if e != nil {
			return "", e
		}
		return fmt.Sprintf("%s;errors=%d", rsResult(t, out, r.usize("n")), v), nil
	})
	for _, erasures := range [][]int{{-1}, {4}, {0, 0}, {0, 1, 2, 3}} {
		_, e := RsDecodeErasures(must(NewFp(5)), 4, 1, 2, make([]uint32, 4), erasures, make([]uint32, 4))
		require(t, errors.Is(e, ErrInvalidInput) && errorText(e) == "InvalidInput:erasures", e)
	}
}
