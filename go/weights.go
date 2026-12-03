package finitefieldscodes

import (
	"math/big"
	"slices"
)

func weightOverflow() error { return &OverflowError{Reason: "weight arithmetic"} }
func weightFits(v *big.Int) bool {
	return v.BitLen() < 128 || v.Sign() < 0 && v.BitLen() == 128 && v.TrailingZeroBits() == 127
}

func weightInputs(names string, bad ...bool) error {
	if i := slices.Index(bad, true); i >= 0 {
		reasons := map[byte]string{'q': "must be at least 2", 'n': "must be at most 64", 'N': "must be in 1..=64", 'k': "must be in 1..=n", 'j': "must be at most n", 'x': "must be at most n", 'F': "must be nonconstant", 'D': "must divide the degree of f", 'K': "too many messages", 'g': "must have k*n entries below p"}
		name := map[byte]string{'q': "q", 'n': "n", 'N': "n", 'k': "k", 'j': "j", 'x': "x", 'F': "f", 'D': "d", 'K': "k", 'g': "generator"}[names[i]]
		return &InvalidInputError{Name: name, Reason: reasons[names[i]]}
	}
	return nil
}

func weightInvalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

// WeightDistribution counts the p^k messages by Hamming weight of u*generator. Units: message counts, including deficient-rank multiplicities. Errors: InvalidInputError for n, k (also p^k>2^24), then generator; BufferTooSmallError for out. Output beyond n clears.
func WeightDistribution(field Fp, n, k int, generator []uint32, out []uint64) error {
	if e := weightInputs("Nk", n < 1 || n > 64, k < 1 || k > n); e != nil {
		return e
	}
	messages := new(big.Int).Exp(big.NewInt(int64(field.p)), big.NewInt(int64(k)), nil)
	if e := weightInputs("Kg", messages.BitLen() > 25 || messages.Uint64() > 1<<24, len(generator) != k*n || slices.ContainsFunc(generator, func(v uint32) bool { return v >= field.p })); e != nil {
		return e
	}
	if e := checkRoom("out", out, n+1); e != nil {
		return e
	}
	clear(out)
	var digits, word [64]uint32
	for m := uint64(0); m < messages.Uint64(); m++ {
		weight := 0
		for _, v := range word[:n] {
			weight += int(min(v, 1))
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

// Krawtchouk returns sum_s (-1)^s*(q-1)^(j-s)*C(x,s)*C(n-x,j-s), a unitless integer. Errors: InvalidInputError for q<2, n>64, j>n, then x>n; OverflowError for a term or ascending partial sum beyond signed 128 bits.
func Krawtchouk(q, n, j, x uint32) (*big.Int, error) {
	if e := weightInputs("qnjx", q < 2, n > 64, j > n, x > n); e != nil {
		return nil, e
	}
	sum := new(big.Int)
	start := uint32(max(0, int(j)-int(n-x)))
	for s := start; s <= min(j, x); s++ {
		term := new(big.Int).Exp(new(big.Int).SetUint64(uint64(q-1)), big.NewInt(int64(j-s)), nil)
		term.Mul(term, new(big.Int).Binomial(int64(x), int64(s)))
		term.Mul(term, new(big.Int).Binomial(int64(n-x), int64(j-s)))
		sum.Add(sum, new(big.Int).Mul(term, big.NewInt(1-2*int64(s%2))))
		if !weightFits(term) || !weightFits(sum) {
			return nil, weightOverflow()
		}
	}
	return sum, nil
}

// Macwilliams writes the dual distribution sum_i a[i]*K_j(i)/q^k in word counts. Errors: InvalidInputError for q, n, then a (length, size, negative/nonintegral counts); BufferTooSmallError for out; OverflowError for signed-128 intermediates or counts above uint64. Output beyond n clears.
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
	clear(out)
	for j := 0; j <= n; j++ {
		sum := new(big.Int)
		for i, count := range a {
			v, e := Krawtchouk(q, uint32(n), uint32(j), uint32(i))
			if e != nil {
				return e
			}
			v.Mul(v, new(big.Int).SetUint64(count))
			sum.Add(sum, v)
			if !weightFits(v) || !weightFits(sum) {
				return weightOverflow()
			}
		}
		remainder := new(big.Int)
		sum.QuoRem(sum, size, remainder)
		if sum.Sign() < 0 || remainder.Sign() != 0 {
			return bad()
		}
		if !sum.IsUint64() {
			return weightOverflow()
		}
		out[j] = sum.Uint64()
	}
	return nil
}
