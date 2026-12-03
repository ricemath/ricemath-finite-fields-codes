package finitefieldscodes

import (
	"encoding/json"
	"errors"
	"testing"

	"github.com/ricemath/ricemath-finite-fields-codes-rust/go/internal/fixture"
)

func jsonArg[T any](r row, name string) T {
	var v T
	e := json.Unmarshal([]byte(r.arg(name)), &v)
	return must(v, e)
}
func textDecoded(v BinaryDecoded, e error) (string, error) { return decoded(v), e }
func TestRmDimensionRmGeneratorRmEncodeRmDecodeRm1DecodeMlRm1DecodeSoft(t *testing.T) {
	functions := map[string]func(row) (string, error){
		"rm_dimension": func(r row) (string, error) { return textValue(RmDimension(r.u32("r"), r.u32("m"))) },
		"rm_generator": func(r row) (string, error) {
			v := make([]uint64, 66)
			k, e := RmGenerator(r.u32("r"), r.u32("m"), v)
			return "rows=" + list(v[:k]), e
		},
		"rm_encode":     func(r row) (string, error) { return textValue(RmEncode(r.u32("r"), r.u32("m"), r.u64("message"))) },
		"rm_decode":     func(r row) (string, error) { return textDecoded(RmDecode(r.u32("r"), r.u32("m"), r.u64("word"))) },
		"rm1_decode_ml": func(r row) (string, error) { return textDecoded(Rm1DecodeMl(r.u32("m"), r.u64("word"))) },
		"rm1_decode_soft": func(r row) (string, error) {
			return textDecoded(Rm1DecodeSoft(r.u32("m"), jsonArg[[]int32](r, "soft")))
		},
	}
	for _, name := range []string{"rm_dimension", "rm_generator", "rm_encode", "rm_decode"} {
		t.Logf("%s: %+v", name, replay(t.Errorf, "reed_muller::"+name, functions[name]))
	}
	replayData(t, "rm1_ml.tsv", 47, func(r row) (string, error) { return functions[r[0][13:]](r) })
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
			et, s = errorText(e), "-"
			report.ErrorRows++
		} else {
			report.Rows++
		}
		require(t, s == r[4] && et == r[3], []any{r, s, et})
	}
	t.Logf("%s: %+v", path, report)
	require(t, report.Rows+report.ErrorRows == count, report)
}
