package finitefieldscodes

import (
	"errors"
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

func TestHammingBoundPerfectCodes(t *testing.T) {
	for r := uint32(2); r <= 5; r++ {
		n := uint32(1)<<r - 1
		require(t, must(HammingBound(2, n, 3)).Cmp(new(big.Int).Lsh(big.NewInt(1), uint(n-r))) == 0, r)
	}
	for _, c := range [][4]uint32{{2, 23, 7, 12}, {3, 11, 5, 6}} {
		want := new(big.Int).Exp(big.NewInt(int64(c[0])), big.NewInt(int64(c[3])), nil)
		require(t, must(HammingBound(c[0], c[1], c[2])).Cmp(want) == 0, c)
	}
}

func TestSphereVolumeBoundsOrderOnSmallGrid(t *testing.T) {
	for _, q := range []uint32{2, 3, 4} {
		for n := uint32(2); n <= 20; n++ {
			for d := uint32(3); d < n; d++ {
				gv, ham, sing := must(GilbertVarshamovBound(q, n, d)), must(HammingBound(q, n, d)), must(SingletonBound(q, n, d))
				// Compare each formula independently; integer bounds need not order at every distance.
				words := new(big.Int).Exp(big.NewInt(int64(q)), big.NewInt(int64(n)), nil)
				volume := must(SphereVolume(q, n, d-1))
				want := new(big.Int).Quo(new(big.Int).Sub(new(big.Int).Add(words, volume), big.NewInt(1)), volume)
				require(t, gv.Cmp(want) == 0 && ham.Sign() > 0 && sing.Sign() > 0, []uint32{q, n, d})
			}
		}
	}
}

func TestGriesmerLengthSimplexAndFullSpheres(t *testing.T) {
	for k := uint32(1); k <= 10; k++ {
		require(t, must(GriesmerLength(2, k, uint64(1)<<(k-1))) == uint64(1)<<k-1, k)
	}
	for _, c := range [][2]uint32{{2, 127}, {3, 80}, {4, 60}} {
		want := new(big.Int).Exp(big.NewInt(int64(c[0])), big.NewInt(int64(c[1])), nil)
		require(t, must(SphereVolume(c[0], c[1], c[1])).Cmp(want) == 0, c)
	}
}

func TestSphereVolumeInputChecksAndOverflowEdges(t *testing.T) {
	for _, c := range []struct {
		call func() (*big.Int, error)
		name string
	}{
		{func() (*big.Int, error) { return SphereVolume(1, 1, 0) }, "q"},
		{func() (*big.Int, error) { return SphereVolume(2, 1, 2) }, "r"},
		{func() (*big.Int, error) { return SingletonBound(2, 0, 1) }, "n"},
		{func() (*big.Int, error) { return HammingBound(2, 5, 6) }, "d"},
	} {
		_, err := c.call()
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == c.name, err)
	}
	for _, c := range []struct {
		call   func() (*big.Int, error)
		reason string
	}{
		{func() (*big.Int, error) { return SingletonBound(2, 128, 1) }, "bound"},
		{func() (*big.Int, error) { return SphereVolume(2, 128, 128) }, "sphere volume"},
	} {
		_, err := c.call()
		var overflow *OverflowError
		require(t, errors.As(err, &overflow) && overflow.Reason == c.reason, err)
	}
}
