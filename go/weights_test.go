package finitefieldscodes

import (
	"io/fs"
	"os"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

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
		data, e := fs.ReadFile(os.DirFS("../src"), module+".rs")
		require(t, e == nil, e)
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, m := range pattern.FindAllStringSubmatch(source, -1) {
			require(t, !found[m[1]], m[1])
			found[m[1]] = true
			require(t, ports[m[1]] != nil, m[1])
		}
	}
	require(t, len(found) == 57 && len(ports) == len(found), len(found))
	for name, fn := range ports {
		require(t, found[name] && reflect.TypeOf(fn).Kind() == reflect.Func, name)
	}
}
