package finitefieldscodes

import "testing"

func rsReplay(r row) (string, error) {
	out := make([]uint32, 70)
	for i := range out {
		out[i] = 9
	}
	n, k, a, f := r.usize("n"), r.usize("k"), r.u32("alpha"), r.field()
	var e error
	length := n
	switch r[0] {
	case "reed_solomon::rs_generator":
		length, e = RsGenerator(f, n, k, a, out)
	case "reed_solomon::rs_encode":
		e = RsEncode(f, n, k, a, r.list("message"), out)
	default:
		length = n - k
		e = RsSyndromes(f, n, k, a, r.list("word"), out)
	}
	if e != nil {
		return "", e
	}
	if Degree(out[length:]) != -1 {
		return "nonzero tail", nil
	}
	return outList(out[:length]), nil
}

func TestRsGeneratorRsEncodeRsSyndromesReplay(t *testing.T) {
	for _, name := range []string{"rs_generator", "rs_encode", "rs_syndromes"} {
		t.Logf("%s: %+v", name, replay(t.Errorf, "reed_solomon::"+name, rsReplay))
	}
}
