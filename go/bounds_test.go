package finitefieldscodes

import (
	"math/big"
	"testing"
)

func TestSphereVolumeBoundsReplay(t *testing.T) {
	for name, fn := range map[string]func(row) (*big.Int, error){
		"sphere_volume":           func(r row) (*big.Int, error) { return SphereVolume(r.u32("q"), r.u32("n"), r.u32("r")) },
		"singleton_bound":         func(r row) (*big.Int, error) { return SingletonBound(r.u32("q"), r.u32("n"), r.u32("d")) },
		"hamming_bound":           func(r row) (*big.Int, error) { return HammingBound(r.u32("q"), r.u32("n"), r.u32("d")) },
		"gilbert_varshamov_bound": func(r row) (*big.Int, error) { return GilbertVarshamovBound(r.u32("q"), r.u32("n"), r.u32("d")) },
		"plotkin_bound":           func(r row) (*big.Int, error) { return PlotkinBound(r.u32("n"), r.u32("d")) },
	} {
		t.Logf("%s: %+v", name, replayWith(t.Errorf, "bounds::"+name, func(r row) row { return r }, fn, value[*big.Int]))
	}
	t.Logf("griesmer: %+v", replayWith(t.Errorf, "bounds::griesmer_length", func(r row) row { return r }, func(r row) (uint64, error) { return GriesmerLength(r.u32("q"), r.u32("k"), r.u64("d")) }, value[uint64]))
}
