package finitefieldscodes

import (
	"math/big"
	"os"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

func replayWeights(t *testing.T, name string, fn func(row, []uint64) error) {
	t.Helper()
	t.Logf("%s: %+v", name, replay(t.Errorf, "weights::"+name, func(r row) (string, error) {
		out := make([]uint64, r.usize("n")+1)
		e := fn(r, out)
		return outList(out), e
	}))
}

func TestWeightDistributionKrawtchoukMacwilliamsReplay(t *testing.T) {
	replayWeights(t, "weight_distribution", func(r row, out []uint64) error {
		return WeightDistribution(r.field(), r.usize("n"), r.usize("k"), r.list("generator"), out)
	})
	replayWeights(t, "macwilliams", func(r row, out []uint64) error {
		return Macwilliams(r.u32("q"), r.usize("n"), r.u32("k"), r.list64("a"), out)
	})
	t.Logf("krawtchouk: %+v", replayWith(t.Errorf, "weights::krawtchouk", func(r row) row { return r }, func(r row) (*big.Int, error) { return Krawtchouk(r.u32("q"), r.u32("n"), r.u32("j"), r.u32("x")) }, value[*big.Int]))
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"is_prime": IsPrime, "degree": Degree, "add": Add, "sub": Sub, "scale": Scale, "mul": Mul, "div_rem": DivRem, "rem": Rem, "monic": Monic, "gcd": Gcd, "eval": Eval, "derivative": Derivative, "mul_mod": MulMod, "pow_mod": PowMod,
		"is_irreducible": IsIrreducible, "order_of_x": OrderOfX, "is_primitive": IsPrimitive, "first_irreducible": FirstIrreducible, "first_primitive": FirstPrimitive, "count_irreducible": CountIrreducible, "count_primitive": CountPrimitive,
		"hamming_encode": HammingEncode, "hamming_syndrome": HammingSyndrome, "hamming_decode": HammingDecode, "extended_hamming_encode": ExtendedHammingEncode, "extended_hamming_decode": ExtendedHammingDecode,
		"bch_generator": BchGenerator, "bch_dimension": BchDimension, "bch_encode": BchEncode, "bch_syndromes": BchSyndromes, "bch_decode": BchDecode, "qr_generators": QrGenerators, "cyclic_encode": CyclicEncode,
		"sphere_volume": SphereVolume, "singleton_bound": SingletonBound, "hamming_bound": HammingBound, "gilbert_varshamov_bound": GilbertVarshamovBound, "plotkin_bound": PlotkinBound, "griesmer_length": GriesmerLength,
		"rm_dimension": RmDimension, "rm_generator": RmGenerator, "rm_encode": RmEncode, "rm_decode": RmDecode, "rm1_decode_ml": Rm1DecodeMl, "rm1_decode_soft": Rm1DecodeSoft, "rs_generator": RsGenerator, "rs_encode": RsEncode, "rs_syndromes": RsSyndromes, "rs_decode": RsDecode, "rs_decode_erasures": RsDecodeErasures,
		"squarefree_factorization": SquarefreeFactorization, "distinct_degree_factorization": DistinctDegreeFactorization, "equal_degree_factorization": EqualDegreeFactorization, "factor": NewFactor, "weight_distribution": WeightDistribution, "krawtchouk": Krawtchouk, "macwilliams": Macwilliams,
	}
	found := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)\(`)
	for _, module := range []string{"bch", "bch_decode", "bounds", "factor", "field", "hamming", "irreducible", "poly", "reed_muller", "reed_solomon", "rs_decode", "sqfree", "weights"} {
		data, e := os.ReadFile("../src/" + module + ".rs")
		require(t, e == nil, e)
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, m := range pattern.FindAllStringSubmatch(source, -1) {
			require(t, !found[m[1]], m[1])
			found[m[1]] = true
			require(t, ports[m[1]] != nil && reflect.TypeOf(ports[m[1]]).Kind() == reflect.Func, m[1])
			delete(ports, m[1])
		}
	}
	require(t, len(found) == 57 && len(ports) == 0, len(found))
}
