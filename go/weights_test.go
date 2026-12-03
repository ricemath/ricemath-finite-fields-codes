package finitefieldscodes

import (
	"math/big"
	"os"
	"reflect"
	"regexp"
	"slices"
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

func TestWeightDistributionMessageCountsAndDualInvolution(t *testing.T) {
	for _, r := range rows("weights::weight_distribution") {
		if r[3] != "-" {
			continue
		}
		n, k, p := r.usize("n"), r.u32("k"), r.u32("p")
		a := make([]uint64, n+1)
		require(t, WeightDistribution(r.field(), n, int(k), r.list("generator"), a) == nil, r)
		var total uint64
		for _, v := range a {
			total += v
		}
		require(t, new(big.Int).SetUint64(total).Cmp(new(big.Int).Exp(new(big.Int).SetUint64(uint64(p)), big.NewInt(int64(k)), nil)) == 0, total)
		if n == 7 || n == 24 || n == 11 {
			dual, back := make([]uint64, n+1), make([]uint64, n+1)
			require(t, Macwilliams(p, n, k, a, dual) == nil, dual)
			require(t, Macwilliams(p, n, uint32(n)-k, dual, back) == nil, back)
			require(t, slices.Equal(a, back), back)
		}
		if n == 24 {
			require(t, a[8] == 759 && a[12] == 2576, a)
		}
	}
}

func TestKrawtchoukOrthogonality(t *testing.T) {
	for _, q := range []uint32{2, 3} {
		for n := uint32(0); n <= 8; n++ {
			for i := uint32(0); i <= n; i++ {
				for j := uint32(0); j <= n; j++ {
					sum := new(big.Int)
					for x := uint32(0); x <= n; x++ {
						term := new(big.Int).Binomial(int64(n), int64(x))
						term.Mul(term, new(big.Int).Exp(big.NewInt(int64(q-1)), big.NewInt(int64(x)), nil))
						term.Mul(term, must(Krawtchouk(q, n, i, x)))
						term.Mul(term, must(Krawtchouk(q, n, j, x)))
						sum.Add(sum, term)
					}
					want := new(big.Int)
					if i == j {
						want.Exp(big.NewInt(int64(q)), big.NewInt(int64(n)), nil)
						want.Mul(want, new(big.Int).Exp(big.NewInt(int64(q-1)), big.NewInt(int64(i)), nil))
						want.Mul(want, new(big.Int).Binomial(int64(n), int64(i)))
					}
					require(t, sum.Cmp(want) == 0, []any{q, n, i, j, sum, want})
				}
			}
		}
	}
}

func TestWeightDistributionInputChecks(t *testing.T) {
	f := must(NewFp(2))
	for _, tc := range []struct {
		n, k int
		g    []uint32
		want string
	}{{0, 0, nil, "InvalidInput:n"}, {65, 0, nil, "InvalidInput:n"}, {1, 0, nil, "InvalidInput:k"}, {1, 2, nil, "InvalidInput:k"}, {25, 25, nil, "InvalidInput:k"}, {1, 1, []uint32{2}, "InvalidInput:generator"}, {1, 1, nil, "InvalidInput:generator"}, {1, 1, []uint32{1}, "BufferTooSmall:out"}} {
		require(t, errorText(WeightDistribution(f, tc.n, tc.k, tc.g, nil)) == tc.want, tc)
	}
	out := make([]uint64, 70)
	require(t, WeightDistribution(f, 2, 2, []uint32{1, 0, 1, 0}, out) == nil, out)
	require(t, slices.Equal(out[:3], []uint64{2, 2, 0}), out)
}

func TestKrawtchoukInputChecks(t *testing.T) {
	for _, tc := range []struct {
		q, n, j, x uint32
		want       string
	}{{1, 65, 66, 66, "InvalidInput:q"}, {2, 65, 66, 66, "InvalidInput:n"}, {2, 1, 2, 2, "InvalidInput:j"}, {2, 1, 1, 2, "InvalidInput:x"}, {^uint32(0), 64, 64, 0, "Overflow"}} {
		_, e := Krawtchouk(tc.q, tc.n, tc.j, tc.x)
		require(t, errorText(e) == tc.want, e)
	}
}

func TestMacwilliamsInputChecksAndOverflow(t *testing.T) {
	for _, tc := range []struct {
		q    uint32
		n    int
		k    uint32
		a    []uint64
		want string
	}{{1, 65, 0, nil, "InvalidInput:q"}, {2, 65, 0, nil, "InvalidInput:n"}, {2, 1, 128, []uint64{1, 1}, "InvalidInput:a"}, {2, 1, 0, []uint64{1, 0}, "BufferTooSmall:out"}} {
		require(t, errorText(Macwilliams(tc.q, tc.n, tc.k, tc.a, nil)) == tc.want, tc)
	}
	out := make([]uint64, 70)
	for _, tc := range []struct {
		k uint32
		a []uint64
	}{{1, []uint64{0, 1, 1}}, {2, []uint64{1, 3, 0}}} {
		require(t, errorText(Macwilliams(2, 2, tc.k, tc.a, out)) == "InvalidInput:a", tc)
	}
	require(t, Macwilliams(4, 0, 0, []uint64{1}, out) == nil && out[0] == 1, out)
	require(t, slices.Equal(out[1:], make([]uint64, 69)), out)
	a := make([]uint64, 65)
	a[0] = 1
	require(t, Macwilliams(2, 64, 0, a, out) == nil, out)
	require(t, errorText(Macwilliams(3, 64, 0, a, out)) == "Overflow", out)
}

func TestMacwilliamsHammingDualInvolution(t *testing.T) {
	g := []uint32{1, 0, 0, 0, 1, 1, 0, 0, 1, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 1, 1, 0, 0, 0, 1, 1, 1, 1}
	a, dual, back := make([]uint64, 8), make([]uint64, 8), make([]uint64, 8)
	require(t, WeightDistribution(must(NewFp(2)), 7, 4, g, a) == nil, a)
	require(t, a[1] == 0 && a[2] == 0, a)
	require(t, Macwilliams(2, 7, 4, a, dual) == nil, dual)
	require(t, Macwilliams(2, 7, 3, dual, back) == nil && slices.Equal(a, back), back)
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
			require(t, ports[m[1]] != nil, m[1])
		}
	}
	require(t, len(found) == 57 && len(ports) == len(found), len(found))
	for name, fn := range ports {
		require(t, found[name] && reflect.TypeOf(fn).Kind() == reflect.Func, name)
	}
}
