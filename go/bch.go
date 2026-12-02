package finitefieldscodes

import "math/bits"

func bchMul(a, b, prim, m uint32) uint32 {
	var result uint32
	for b != 0 {
		if b&1 != 0 {
			result ^= a
		}
		b >>= 1
		a <<= 1
		if a&(1<<m) != 0 {
			a ^= prim
		}
	}
	return result
}

func carrylessMul(a, b uint64) uint64 {
	var result uint64
	for b != 0 {
		if b&1 != 0 {
			result ^= a
		}
		a <<= 1
		b >>= 1
	}
	return result
}

func bchGenerator(n, prim, m, t uint32) uint64 {
	used, g := uint64(0), uint64(1)
	for e := uint32(1); e <= 2*t; e++ {
		if used&(uint64(1)<<e) != 0 {
			continue
		}
		beta := uint32(1)
		for i := uint32(0); i < e; i++ {
			beta = bchMul(beta, 2, prim, m)
		}
		var coefficients [7]uint32
		coefficients[0] = 1
		degree, j := 0, e
		for {
			used |= uint64(1) << j
			previous := uint32(0)
			for i, old := range coefficients[:degree+2] {
				coefficients[i] = bchMul(old, beta, prim, m) ^ previous
				previous = old
			}
			degree++
			j = (2 * j) % n
			beta = bchMul(beta, beta, prim, m)
			if j == e {
				break
			}
		}
		var minimal uint64
		for i, c := range coefficients {
			minimal |= uint64(c) << uint(i)
		}
		g = carrylessMul(g, minimal)
	}
	return g
}

func checkBch(m, prim, t uint32) (uint32, uint64, error) {
	if m < 2 || m > 6 {
		return 0, 0, &InvalidInputError{Name: "m", Reason: "must be in 2..=6"}
	}
	n := uint32(1)<<m - 1
	if prim>>m != 1 {
		return 0, 0, &InvalidInputError{Name: "prim", Reason: "must have degree m"}
	}
	power := uint32(1)
	for order := uint32(1); order <= n; order++ {
		power = bchMul(power, 2, prim, m)
		if (power == 1 && order != n) || (order == n && power != 1) {
			return 0, 0, &InvalidInputError{Name: "prim", Reason: "x must have order 2^m - 1"}
		}
	}
	if t == 0 || t > (n-1)/2 {
		return 0, 0, &InvalidInputError{Name: "t", Reason: "must be positive with generator degree below n"}
	}
	g := bchGenerator(n, prim, m, t)
	if narrow(uint64(max(0, bits.Len64(g)-1))) >= n {
		return 0, 0, &InvalidInputError{Name: "t", Reason: "generator degree must be below n"}
	}
	return n, g, nil
}

// BchGenerator returns the product of distinct minimal polynomials of alpha^1..alpha^(2t), as coefficient bits.
// Errors: InvalidInputError for m, prim, then t; m must be 2..6, prim primitive, and 0<deg(g)<2^m-1.
func BchGenerator(m, prim, t uint32) (uint64, error) { _, g, e := checkBch(m, prim, t); return g, e }

// BchDimension returns k=2^m-1-deg(g), in message bits; errors: InvalidInputError for m, prim, then t.
func BchDimension(m, prim, t uint32) (uint32, error) {
	n, g, e := checkBch(m, prim, t)
	if e != nil {
		return 0, e
	}
	return n - narrow(uint64(max(0, bits.Len64(g)-1))), nil
}

// BchEncode returns (message<<deg(g)) XOR its remainder mod g, in coordinate bits.
// Errors: InvalidInputError for m, prim, t, then message (must be below 2^k).
func BchEncode(m, prim, t uint32, message uint64) (uint64, error) {
	n, g, e := checkBch(m, prim, t)
	if e != nil {
		return 0, e
	}
	degree := narrow(uint64(max(0, bits.Len64(g)-1)))
	if message >= uint64(1)<<(n-degree) {
		return 0, &InvalidInputError{Name: "message", Reason: "must be below 2^k"}
	}
	shifted := message << degree
	return shifted ^ binaryRem(shifted, g), nil
}

// BchSyndromes writes word(alpha^j), j=1..2t, in GF(2^m), clearing the unused tail.
// Errors: InvalidInputError for m/prim/t/word (word<2^n), then BufferTooSmallError for out.
func BchSyndromes(m, prim, t uint32, word uint64, out []uint32) error {
	n, _, e := checkBch(m, prim, t)
	if e != nil {
		return e
	}
	if word >= uint64(1)<<n {
		return &InvalidInputError{Name: "word", Reason: "must be below 2^n"}
	}
	count := int(2 * t)
	if e = checkRoom("out", out, count); e != nil {
		return e
	}
	clear(out)
	beta := uint32(1)
	for j := 0; j < count; j++ {
		beta = bchMul(beta, 2, prim, m)
		for i := int(n) - 1; i >= 0; i-- {
			out[j] = bchMul(out[j], beta, prim, m) ^ uint32(word>>uint(i)&1)
		}
	}
	return nil
}

func binaryRem(a, b uint64) uint64 {
	for a != 0 && bits.Len64(a) >= bits.Len64(b) {
		a ^= b << uint(bits.Len64(a)-bits.Len64(b))
	}
	return a
}

// QrGenerators returns the two degree-(n-1)/2 binary quadratic-residue generator masks, in increasing order.
// Errors: InvalidInputError for nonprime n outside 7..63 or n mod 8 not 1/7; NoValueError if two generators are absent.
func QrGenerators(n uint32) (uint64, uint64, error) {
	if n < 7 || n > 63 || (n%8 != 1 && n%8 != 7) || !IsPrime(n) {
		return 0, 0, &InvalidInputError{Name: "n", Reason: "must be prime in 7..=63 and congruent to 1 or 7 modulo 8"}
	}
	modulus := uint64(1)<<n | 1
	var squares uint64
	for r := uint32(1); r < n; r++ {
		squares |= uint64(1) << (r * r % n)
	}
	nonsquares := ((uint64(1) << n) - 2) ^ squares
	first, second, count := uint64(0), uint64(0), 0
	for _, e := range []uint64{squares, squares ^ 1, nonsquares, nonsquares ^ 1} {
		a, b := modulus, e
		for b != 0 {
			a, b = b, binaryRem(a, b)
		}
		if narrow(uint64(max(0, bits.Len64(a)-1))) == (n-1)/2 {
			first, second = second, a
			count++
		}
	}
	if count != 2 {
		return 0, 0, &NoValueError{Reason: "expected two QR generators"}
	}
	return min(first, second), max(first, second), nil
}

// CyclicEncode returns (message<<deg(g)) XOR its remainder mod g, in coordinate bits.
// Errors: InvalidInputError for n outside 2..63, g not a degree-1..n-1 divisor of x^n+1, then message>=2^(n-deg(g)).
func CyclicEncode(n uint32, g, message uint64) (uint64, error) {
	if n < 2 || n > 63 {
		return 0, &InvalidInputError{Name: "n", Reason: "must be in 2..=63"}
	}
	degree := narrow(uint64(max(0, bits.Len64(g)-1)))
	if g < 2 || degree >= n || binaryRem(uint64(1)<<n|1, g) != 0 {
		return 0, &InvalidInputError{Name: "g", Reason: "must have degree in 1..n and divide x^n + 1"}
	}
	if message >= uint64(1)<<(n-degree) {
		return 0, &InvalidInputError{Name: "message", Reason: "must be below 2^k"}
	}
	shifted := message << degree
	return shifted ^ binaryRem(shifted, g), nil
}
