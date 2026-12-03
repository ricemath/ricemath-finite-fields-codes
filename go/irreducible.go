package finitefieldscodes

import (
	"math/big"
	"math/bits"
	"slices"
)

var (
	polyX   = []uint32{0, 1}
	polyOne = []uint32{1}
)

func checkedMonic(field Fp, f []uint32) ([]uint32, error) {
	if e := polyCheck(field, "F", f); e != nil {
		return nil, e
	}
	f = trimPoly(f)
	if len(f) < 2 {
		return nil, &InvalidInputError{Name: "f", Reason: "degree must be at least 1"}
	}
	return polyCalc(field, "monic", 0, [3][]uint32{f}), nil
}

func rabin(field Fp, f []uint32) bool {
	n := len(f) - 1
	var primes [maxPrimeFactors]uint64
	count := distinctPrimeFactors(uint64(n), &primes)
	x := polyPow(field, polyX, 1, f)
	h := x
	for k := 1; k <= n; k++ {
		h = polyPow(field, h, uint64(field.p), f)
		for _, q := range primes[:count] {
			if k != n/int(q) {
				continue
			}
			g := polyCalc(field, "gcd", 0, [3][]uint32{polyCalc(field, "sub", 0, [3][]uint32{h, x}), f})
			if !slices.Equal(g, polyOne) {
				return false
			}
		}
	}
	return slices.Equal(h, x)
}

func overflowError() error {
	return &OverflowError{Reason: "p^m - 1 exceeds u64"}
}

func groupSize(field Fp, m int) (uint64, error) {
	power := new(big.Int).Exp(big.NewInt(int64(field.p)), big.NewInt(int64(m)), nil)
	power.Sub(power, big.NewInt(1))
	if !power.IsUint64() {
		return 0, overflowError()
	}
	return power.Uint64(), nil
}

func orderOf(field Fp, f []uint32, e uint64) uint64 {
	var primes [maxPrimeFactors]uint64
	count := distinctPrimeFactors(e, &primes)
	for _, q := range primes[:count] {
		for e%q == 0 && slices.Equal(polyPow(field, polyX, e/q, f), polyOne) {
			e /= q
		}
	}
	return e
}

// IsIrreducible reports whether f is irreducible over field by Rabin's test: with n = deg f and
// h_k = x^(p^k) mod f, f is irreducible when h_n = x and gcd(h_(n/q) - x, f) = 1 for each prime q | n.
// Scaling and trailing zeros do not matter; the unit is a polynomial, lowest degree first.
// Errors: InvalidInputError "f" for a coefficient at least p, degree above MaxDegree or below 1.
func IsIrreducible(field Fp, f []uint32) (bool, error) {
	monic, err := checkedMonic(field, f)
	if err != nil {
		return false, err
	}
	return rabin(field, monic), nil
}

// OrderOfX returns the least e > 0 with x^e = 1 mod f, starting from p^m - 1 and dividing out
// each prime q while x^(e/q) = 1; the unit is a power of x.
// Errors: InvalidInputError "f" as IsIrreducible, or reducible, or zero constant coefficient;
// OverflowError when p^m - 1 exceeds the uint64 range.
func OrderOfX(field Fp, f []uint32) (uint64, error) {
	monic, err := checkedMonic(field, f)
	if err != nil {
		return 0, err
	}
	if monic[0] == 0 || !rabin(field, monic) {
		return 0, &InvalidInputError{Name: "f", Reason: "must be irreducible with nonzero constant coefficient"}
	}
	size, err := groupSize(field, len(monic)-1)
	if err != nil {
		return 0, err
	}
	return orderOf(field, monic, size), nil
}

// IsPrimitive reports whether f is irreducible and x has order p^m - 1 modulo f, with m = deg f;
// a zero constant coefficient or a reducible f gives false; the unit is a polynomial.
// Errors: InvalidInputError "f" as IsIrreducible; OverflowError when p^m - 1 exceeds the uint64 range.
func IsPrimitive(field Fp, f []uint32) (bool, error) {
	monic, err := checkedMonic(field, f)
	if err != nil {
		return false, err
	}
	if monic[0] == 0 || !rabin(field, monic) {
		return false, nil
	}
	size, err := groupSize(field, len(monic)-1)
	if err != nil {
		return false, err
	}
	return orderOf(field, monic, size) == size, nil
}

// nextCandidate steps the lower coefficients of f in base height+1 and reports false after the last.
func nextCandidate(f []uint32, m int, height uint32) bool {
	i := 0
	for i < m && f[i] == height {
		f[i] = 0
		i++
	}
	if i == m {
		return false
	}
	f[i]++
	return true
}

