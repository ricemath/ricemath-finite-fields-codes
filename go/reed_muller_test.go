package finitefieldscodes

import (
	"encoding/json"
	"errors"
	"testing"

	"github.com/ricemath/ricemath-finite-fields-codes-rust/go/internal/fixture"
)

func rmReplay(r row) (string, error) {
	switch r[0] {
	case "reed_muller::rm_dimension":
		v, e := RmDimension(r.u32("r"), r.u32("m"))
		return value(v), e
	case "reed_muller::rm_generator":
		v := make([]uint64, 66)
		k, e := RmGenerator(r.u32("r"), r.u32("m"), v)
		return "rows=" + list(v[:k]), e
	case "reed_muller::rm_encode":
		v, e := RmEncode(r.u32("r"), r.u32("m"), r.u64("message"))
		return value(v), e
	case "reed_muller::rm_decode":
		v, e := RmDecode(r.u32("r"), r.u32("m"), r.u64("word"))
		return decoded(v), e
	case "reed_muller::rm1_decode_ml":
		v, e := Rm1DecodeMl(r.u32("m"), r.u64("word"))
		return decoded(v), e
	default:
		var soft []int32
		if e := json.Unmarshal([]byte(r.arg("soft")), &soft); e != nil {
			return "", e
		}
		v, e := Rm1DecodeSoft(r.u32("m"), soft)
		return decoded(v), e
	}
}

func TestRmDimensionRmGeneratorRmEncodeRmDecodeRm1DecodeMlRm1DecodeSoft(t *testing.T) {
	for _, name := range []string{"rm_dimension", "rm_generator", "rm_encode", "rm_decode"} {
		t.Logf("%s: %+v", name, replay(t.Errorf, "reed_muller::"+name, rmReplay))
	}
	replayData(t, "rm1_ml.tsv", 47, rmReplay)
	for _, c := range []struct {
		r, m uint32
		name string
	}{{9, 0, "m"}, {0, 7, "m"}, {3, 2, "r"}} {
		_, e := RmDimension(c.r, c.m)
		var invalid *InvalidInputError
		require(t, errors.As(e, &invalid) && invalid.Name == c.name, e)
	}
}

func replayData(t *testing.T, path string, count int, fn func(row) (string, error)) {
	t.Helper()
	table := must(fixture.Read("../tests/data/" + path))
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
		}
		require(t, s == r[4] && et == r[3], []any{r, s, et})
	}
	t.Logf("%s: %+v", path, report)
	require(t, report.Rows+report.ErrorRows == count, report)
}
