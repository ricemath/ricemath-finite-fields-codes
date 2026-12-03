package finitefieldscodes

import (
	"math/big"
	"slices"
)

func weightOverflow() error { return &OverflowError{Reason: "weight arithmetic"} }
func weightFits(v *big.Int) bool {
	return v.BitLen() < 128 || v.Sign() < 0 && v.Cmp(new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))) == 0
}

func weightInputs(names string, bad ...bool) error {
	if i := slices.Index(bad, true); i >= 0 {
		v := map[byte][2]string{
			'q': {"q", "must be at least 2"}, 'n': {"n", "must be at most 64"},
			'N': {"n", "must be in 1..=64"}, 'k': {"k", "must be in 1..=n"},
			'j': {"j", "must be at most n"}, 'x': {"x", "must be at most n"},
		}[names[i]]
		return &InvalidInputError{Name: v[0], Reason: v[1]}
	}
	return nil
}

func weightInvalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

// WeightDistribution counts the p^k messages by Hamming weight of u*generator.
// Units: message counts, including deficient-rank multiplicities. Errors: InvalidInputError for n, k (also p^k>2^24), then generator; BufferTooSmallError for out. Output beyond n clears.
func WeightDistribution(field Fp, n, k int, generator []uint32, out []uint64) error {
	if e := weightInputs("Nk", n < 1 || n > 64, k < 1 || k > n); e != nil {
		return e
	}
	messages := uint64(1)
	for i := 0; i < k; i++ {
		messages *= uint64(field.p)
		if messages > 1<<24 {
			return weightInvalid("k", "too many messages")
		}
	}
	if len(generator) != k*n || slices.ContainsFunc(generator, func(v uint32) bool { return v >= field.p }) {
		return weightInvalid("generator", "must have k*n entries below p")
	}
	if e := checkRoom("out", out, n+1); e != nil {
		return e
	}
	clear(out)
	var digits, word [64]uint32
	for m := uint64(0); m < messages; m++ {
		weight := 0
		for _, v := range word[:n] {
			if v != 0 {
				weight++
			}
		}
		out[weight]++
		for i := 0; i < k; i++ {
			for j, g := range generator[i*n : (i+1)*n] {
				word[j] = field.Add(word[j], g)
			}
			digits[i]++
			if digits[i] < field.p {
				break
			}
			digits[i] = 0
		}
	}
	return nil
}

// Krawtchouk returns sum_s (-1)^s*(q-1)^(j-s)*C(x,s)*C(n-x,j-s), a unitless integer.
// Errors: InvalidInputError for q<2, n>64, j>n, then x>n; OverflowError for a term or ascending partial sum beyond signed 128 bits.
func Krawtchouk(q, n, j, x uint32) (*big.Int, error) {
	if e := weightInputs("qnjx", q < 2, n > 64, j > n, x > n); e != nil {
		return nil, e
	}
	sum := new(big.Int)
	start := uint32(max(0, int(j)-int(n-x)))
	for s := start; s <= min(j, x); s++ {
		term := new(big.Int).Exp(new(big.Int).SetUint64(uint64(q-1)), big.NewInt(int64(j-s)), nil)
		if !weightFits(term) {
			return nil, weightOverflow()
		}
		for _, choose := range []*big.Int{new(big.Int).Binomial(int64(x), int64(s)), new(big.Int).Binomial(int64(n-x), int64(j-s))} {
			if term.Mul(term, choose); !weightFits(term) {
				return nil, weightOverflow()
			}
		}
		if s%2 == 0 {
			sum.Add(sum, term)
		} else {
			sum.Sub(sum, term)
		}
		if !weightFits(sum) {
			return nil, weightOverflow()
		}
	}
	return sum, nil
}

// Macwilliams writes the dual distribution sum_i a[i]*K_j(i)/q^k in word counts.
// Errors: InvalidInputError for q, n, then a (length, size, negative/nonintegral counts); BufferTooSmallError for out; OverflowError for signed-128 intermediates or counts above uint64. Output beyond n clears.
func Macwilliams(q uint32, n int, k uint32, a []uint64, out []uint64) error {
	if e := weightInputs("qn", q < 2, n < 0 || n > 64); e != nil {
		return e
	}
	bad := func() error { return weightInvalid("a", "must be a distribution of size q^k") }
	if len(a) != n+1 || k >= 128 {
		return bad()
	}
	size := new(big.Int).Exp(new(big.Int).SetUint64(uint64(q)), big.NewInt(int64(k)), nil)
	total := new(big.Int)
	for _, v := range a {
		total.Add(total, new(big.Int).SetUint64(v))
	}
	if size.BitLen() > 128 || total.Cmp(size) != 0 {
		return bad()
	}
	if e := checkRoom("out", out, n+1); e != nil {
		return e
	}
	if !weightFits(size) {
		return weightOverflow()
	}
	clear(out)
	for j := 0; j <= n; j++ {
		sum := new(big.Int)
		for i, count := range a {
			v, e := Krawtchouk(q, uint32(n), uint32(j), uint32(i))
			if e != nil {
				return e
			}
			v.Mul(v, new(big.Int).SetUint64(count))
			if !weightFits(v) {
				return weightOverflow()
			}
			sum.Add(sum, v)
			if !weightFits(sum) {
				return weightOverflow()
			}
		}
		quotient, remainder := new(big.Int), new(big.Int)
		quotient.QuoRem(sum, size, remainder)
		if sum.Sign() < 0 || remainder.Sign() != 0 {
			return bad()
		}
		if !quotient.IsUint64() {
			return weightOverflow()
		}
		out[j] = quotient.Uint64()
	}
	return nil
}
