package finitefieldscodes

import "testing"

func TestWeightDistributionKrawtchoukMacwilliamsReplay(t *testing.T) {
	for _, name := range []string{"weight_distribution", "krawtchouk", "macwilliams"} {
		report := replay(t.Errorf, "weights::"+name, func(r row) (string, error) {
			if name == "krawtchouk" {
				v, e := Krawtchouk(r.u32("q"), r.u32("n"), r.u32("j"), r.u32("x"))
				return value(v), e
			}
			out := make([]uint64, 70)
			var e error
			if name == "weight_distribution" {
				e = WeightDistribution(r.field(), r.usize("n"), r.usize("k"), r.list("generator"), out)
			} else {
				e = Macwilliams(r.u32("q"), r.usize("n"), r.u32("k"), r.list64("a"), out)
			}
			if e != nil {
				return "", e
			}
			for _, v := range out[r.usize("n")+1:] {
				require(t, v == 0, out)
			}
			return outList(out[:r.usize("n")+1]), nil
		})
		t.Logf("%s: %+v", name, report)
	}
}
