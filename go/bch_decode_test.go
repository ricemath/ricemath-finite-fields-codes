package finitefieldscodes

import (
	"errors"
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

func assertBchCorrected(t *testing.T, m, prim, radius uint32, message, codeword, mask uint64) {
	t.Helper()
	d := must(BchDecode(m, prim, radius, codeword^mask))
	require(t, d.Codeword == codeword && d.Message == message && d.Errors == uint32(bits.OnesCount64(mask)), d)
}

func TestBchDecodeExhaustiveSmallCodeCorrection(t *testing.T) {
	const m, prim, radius = 4, 19, 2
	k := must(BchDimension(m, prim, radius))
	for _, message := range []uint64{0, 1, 1<<k - 1} {
		codeword := must(BchEncode(m, prim, radius, message))
		assertBchCorrected(t, m, prim, radius, message, codeword, 0)
		for i := range 15 {
			assertBchCorrected(t, m, prim, radius, message, codeword, 1<<i)
			for j := range i {
				assertBchCorrected(t, m, prim, radius, message, codeword, 1<<i|1<<j)
			}
		}
	}
}

func nextBchSeed(seed *uint64) uint64 {
	*seed = *seed*6364136223846793005 + 1
	return *seed
}

func bchPattern(seed *uint64, n, weight uint32) uint64 {
	var mask uint64
	for uint32(bits.OnesCount64(mask)) < weight {
		mask |= 1 << (nextBchSeed(seed) % uint64(n))
	}
	return mask
}

func TestBchDecodeSeededLargerCodeCorrection(t *testing.T) {
	const m, prim, radius = 5, 37, 3
	k, seed := must(BchDimension(m, prim, radius)), uint64(29)
	for _, message := range []uint64{0, 1, 1<<k - 1} {
		codeword := must(BchEncode(m, prim, radius, message))
		assertBchCorrected(t, m, prim, radius, message, codeword, 0)
		for weight := uint32(1); weight <= radius; weight++ {
			for range 300 {
				assertBchCorrected(t, m, prim, radius, message, codeword, bchPattern(&seed, 31, weight))
			}
		}
	}
}

func TestBchDecodeBeyondRadiusIsBoundedOrFailure(t *testing.T) {
	seed := uint64(97)
	for _, c := range [][3]uint32{{4, 19, 2}, {5, 37, 3}, {6, 67, 4}} {
		m, prim, radius := c[0], c[1], c[2]
		n, k := uint32(1)<<m-1, must(BchDimension(m, prim, radius))
		for range 100 {
			message := nextBchSeed(&seed) & (1<<k - 1)
			word := must(BchEncode(m, prim, radius, message)) ^ bchPattern(&seed, n, radius+1)
			d, err := BchDecode(m, prim, radius, word)
			if err != nil {
				require(t, errors.Is(err, ErrDecodingFailure), err)
				continue
			}
			require(t, d.Errors <= radius && uint32(bits.OnesCount64(word^d.Codeword)) == d.Errors, d)
			require(t, must(BchEncode(m, prim, radius, d.Message)) == d.Codeword, d)
			syndromes := make([]uint32, 64)
			require(t, BchSyndromes(m, prim, radius, d.Codeword, syndromes) == nil && Degree(syndromes) == -1, syndromes)
		}
	}
}

func TestBchDecodeValidationOrderMatchesSyndromes(t *testing.T) {
	for _, c := range []struct {
		m, prim, t uint32
		word       uint64
		name       string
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
		_, got := BchDecode(c.m, c.prim, c.t, c.word)
		var in *InvalidInputError
		want := BchSyndromes(c.m, c.prim, c.t, c.word, make([]uint32, 64))
		if !errors.As(got, &in) || in.Name != c.name || got.Error() != want.Error() {
			t.Errorf("%+v: got %v, want %v", c, got, want)
		}
	}
}
