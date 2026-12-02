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

func TestHammingBoundPerfectCodes(t *testing.T) {
	for r := uint32(2); r <= 5; r++ {
		n := uint32(1)<<r - 1
		require(t, must(HammingBound(2, n, 3)).Cmp(new(big.Int).Lsh(big.NewInt(1), uint(n-r))) == 0, n)
	}
	require(t, must(HammingBound(2, 23, 7)).Uint64() == 1<<12, "binary Golay")
	require(t, must(HammingBound(3, 11, 5)).Uint64() == 729, "ternary Golay")
}

func TestGriesmerLengthSimplexAndSphereVolumeFull(t *testing.T) {
	for k := uint32(1); k <= 10; k++ {
		require(t, must(GriesmerLength(2, k, 1<<(k-1))) == 1<<k-1, k)
	}
	for _, c := range [][2]uint32{{2, 127}, {3, 80}, {4, 60}} {
		require(t, must(SphereVolume(c[0], c[1], c[1])).Cmp(new(big.Int).Exp(new(big.Int).SetUint64(uint64(c[0])), new(big.Int).SetUint64(uint64(c[1])), nil)) == 0, c)
	}
}

func TestSphereVolumeInputChecksAndOverflowEdges(t *testing.T) {
	for _, c := range []struct {
		fn      func(uint32, uint32, uint32) (*big.Int, error)
		q, n, d uint32
		want    string
	}{
		{SphereVolume, 1, 1, 0, "InvalidInput:q"},
		{SphereVolume, 2, 1, 2, "InvalidInput:r"},
		{SingletonBound, 2, 0, 1, "InvalidInput:n"},
		{HammingBound, 2, 5, 6, "InvalidInput:d"},
		{SingletonBound, 2, 128, 1, "Overflow"},
		{SphereVolume, 2, 128, 128, "Overflow"},
	} {
		_, e := c.fn(c.q, c.n, c.d)
		require(t, errorText(e) == c.want, e)
	}
}
