// BCH fixture replays and generated QR/cyclic rows.
package finitefieldscodes

import (
	"fmt"
	"testing"

	"github.com/ricemath/ricemath-finite-fields-codes-rust/go/internal/fixture"
)

func textValue[T any](v T, e error) (string, error) { return value(v), e }

func TestBchGeneratorBchDimensionBchEncodeBchSyndromesReplay(t *testing.T) {
	for name, fn := range map[string]func(row) (string, error){
		"bch_generator": func(r row) (string, error) {
			return textValue(BchGenerator(r.u32("m"), r.u32("prim"), r.u32("t")))
		},
		"bch_dimension": func(r row) (string, error) {
			return textValue(BchDimension(r.u32("m"), r.u32("prim"), r.u32("t")))
		},
		"bch_encode": func(r row) (string, error) {
			return textValue(BchEncode(r.u32("m"), r.u32("prim"), r.u32("t"), r.u64("message")))
		},
		"bch_syndromes": func(r row) (string, error) {
			out := make([]uint32, 2*r.u32("t"))
			e := BchSyndromes(r.u32("m"), r.u32("prim"), r.u32("t"), r.u64("word"), out)
			return outList(out), e
		},
	} {
		t.Logf("%s: %+v", name, replay(t.Errorf, "bch::"+name, fn))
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
