package finitefieldscodes

import (
	"encoding/json"
	"errors"
	"math/bits"
	"reflect"
	"testing"

	"github.com/ricemath/ricemath-finite-fields-codes-rust/go/internal/fixture"
)

func TestRmDimensionRmGeneratorRmEncodeRmDecodeReplay(t *testing.T) {
	cases := []struct {
		name      string
		fn        func(row) (string, error)
		good, bad int
	}{
		{"rm_dimension", func(r row) (string, error) { v, e := RmDimension(r.u32("r"), r.u32("m")); return value(v), e }, 15, 3},
		{"rm_generator", func(r row) (string, error) {
			v := make([]uint64, 66)
			for i := range v {
				v[i] = 7
			}
			k, e := RmGenerator(r.u32("r"), r.u32("m"), v)
			if e == nil {
				require(t, reflect.DeepEqual(v[k:], make([]uint64, len(v)-k)), v)
			}
			return "rows=" + list(v[:k]), e
		}, 15, 0},
		{"rm_encode", func(r row) (string, error) {
			v, e := RmEncode(r.u32("r"), r.u32("m"), r.u64("message"))
			return value(v), e
		}, 60, 4},
		{"rm_decode", func(r row) (string, error) {
			v, e := RmDecode(r.u32("r"), r.u32("m"), r.u64("word"))
			return decoded(v), e
		}, 136, 1},
	}
	for _, c := range cases {
		report := replay(t.Errorf, "reed_muller::"+c.name, c.fn)
		t.Logf("%s: %+v", c.name, report)
		require(t, report.Rows == c.good && report.ErrorRows == c.bad, report)
	}
}

func rmRows(r, m uint32) []uint64 { v := make([]uint64, 64); return v[:must(RmGenerator(r, m, v))] }

func TestRmDimensionBinomialSumAndRmGeneratorDual(t *testing.T) {
	for m := uint32(1); m <= 6; m++ {
		for r := uint32(0); r <= m; r++ {
			sum, c := uint32(0), uint32(1)
			for i := uint32(0); i <= r; i++ {
				sum += c
				c = c * (m - i) / (i + 1)
			}
			require(t, must(RmDimension(r, m)) == sum, sum)
			if m <= 4 && r < m {
				for _, a := range rmRows(r, m) {
					for _, b := range rmRows(m-r-1, m) {
						require(t, bits.OnesCount64(a&b)%2 == 0, a)
					}
				}
			}
		}
	}
}

func TestRmGeneratorMinimumDistance(t *testing.T) {
	for m := uint32(1); m <= 4; m++ {
		for r := uint32(0); r <= m; r++ {
			rows, best := rmRows(r, m), 65
			for msg := uint64(1); msg < 1<<len(rows); msg++ {
				var word uint64
				for i, v := range rows {
					if msg>>i&1 != 0 {
						word ^= v
					}
				}
				best = min(best, bits.OnesCount64(word))
			}
			require(t, best == 1<<(m-r), best)
		}
	}
}

func TestRmDecodeEveryPatternUpToRadius(t *testing.T) {
	seed := uint64(0x9e3779b97f4a7c15)
	for _, code := range [][2]uint32{{1, 4}, {2, 5}} {
		r, m := code[0], code[1]
		k := must(RmDimension(r, m))
		for range 3 {
			seed = seed*6364136223846793005 + 1442695040888963407
			message := seed >> 20 & (1<<k - 1)
			cw := must(RmEncode(r, m, message))
			var check func(uint32, uint32, uint64)
			check = func(start, left uint32, mask uint64) {
				d := must(RmDecode(r, m, cw^mask))
				require(t, d == BinaryDecoded{Codeword: cw, Message: message, Errors: narrow(uint64(bits.OnesCount64(mask)))}, d)
				if left > 0 {
					for j := start; j < 1<<m; j++ {
						check(j+1, left-1, mask|1<<j)
					}
				}
			}
			check(0, 1<<(m-r-1)-1, 0)
		}
	}
}

func TestRmDimensionInputChecksMThenR(t *testing.T) {
	for _, c := range []struct {
		r, m uint32
		name string
	}{{9, 0, "m"}, {0, 7, "m"}, {3, 2, "r"}} {
		_, e := RmDimension(c.r, c.m)
		var invalid *InvalidInputError
		require(t, errors.As(e, &invalid) && invalid.Name == c.name, e)
	}
	_, e := RmGenerator(1, 3, make([]uint64, 2))
	require(t, errorText(e) == "BufferTooSmall:rows", e)
	_, e = RmEncode(0, 2, 2)
	require(t, errorText(e) == "InvalidInput:message", e)
	_, e = RmDecode(0, 2, 16)
	require(t, errorText(e) == "InvalidInput:word", e)
}

func rmSigns(m uint32, word uint64) []int32 {
	v := make([]int32, 1<<m)
	for j := range v {
		v[j] = 1
		if word>>j&1 != 0 {
			v[j] = -1
		}
	}
	return v
}

func TestRm1DecodeMlRm1DecodeSoftCodewordsRadiusAndSigns(t *testing.T) {
	for m := uint32(1); m <= 6; m++ {
		radius := uint32(0)
		if m >= 2 {
			radius = 1<<(m-2) - 1
		}
		for msg := uint64(0); msg < 1<<(m+1); msg++ {
			cw := must(RmEncode(1, m, msg))
			for e := uint32(0); e <= radius; e++ {
				word := cw ^ (1<<e - 1)
				d := must(Rm1DecodeMl(m, word))
				require(t, d == BinaryDecoded{Codeword: cw, Message: msg, Errors: e}, d)
				require(t, must(RmDecode(1, m, word)) == d && must(Rm1DecodeSoft(m, rmSigns(m, word))) == d, d)
			}
		}
	}
}

func replayData(t *testing.T, path string, good, bad int, fn func(row) (string, error)) {
	t.Helper()
	table := must(fixture.Read("../tests/data/" + path))
	require(t, reflect.DeepEqual(table.Columns, []string{"function", "case", "args", "error", "out", "routes"}), table.Columns)
	report := replayReport{}
	for _, cols := range table.Rows {
		r := row(cols)
		s, e := fn(r)
		et := "-"
		if e != nil {
			et = errorText(e)
			s = "-"
			report.ErrorRows++
		} else {
			report.Rows++
			require(t, r[5] == "O,S", r)
		}
		require(t, s == r[4] && et == r[3], []any{r, s, et})
	}
	t.Logf("%s: %+v", path, report)
	require(t, report.Rows == good && report.ErrorRows == bad, report)
}

func TestRm1DecodeMlRm1DecodeSoftGeneratedRows(t *testing.T) {
	replayData(t, "rm1_ml.tsv", 36, 11, func(r row) (string, error) {
		m := r.u32("m")
		var d BinaryDecoded
		var e error
		if r[0] == "reed_muller::rm1_decode_ml" {
			d, e = Rm1DecodeMl(m, r.u64("word"))
			if e == nil {
				require(t, must(Rm1DecodeSoft(m, rmSigns(m, r.u64("word")))) == d, d)
			}
		} else {
			var v []int32
			require(t, json.Unmarshal([]byte(r.arg("soft")), &v) == nil, r)
			d, e = Rm1DecodeSoft(m, v)
		}
		if e == nil {
			require(t, must(RmEncode(1, m, d.Message)) == d.Codeword, d)
		}
		return decoded(d), e
	})
}
