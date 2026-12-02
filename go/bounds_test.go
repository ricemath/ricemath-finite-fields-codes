package finitefieldscodes

import (
	"math/big"
	"testing"
)

func TestSphereVolumeBoundsReplay(t *testing.T) {
	for name, fn := range map[string]func(uint32, uint32, uint32) (*big.Int, error){
		"sphere_volume": SphereVolume, "singleton_bound": SingletonBound,
		"hamming_bound": HammingBound, "gilbert_varshamov_bound": GilbertVarshamovBound,
	} {
		t.Logf("%s: %+v", name, replay(t.Errorf, "bounds::"+name, func(r row) (string, error) {
			last := "d"
			if name == "sphere_volume" {
				last = "r"
			}
			v, e := fn(r.u32("q"), r.u32("n"), r.u32(last))
			return value(v), e
		}))
	}
	t.Logf("plotkin: %+v", replay(t.Errorf, "bounds::plotkin_bound", func(r row) (string, error) { v, e := PlotkinBound(r.u32("n"), r.u32("d")); return value(v), e }))
	t.Logf("griesmer: %+v", replay(t.Errorf, "bounds::griesmer_length", func(r row) (string, error) {
		v, e := GriesmerLength(r.u32("q"), r.u32("k"), r.u64("d"))
		return value(v), e
	}))
}