func searchPass(field Fp, f []uint32, m int, height uint32, size uint64) bool {
	primitive := size != 0
	if !slices.Contains(f[:m], height) || (primitive && f[0] == 0) || !rabin(field, f) {
		return false
	}
	return !primitive || orderOf(field, f, size) == size
}

func search(field Fp, m int, out []uint32, primitive bool) (int, error) {
	if m < 1 || m > MaxDegree {
		return 0, &InvalidInputError{Name: "m", Reason: "must be in 1..=MAX_DEGREE"}
	}
	if e := checkRoom("out", out, m+1); e != nil {
		return 0, e
	}
	var size uint64
	if primitive {
		var err error
		if size, err = groupSize(field, m); err != nil {
			return 0, err
		}
	}
	for height := range field.p {
		f := make([]uint32, m+1)
		f[m] = 1
		for ok := true; ok; ok = nextCandidate(f, m, height) {
			if searchPass(field, f, m, height, size) {
				return writePoly("out", f, out)
			}
		}
	}
	return 0, &NoValueError{Reason: "no polynomial passed the search"}
}

// FirstIrreducible writes the first monic irreducible x^m + sum c_i x^i of degree m to out, ordered
// by height max c_i, then by the integer sum c_i p^i; it returns m+1 and clears out[m+1:]; the unit
// is a polynomial, lowest degree first. Degree one gives x.
// Errors: InvalidInputError "m" outside 1..=MaxDegree; BufferTooSmallError "out" below m+1 entries;
// NoValueError when no candidate passes.
func FirstIrreducible(field Fp, m int, out []uint32) (int, error) {
	return search(field, m, out, false)
}

// FirstPrimitive writes the first monic primitive polynomial of degree m in the order of
// FirstIrreducible; it returns m+1 and clears out[m+1:]; the unit is a polynomial.
// Errors: those of FirstIrreducible, and OverflowError when p^m - 1 exceeds the uint64 range,
// checked before the search.
func FirstPrimitive(field Fp, m int, out []uint32) (int, error) {
	return search(field, m, out, true)
}

func fits128(z *big.Int) bool { return z.Sign() >= 0 && z.BitLen() <= 128 }

func mobiusSign(d uint64, primes []uint64) int {
	sign := 1
	for _, q := range primes {
		if d%q != 0 {
			continue
		}
		if d%(q*q) == 0 {
			return 0
		}
		sign = -sign
	}
	return sign
}

// CountIrreducible returns the number of monic irreducible polynomials of degree m by Gauss's
// formula, (sum over d | m of mu(d) p^(m/d)) / m; the unit is a polynomial count. Degree one
// includes x. Powers and sums keep the Rust u128 limits.
// Errors: InvalidInputError "m" outside 1..=MaxDegree; OverflowError when p^m or a sum exceeds 2^128-1.
func CountIrreducible(field Fp, m int) (*big.Int, error) {
	if m < 1 || m > MaxDegree {
		return nil, &InvalidInputError{Name: "m", Reason: "must be in 1..=MAX_DEGREE"}
	}
	var primes [maxPrimeFactors]uint64
	count := distinctPrimeFactors(uint64(m), &primes)
	sums := [2]*big.Int{new(big.Int), new(big.Int)}
	for d := 1; d <= m; d++ {
		sign := mobiusSign(uint64(d), primes[:count])
		if m%d != 0 || sign == 0 {
			continue
		}
		term := new(big.Int).Exp(big.NewInt(int64(field.p)), big.NewInt(int64(m/d)), nil)
		side := sums[(1-sign)/2]
		if side.Add(side, term); !fits128(term) || !fits128(side) {
			return nil, &OverflowError{Reason: "polynomial count arithmetic exceeds u128"}
		}
	}
	diff := new(big.Int).Sub(sums[0], sums[1])
	return diff.Quo(diff, big.NewInt(int64(m))), nil
}

// CountPrimitive returns phi(p^m - 1) / m, the number of monic primitive polynomials of degree m;
// the unit is a polynomial count and p^m - 1 must fit uint64.
// Errors: InvalidInputError "m" outside 1..=MaxDegree; OverflowError when p^m - 1 exceeds uint64.
func CountPrimitive(field Fp, m int) (uint64, error) {
	if m < 1 || m > MaxDegree {
		return 0, &InvalidInputError{Name: "m", Reason: "must be in 1..=MAX_DEGREE"}
	}
	phi, err := groupSize(field, m)
	if err != nil {
		return 0, err
	}
	var primes [maxPrimeFactors]uint64
	count := distinctPrimeFactors(phi, &primes)
	for _, q := range primes[:count] {
		hi, lo := bits.Mul64(phi/q, q-1)
		if hi != 0 {
			return 0, overflowError()
		}
		phi = lo
	}
	return phi / uint64(m), nil
}
