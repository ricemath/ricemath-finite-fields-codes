package finitefieldscodes

import (
	"encoding/json"
	"fmt"
	"testing"
)

func rsDecodeReplay(r row) (string, error) {
	out := make([]uint32, 70)
	for i := range out {
		out[i] = 9
	}
	var erasures []int
	decode := RsDecode
	if r[0] == "rs_decode::rs_decode_erasures" {
		out = out[:r.usize("room")]
		if e := json.Unmarshal([]byte(r.arg("erasures")), &erasures); e != nil {
			return "", e
		}
		decode = func(f Fp, n, k int, a uint32, w, o []uint32) (int, error) {
			return RsDecodeErasures(f, n, k, a, w, erasures, o)
		}
	}
	n := r.usize("n")
	v, e := decode(r.field(), n, r.usize("k"), r.u32("alpha"), r.list("word"), out)
	if e != nil {
		return "", e
	}
	if Degree(out[n:]) != -1 {
		return "nonzero tail", nil
	}
	return fmt.Sprintf("%s;errors=%d", outList(out[:n]), v), nil
}

func TestRsDecodeRsDecodeErasuresReplay(t *testing.T) {
	t.Logf("RsDecode: %+v", replay(t.Errorf, "rs_decode::rs_decode", rsDecodeReplay))
	replayData(t, "rs_erasures.tsv", 61, rsDecodeReplay)
}
