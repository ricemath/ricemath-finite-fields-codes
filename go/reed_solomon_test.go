package finitefieldscodes

import (
	"fmt"
	"slices"
	"testing"
)

func rsReplay(r row) (string, error) {
	out := slices.Repeat([]uint32{9}, 70)
	n, k, a, f := r.usize("n"), r.usize("k"), r.u32("alpha"), r.field()
	var e error
	suffix := ""
	length := n
	switch r[0] {
	case "reed_solomon::rs_generator":
		length, e = RsGenerator(f, n, k, a, out)
	case "reed_solomon::rs_encode":
		e = RsEncode(f, n, k, a, r.list("message"), out)
	case "rs_decode::rs_decode", "rs_decode::rs_decode_erasures":
		var erasures []int
		if r[0] == "rs_decode::rs_decode_erasures" {
			erasures = jsonArg[[]int](r, "erasures")
			out = out[:r.usize("room")]
		}
		var changed int
		changed, e = RsDecodeErasures(f, n, k, a, r.list("word"), erasures, out)
		suffix = fmt.Sprintf(";errors=%d", changed)
	default:
		length = n - k
		e = RsSyndromes(f, n, k, a, r.list("word"), out)
	}
	if e == nil && Degree(out[length:]) != -1 {
		return "nonzero tail", nil
	}
	return outList(out[:max(0, min(length, len(out)))]) + suffix, e
}

func TestRsGeneratorRsEncodeRsSyndromesReplay(t *testing.T) {
	for _, name := range []string{"rs_generator", "rs_encode", "rs_syndromes"} {
		t.Logf("%s: %+v", name, replay(t.Errorf, "reed_solomon::"+name, rsReplay))
	}
}
