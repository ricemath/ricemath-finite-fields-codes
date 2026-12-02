// BCH and quadratic-residue fixtures and independent code identities.
package finitefieldscodes

import (
	"fmt"
	"math/bits"
	"testing"

	"github.com/ricemath/ricemath-finite-fields-codes-rust/go/internal/fixture"
)

func TestBchGeneratorBchDimensionBchEncodeBchSyndromesReplay(t *testing.T) {
	for _, name := range []string{"bch_generator", "bch_dimension", "bch_encode", "bch_syndromes"} {
		report := replay(t.Errorf, "bch::"+name, func(r row) (string, error) {
			m, p, tt := r.u32("m"), r.u32("prim"), r.u32("t")
			switch name {
			case "bch_generator":
				v, e := BchGenerator(m, p, tt)
				return value(v), e
			case "bch_dimension":
				v, e := BchDimension(m, p, tt)
				return value(v), e
			case "bch_encode":
				v, e := BchEncode(m, p, tt, r.u64("message"))
				return value(v), e
			default:
				out := polyBuffer()
				e := BchSyndromes(m, p, tt, r.u64("word"), out)
				return polyResult(t, out, int(2*tt), e)
			}
		})
		t.Logf("%s: %+v", name, report)
	}
}

func TestBchGeneratorsDivideAndHammingCase(t *testing.T) {
	for _, r := range rows("bch::bch_generator") {
		if r[3] != "-" {
			continue
		}
		m, p, tt := r.u32("m"), r.u32("prim"), r.u32("t")
		g := must(BchGenerator(m, p, tt))
		n := uint32(1)<<m - 1
		require(t, testRemainder(uint64(1)<<n|1, g) == 0, "divisor")
		if tt == 1 {
			require(t, g == uint64(p) && must(BchDimension(m, p, tt)) == n-m, "Hamming")
		}
	}
	require(t, must(BchGenerator(4, 19, 2)) == 465 && must(BchDimension(4, 19, 2)) == 7, "BCH(15,7)")
}

func TestBchEncodeSystematicZeroSyndromes(t *testing.T) {
	seed := uint64(17)
	for _, c := range [][3]uint32{{3, 11, 1}, {4, 19, 2}, {5, 37, 3}, {6, 67, 4}} {
		m, p, tt := c[0], c[1], c[2]
		n := uint32(1)<<m - 1
		k := must(BchDimension(m, p, tt))
		for i := 0; i < 20; i++ {
			seed = seed*6364136223846793005 + 1
			message := seed & ((uint64(1) << k) - 1)
			if i == 0 {
				message = 0
			}
			if i == 1 {
				message = uint64(1)<<k - 1
			}
			word := must(BchEncode(m, p, tt, message))
			require(t, word>>(n-k) == message && word < uint64(1)<<n, "systematic")
			out := polyBuffer()
			require(t, BchSyndromes(m, p, tt, word, out) == nil, "syndromes")
			for _, v := range out {
				require(t, v == 0, out)
			}
		}
	}
}

func TestBchValidationOrderAndOutputIntegrity(t *testing.T) {
	for _, c := range []struct {
		m, p, tt uint32
		name     string
	}{{1, 0, 0, "m"}, {7, 0, 0, "m"}, {4, 0, 0, "prim"}, {4, 31, 0, "prim"}, {4, 19, 0, "t"}, {4, 19, ^uint32(0), "t"}} {
		out := []uint32{99, 99, 99, 99}
		_, e1 := BchGenerator(c.m, c.p, c.tt)
		_, e2 := BchDimension(c.m, c.p, c.tt)
		_, e3 := BchEncode(c.m, c.p, c.tt, ^uint64(0))
		e4 := BchSyndromes(c.m, c.p, c.tt, ^uint64(0), out)
		for _, e := range []error{e1, e2, e3, e4} {
			require(t, errorText(e) == "InvalidInput:"+c.name, e)
		}
		for _, v := range out {
			require(t, v == 99, out)
		}
	}
	_, e := BchEncode(4, 19, 2, 128)
	require(t, errorText(e) == "InvalidInput:message", e)
	require(t, errorText(BchSyndromes(4, 19, 2, 1<<15, nil)) == "InvalidInput:word", "word")
	out := make([]uint32, 3, 4)
	copy(out, []uint32{99, 99, 99})
	require(t, errorText(BchSyndromes(4, 19, 2, 0, out)) == "BufferTooSmall:out", "buffer")
	for _, v := range out {
		require(t, v == 99, out)
	}
	out = append(out, 99)
	require(t, BchSyndromes(4, 19, 2, 1, out) == nil, "constant")
	for _, v := range out {
		require(t, v == 1, out)
	}
}

func testRemainder(a, b uint64) uint64 {
	for a != 0 && bits.Len64(a) >= bits.Len64(b) {
		a ^= b << uint(bits.Len64(a)-bits.Len64(b))
	}
	return a
}

func testProduct(a, b uint64) uint64 {
	var c uint64
	for b != 0 {
		if b&1 != 0 {
			c ^= a
		}
		a <<= 1
		b >>= 1
	}
	return c
}

func TestQrFactorizationAndDistance(t *testing.T) {
	for _, n := range []uint32{7, 17, 23, 31, 41, 47} {
		a, b, e := QrGenerators(n)
		require(t, e == nil && a < b, e)
		require(t, bits.Len64(a)-1 == int((n-1)/2) && bits.Len64(b)-1 == int((n-1)/2), "degree")
		require(t, testProduct(testProduct(a, b), 3) == uint64(1)<<n|1, "factorization")
		for _, g := range []uint64{a, b} {
			d := n
			degree := narrow(uint64(max(0, bits.Len64(g)-1)))
			messages := uint64(256)
			if n <= 31 {
				messages = uint64(1) << (n - degree)
			}
			for message := uint64(0); message < messages; message++ {
				word := must(CyclicEncode(n, g, message))
				require(t, testRemainder(word, g) == 0 && word>>degree == message && word < uint64(1)<<n, "codeword")
				if message != 0 {
					d = min(d, narrow(uint64(max(0, bits.OnesCount64(word)))))
				}
			}
			if n <= 31 {
				require(t, d*d >= n, "distance")
			}
		}
	}
}

func TestCyclicEncodeBchConventionAndBoundaries(t *testing.T) {
	g := must(BchGenerator(4, 19, 2))
	require(t, must(CyclicEncode(15, g, 5)) == must(BchEncode(4, 19, 2, 5)), "convention")
	for n := uint32(2); n <= 63; n++ {
		g = uint64(1)<<n - 1
		require(t, must(CyclicEncode(n, g, 1)) == g, n)
	}
}

func TestQrCyclicEncodeReplay(t *testing.T) {
	table := must(fixture.Read("../tests/data/qr_codes.tsv"))
	report := replayReport{}
	for _, columns := range table.Rows {
		r := row(columns)
		var got string
		var e error
		if r[0] == "bch::qr_generators" {
			a, b, err := QrGenerators(r.u32("n"))
			got, e = fmt.Sprintf("g1=%d;g2=%d", a, b), err
		} else {
			v, err := CyclicEncode(r.u32("n"), r.u64("g"), r.u64("message"))
			got, e = value(v), err
		}
		et := "-"
		if e != nil {
			et = errorText(e)
			got = "-"
			report.ErrorRows++
		} else {
			report.Rows++
			require(t, r[5] == "O,S", r)
		}
		require(t, got == r[4] && et == r[3], fmt.Sprint(r, got, et))
	}
	require(t, report.Rows+report.ErrorRows == 41, report)
	t.Logf("QR: %+v", report)
}
