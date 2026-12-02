package finitefieldscodes

import (
	"errors"
	"strings"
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
	for _, r := range rows("bch_decode::bch_decode") {
		if !strings.HasPrefix(r[3], "InvalidInput:") {
			continue
		}
		_, e := BchDecode(r.u32("m"), r.u32("prim"), r.u32("t"), r.u64("word"))
		var invalid *InvalidInputError
		require(t, errors.As(e, &invalid) && "InvalidInput:"+invalid.Name == r[3], e)
		other := BchSyndromes(r.u32("m"), r.u32("prim"), r.u32("t"), r.u64("word"), make([]uint32, 64))
		require(t, e.Error() == other.Error(), e)
	}
}
