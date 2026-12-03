package finitefieldscodes

import "math/big"

func weightOverflow() error { return &OverflowError{Reason: "weight arithmetic"} }
func weightFits(v *big.Int) bool {
	if v.Sign() >= 0 {
		return v.BitLen() <= 127
	}
	return v.Cmp(new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))) >= 0
}

func weightInvalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

// WeightDistribution counts the p^k messages by Hamming weight of u*generator.
// Output units are message counts, including multiplicities for deficient rank.
// Errors: InvalidInputError for n, k (including p^k>2^24), then generator;
// BufferTooSmallError for out. Output entries beyond n are cleared.
func WeightDistribution(field Fp, n, k int, generator []uint32, out []uint64) error {
	if n < 1 || n > 64 {
		return weightInvalid("n", "must be in 1..=64")
	}
	if k < 1 || k > n {
		return weightInvalid("k", "must be in 1..=n")
	}
	messages := uint64(1)
	for i := 0; i < k; i++ {
		messages *= uint64(field.p)
		if messages > 1<<24 {
			return weightInvalid("k", "too many messages")
		}
	}
	if len(generator) != k*n {
		return weightInvalid("generator", "must have k*n entries below p")
	}
	for _, v := range generator {
		if v >= field.p {
			return weightInvalid("generator", "must have k*n entries below p")
		}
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
// Errors: InvalidInputError for q<2, n>64, j>n, then x>n; OverflowError
// when any term or ascending partial sum exceeds signed 128 bits.
func Krawtchouk(q, n, j, x uint32) (*big.Int, error) {
	if q < 2 {
		return nil, weightInvalid("q", "must be at least 2")
	}
	if n > 64 {
		return nil, weightInvalid("n", "must be at most 64")
	}
	if j > n {
		return nil, weightInvalid("j", "must be at most n")
	}
	if x > n {
		return nil, weightInvalid("x", "must be at most n")
	}
	sum := new(big.Int)
	start := uint32(0)
	if j > n-x {
		start = j - (n - x)
	}
	for s := start; s <= min(j, x); s++ {
		term := new(big.Int).Exp(new(big.Int).SetUint64(uint64(q-1)), big.NewInt(int64(j-s)), nil)
		if !weightFits(term) {
			return nil, weightOverflow()
		}
		term.Mul(term, new(big.Int).Binomial(int64(x), int64(s)))
		if !weightFits(term) {
			return nil, weightOverflow()
		}
		term.Mul(term, new(big.Int).Binomial(int64(n-x), int64(j-s)))
		if !weightFits(term) {
			return nil, weightOverflow()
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
// Errors: InvalidInputError for q, n, then a with wrong length, size, or nonintegral
// or negative transformed counts; BufferTooSmallError for out; OverflowError for
// signed-128 intermediates or counts above uint64. Output entries beyond n clear.
func Macwilliams(q uint32, n int, k uint32, a []uint64, out []uint64) error {
	if q < 2 {
		return weightInvalid("q", "must be at least 2")
	}
	if n < 0 || n > 64 {
		return weightInvalid("n", "must be at most 64")
	}
	bad := func() error { return weightInvalid("a", "must be a distribution of size q^k") }
	if len(a) != n+1 || k >= 128 {
		return bad()
	}
	size := new(big.Int).Exp(new(big.Int).SetUint64(uint64(q)), big.NewInt(int64(k)), nil)
	if size.BitLen() > 128 {
		return bad()
	}
	total := new(big.Int)
	for _, v := range a {
		total.Add(total, new(big.Int).SetUint64(v))
	}
	if total.Cmp(size) != 0 {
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
