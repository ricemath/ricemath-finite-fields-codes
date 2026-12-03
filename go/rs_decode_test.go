package finitefieldscodes

import "testing"

func TestRsDecodeRsDecodeErasuresReplay(t *testing.T) {
	t.Logf("RsDecode: %+v", replay(t.Errorf, "rs_decode::rs_decode", rsReplay))
	replayData(t, "rs_erasures.tsv", 61, rsReplay)
}
