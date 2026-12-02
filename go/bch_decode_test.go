package finitefieldscodes

import (
	"errors"
	"fmt"
	"math/bits"
	"testing"
)

func TestBchDecodeReplay(t *testing.T) {
	report := replay(t.Errorf, "bch_decode::bch_decode", func(r row) (string, error) {
		d, e := BchDecode(r.u32("m"), r.u32("prim"), r.u32("t"), r.u64("word"))
		return decoded(d), e
	})
	t.Logf("BCH: %+v", report)
	require(t, report.Rows == 179 && report.ErrorRows == 35, report)
}

func TestBchDecodeValidationOrderMatchesSyndromes(t *testing.T) {
	for _, c := range []struct {
		m, p, t uint32
		w       uint64
		name    string
	}{
		{1, 0, 0, ^uint64(0), "m"},
		{7, 0, 0, ^uint64(0), "m"},
		{4, 0, 0, ^uint64(0), "prim"},
		{4, 31, 0, ^uint64(0), "prim"},
		{4, 19, 0, ^uint64(0), "t"},
		{4, 19, ^uint32(0), ^uint64(0), "t"},
		{4, 19, 8, ^uint64(0), "t"},
		{4, 19, 2, 1 << 15, "word"},
		{6, 67, 4, 1 << 63, "word"},
	} {
		_, e := BchDecode(c.m, c.p, c.t, c.w)
		var invalid *InvalidInputError
		require(t, errors.As(e, &invalid) && invalid.Name == c.name, e)
		out := make([]uint32, 64)
		other := BchSyndromes(c.m, c.p, c.t, c.w, out)
		require(t, e.Error() == other.Error(), e)
	}
}

func checkBchCorrection(t *testing.T, m, p, r uint32, message, c, mask uint64) {
	t.Helper()
	d, e := BchDecode(m, p, r, c^mask)
	require(t, e == nil && d.Codeword == c && d.Message == message && int64(d.Errors) == int64(bits.OnesCount64(mask)), fmt.Sprint(d, e))
}

func TestBchDecodeExhaustiveSmallCodeCorrection(t *testing.T) {
	k := must(BchDimension(4, 19, 2))
	for _, message := range []uint64{0, 1, 1<<k - 1} {
		c := must(BchEncode(4, 19, 2, message))
		checkBchCorrection(t, 4, 19, 2, message, c, 0)
		for i := 0; i < 15; i++ {
			checkBchCorrection(t, 4, 19, 2, message, c, 1<<i)
			for j := 0; j < i; j++ {
				checkBchCorrection(t, 4, 19, 2, message, c, 1<<i|1<<j)
			}
		}
	}
}

func decodeNext(seed *uint64) uint64 { *seed = *seed*6364136223846793005 + 1; return *seed }
func decodePattern(seed *uint64, n, weight uint32) uint64 {
	var mask uint64
	for int64(bits.OnesCount64(mask)) < int64(weight) {
		mask |= 1 << (decodeNext(seed) % uint64(n))
	}
	return mask
}

func TestBchDecodeSeededLargerCodeCorrection(t *testing.T) {
	k, seed := must(BchDimension(5, 37, 3)), uint64(29)
	for _, message := range []uint64{0, 1, 1<<k - 1} {
		c := must(BchEncode(5, 37, 3, message))
		checkBchCorrection(t, 5, 37, 3, message, c, 0)
		for weight := uint32(1); weight <= 3; weight++ {
			for i := 0; i < 300; i++ {
				checkBchCorrection(t, 5, 37, 3, message, c, decodePattern(&seed, 31, weight))
			}
		}
	}
}

func TestBchDecodeBeyondRadiusIsBoundedOrFailure(t *testing.T) {
	seed := uint64(97)
	for _, c := range [][3]uint32{{4, 19, 2}, {5, 37, 3}, {6, 67, 4}} {
		m, p, r := c[0], c[1], c[2]
		n, k := uint32(1)<<m-1, must(BchDimension(m, p, r))
		for i := 0; i < 100; i++ {
			message := decodeNext(&seed) & (1<<k - 1)
			word := must(BchEncode(m, p, r, message)) ^ decodePattern(&seed, n, r+1)
			d, e := BchDecode(m, p, r, word)
			if e != nil {
				require(t, errors.Is(e, ErrDecodingFailure), e)
				continue
			}
			require(t, d.Errors <= r && int64(bits.OnesCount64(word^d.Codeword)) == int64(d.Errors) && must(BchEncode(m, p, r, d.Message)) == d.Codeword, d)
			out := make([]uint32, 64)
			require(t, BchSyndromes(m, p, r, d.Codeword, out) == nil && Degree(out) == -1, out)
		}
	}
}
