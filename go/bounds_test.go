package finitefieldscodes

import (
	"math/big"
	"testing"
)

func TestSphereVolumeBoundsReplay(t *testing.T) {
	for _, c := range []struct {
		name       string
		fn         func(uint32, uint32, uint32) (*big.Int, error)
		rows, errs int
	}{
		{"sphere_volume", SphereVolume, 6, 4}, {"singleton_bound", SingletonBound, 36, 12}, {"hamming_bound", HammingBound, 30, 18}, {"gilbert_varshamov_bound", GilbertVarshamovBound, 30, 18},
	} {
		report := replay(t.Errorf, "bounds::"+c.name, func(r row) (string, error) {
			last := "d"
			if c.name == "sphere_volume" {
				last = "r"
			}
			v, e := c.fn(r.u32("q"), r.u32("n"), r.u32(last))
			return value(v), e
		})
		t.Logf("%s: %+v", c.name, report)
		require(t, report.Rows == c.rows && report.ErrorRows == c.errs, report)
	}
	for _, name := range []string{"plotkin_bound", "griesmer_length"} {
		report := replay(t.Errorf, "bounds::"+name, func(r row) (string, error) {
			if name == "plotkin_bound" {
				v, e := PlotkinBound(r.u32("n"), r.u32("d"))
				return value(v), e
			}
			v, e := GriesmerLength(r.u32("q"), r.u32("k"), r.u64("d"))
			return value(v), e
		})
		t.Logf("%s: %+v", name, report)
	}
}
