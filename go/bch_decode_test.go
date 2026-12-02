package finitefieldscodes

import (
	"errors"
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
