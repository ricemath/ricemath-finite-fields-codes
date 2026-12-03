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
	syn := func(r row) (string, error) { v, e := HammingSyndrome(r.u32("r"), r.u64("word")); return value(v), e }
	cases := []struct {
		name       string
		fn         func(row) (string, error)
		rows, errs int
	}{
		{"hamming::hamming_encode", enc(HammingEncode), 20, 3},
		{"hamming::hamming_syndrome", syn, 60, 3},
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

func TestHammingDecodeSingleErrorsAndDistances(t *testing.T) {
	for r := uint32(2); r <= 4; r++ {
		n, total := uint32(1)<<r-1, uint32(1)<<r
		for message := range uint64(1) << (n - r) {
			c, e := must(HammingEncode(r, message)), must(ExtendedHammingEncode(r, message))
			require(t, must(HammingSyndrome(r, c)) == 0 && bits.OnesCount64(e)%2 == 0, c)
			for bit := range n {
				d := must(HammingDecode(r, c^1<<bit))
				require(t, d == BinaryDecoded{Codeword: c, Message: message, Errors: 1}, d)
			}
			for a := range total {
				_, err := ExtendedHammingDecode(r, e^1<<a^1<<((a+1)%total))
				require(t, errors.Is(err, ErrDecodingFailure), err)
			}
			require(t, message == 0 || bits.OnesCount64(c) >= 3 && bits.OnesCount64(e) >= 4, message)
		}
	}
}

func TestHammingEncodeInputRanges(t *testing.T) {
	cases := []struct {
		call func() error
		want string
	}{
		{func() error { _, e := HammingEncode(1, 0); return e }, "r"},
		{func() error { _, e := HammingEncode(2, 2); return e }, "message"},
		{func() error { _, e := ExtendedHammingEncode(2, 2); return e }, "message"},
		{func() error { _, e := HammingSyndrome(2, 8); return e }, "word"},
		{func() error { _, e := ExtendedHammingDecode(2, 16); return e }, "word"},
		{func() error { _, e := ExtendedHammingDecode(7, 0); return e }, "r"},
	}
	for _, c := range cases {
		var invalid *InvalidInputError
		err := c.call()
		require(t, errors.As(err, &invalid) && invalid.Name == c.want && errors.Is(err, ErrInvalidInput), c.want)
	}
	_, err := ExtendedHammingDecode(6, 1<<63)
	require(t, err == nil, err)
}
