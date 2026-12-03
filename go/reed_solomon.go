package finitefieldscodes

func checkRs(f Fp, n, k int, alpha uint32) error {
	if n < 2 || n > MaxDegree {
		return &InvalidInputError{Name: "n", Reason: "must be in 2..=64"}
	}
	if k < 1 || k >= n {
		return &InvalidInputError{Name: "k", Reason: "must be in 1..n"}
	}
	if alpha%f.p == 0 {
		return &InvalidInputError{Name: "alpha", Reason: "must not be 0 mod p"}
	}
	order, e := f.Order(alpha)
	if e != nil {
		return e
	}
	if order != uint64(n) {
		return &InvalidInputError{Name: "alpha", Reason: "must have multiplicative order exactly n"}
	}
	return nil
}

func rsSymbols(f Fp, name string, s []uint32, n int) error {
	if len(s) != n {
		return &InvalidInputError{Name: name, Reason: "wrong number of symbols"}
	}
	for _, v := range s {
		if v >= f.p {
			return &InvalidInputError{Name: name, Reason: "symbol not below p"}
		}
	}
	return nil
}

func rsGenerator(f Fp, n, k int, alpha uint32) []uint32 {
	g := []uint32{1}
	for i := 1; i <= n-k; i++ {
		g = polyMul(f, g, []uint32{f.Neg(f.Pow(alpha, uint64(i))), 1})
	}
	return g
}

func rsEval(f Fp, p []uint32, x uint32) uint32 {
	var value uint32
	for i := len(p) - 1; i >= 0; i-- {
		value = f.Add(f.Mul(value, x), p[i])
	}
	return value
}

// RsGenerator writes g(x)=product_{i=1}^{n-k}(x-alpha^i), lowest degree first, zeroing the tail.
// Returns coefficient count; units are GF(p) elements. Errors: InvalidInputError for n/k/alpha, then BufferTooSmallError for out.
func RsGenerator(field Fp, n, k int, alpha uint32, out []uint32) (int, error) {
	if e := checkRs(field, n, k, alpha); e != nil {
		return 0, e
	}
	if e := checkRoom("out", out, n-k+1); e != nil {
		return 0, e
	}
	return writePoly("out", rsGenerator(field, n, k, alpha), out)
}

// RsEncode writes x^(n-k)*message minus its remainder modulo g, zeroing the tail; units are GF(p) symbols.
// Errors: InvalidInputError for n/k/alpha/message, then BufferTooSmallError for out.
func RsEncode(field Fp, n, k int, alpha uint32, message, out []uint32) error {
	if e := checkRs(field, n, k, alpha); e != nil {
		return e
	}
	if e := rsSymbols(field, "message", message, k); e != nil {
		return e
	}
	if e := checkRoom("out", out, n); e != nil {
		return e
	}
	shifted := make([]uint32, n)
	copy(shifted[n-k:], message)
	_, rem := polyDiv(field, trimPoly(shifted), rsGenerator(field, n, k, alpha))
	for i, v := range rem {
		shifted[i] = field.Sub(shifted[i], v)
	}
	copy(out, shifted)
	clear(out[n:])
	return nil
}

// RsSyndromes writes word(alpha^j), j=1..n-k, zeroing the tail; units are GF(p) elements.
// Errors: InvalidInputError for n/k/alpha/word, then BufferTooSmallError for out.
func RsSyndromes(field Fp, n, k int, alpha uint32, word, out []uint32) error {
	if e := checkRs(field, n, k, alpha); e != nil {
		return e
	}
	if e := rsSymbols(field, "word", word, n); e != nil {
		return e
	}
	if e := checkRoom("out", out, n-k); e != nil {
		return e
	}
	clear(out)
	for j := 1; j <= n-k; j++ {
		out[j-1] = rsEval(field, word, field.Pow(alpha, uint64(j)))
	}
	return nil
}
