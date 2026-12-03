package finitefieldscodes

import (
	"errors"
	"math/bits"
	"testing"
)

func TestHammingEncodeReplayFixtures(t *testing.T) {
	word := func(f func(uint32, uint64) (BinaryDecoded, error)) func(row) (string, error) {
		return func(r row) (string, error) { d, e := f(r.u32("r"), r.u64("word")); return decoded(d), e }
	}
	enc := func(f func(uint32, uint64) (uint64, error)) func(row) (string, error) {
		return func(r row) (string, error) { v, e := f(r.u32("r"), r.u64("message")); return value(v), e }
	}
	cases := []struct {
		name       string
		fn         func(row) (string, error)
		rows, errs int
	}{
		{"hamming::hamming_encode", enc(HammingEncode), 20, 3},
		{"hamming::hamming_syndrome", func(r row) (string, error) {
			v, e := HammingSyndrome(r.u32("r"), r.u64("word"))
			return value(v), e
		}, 60, 3},
		{"hamming::hamming_decode", word(HammingDecode), 60, 3},
		{"hamming::extended_hamming_encode", enc(ExtendedHammingEncode), 20, 3},
		{"hamming::extended_hamming_decode", word(ExtendedHammingDecode), 40, 23},
	}
	for _, c := range cases {
		report := replay(t.Errorf, c.name, c.fn)
		t.Logf("%s: %+v", c.name, report)
		require(t, report.Rows == c.rows && report.ErrorRows == c.errs, report)
	}
}

func checkSingleErrors(t *testing.T, r uint32, message uint64) {
	t.Helper()
	n, total := uint32(1)<<r-1, uint32(1)<<r
	c := must(HammingEncode(r, message))
	require(t, must(HammingSyndrome(r, c)) == 0, c)
	for bit := range n {
		d := must(HammingDecode(r, c^1<<bit))
		require(t, d == BinaryDecoded{Codeword: c, Message: message, Errors: 1}, d)
	}
	e := must(ExtendedHammingEncode(r, message))
	require(t, bits.OnesCount64(e)%2 == 0, e)
	for a := range total {
		for b := a + 1; b < total; b++ {
			_, err := ExtendedHammingDecode(r, e^1<<a^1<<b)
			require(t, errors.Is(err, ErrDecodingFailure), err)
		}
	}
}

func TestHammingDecodeSingleErrorsAndDistances(t *testing.T) {
	for r := uint32(2); r <= 5; r++ {
		limit := uint64(1) << (1<<r - 1 - r)
		step := uint64(1)
		if r == 5 {
			step = limit / 200
		}
		for message := uint64(0); message < limit; message += step {
			checkSingleErrors(t, r, message)
		}
	}
	for r := uint32(2); r <= 3; r++ {
		limit := uint64(1) << (1<<r - 1 - r)
		minimum := [2]int{64, 64}
		for a := range limit {
			for b := a + 1; b < limit; b++ {
				minimum[0] = min(minimum[0], bits.OnesCount64(must(HammingEncode(r, a))^must(HammingEncode(r, b))))
				minimum[1] = min(minimum[1], bits.OnesCount64(must(ExtendedHammingEncode(r, a))^must(ExtendedHammingEncode(r, b))))
			}
		}
		require(t, minimum == [2]int{3, 4}, minimum)
	}
}

func TestHammingEncodeInputRanges(t *testing.T) {
	cases := []struct {
		name string
		call func() error
		want string
	}{
		{"encode r", func() error { _, e := HammingEncode(1, 0); return e }, "r"},
		{"encode message", func() error { _, e := HammingEncode(2, 2); return e }, "message"},
		{"extended encode message", func() error { _, e := ExtendedHammingEncode(2, 2); return e }, "message"},
		{"syndrome word", func() error { _, e := HammingSyndrome(2, 8); return e }, "word"},
		{"extended decode word", func() error { _, e := ExtendedHammingDecode(2, 16); return e }, "word"},
		{"extended decode r", func() error { _, e := ExtendedHammingDecode(7, 0); return e }, "r"},
	}
	for _, c := range cases {
		var invalid *InvalidInputError
		err := c.call()
		require(t, errors.As(err, &invalid) && invalid.Name == c.want && errors.Is(err, ErrInvalidInput), c.name)
	}
	_, err := ExtendedHammingDecode(6, 1<<63)
	require(t, err == nil, err)
}
