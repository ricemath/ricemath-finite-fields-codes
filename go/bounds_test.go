package finitefieldscodes

import (
	"math/big"
	"testing"
)

func TestSphereVolumeBoundsReplay(t *testing.T) {
	for _, c := range []struct {
		name, last string
		fn         func(uint32, uint32, uint32) (*big.Int, error)
	}{
		{"sphere_volume", "r", SphereVolume},
		{"singleton_bound", "d", SingletonBound},
		{"hamming_bound", "d", HammingBound},
		{"gilbert_varshamov_bound", "d", GilbertVarshamovBound},
	} {
		t.Logf("%s: %+v", c.name, replay(t.Errorf, "bounds::"+c.name, func(r row) (string, error) { v, e := c.fn(r.u32("q"), r.u32("n"), r.u32(c.last)); return value(v), e }))
	}
	t.Logf("plotkin: %+v", replay(t.Errorf, "bounds::plotkin_bound", func(r row) (string, error) { v, e := PlotkinBound(r.u32("n"), r.u32("d")); return value(v), e }))
	t.Logf("griesmer: %+v", replay(t.Errorf, "bounds::griesmer_length", func(r row) (string, error) {
		v, e := GriesmerLength(r.u32("q"), r.u32("k"), r.u64("d"))
		return value(v), e
	}))
}
