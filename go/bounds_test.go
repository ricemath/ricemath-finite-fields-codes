package finitefieldscodes

import "testing"

func TestSphereVolumeBoundsReplay(t *testing.T) {
	for name, fn := range map[string]func(row) (string, error){
		"sphere_volume": func(r row) (string, error) {
			v, e := SphereVolume(r.u32("q"), r.u32("n"), r.u32("r"))
			return value(v), e
		},
		"singleton_bound": func(r row) (string, error) {
			v, e := SingletonBound(r.u32("q"), r.u32("n"), r.u32("d"))
			return value(v), e
		},
		"hamming_bound": func(r row) (string, error) {
			v, e := HammingBound(r.u32("q"), r.u32("n"), r.u32("d"))
			return value(v), e
		},
		"gilbert_varshamov_bound": func(r row) (string, error) {
			v, e := GilbertVarshamovBound(r.u32("q"), r.u32("n"), r.u32("d"))
			return value(v), e
		},
		"plotkin_bound": func(r row) (string, error) { v, e := PlotkinBound(r.u32("n"), r.u32("d")); return value(v), e },
		"griesmer_length": func(r row) (string, error) {
			v, e := GriesmerLength(r.u32("q"), r.u32("k"), r.u64("d"))
			return value(v), e
		},
	} {
		t.Logf("%s: %+v", name, replay(t.Errorf, "bounds::"+name, fn))
	}
}
