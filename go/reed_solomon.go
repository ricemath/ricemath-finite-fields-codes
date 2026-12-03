package finitefieldscodes

import "slices"

func rsCheck(f Fp, n, k int, a uint32, name string, s []uint32, count int, out []uint32, need int) error {
	for _, c := range []struct {
		bad  bool
		name string
	}{{n < 2 || n > MaxDegree, "n"}, {k < 1 || k >= n, "k"}} {
		if c.bad {
			return &InvalidInputError{Name: c.name, Reason: "invalid RS parameters"}
		}
	}
	if order, e := f.Order(a); e != nil || order != uint64(max(n, 0)) {
		return &InvalidInputError{Name: "alpha", Reason: "must have multiplicative order exactly n"}
	}
	if name != "" && (len(s) != count || slices.ContainsFunc(s, func(v uint32) bool { return v >= f.p })) {
		return &InvalidInputError{Name: name, Reason: "wrong symbol count or symbol not below p"}
	}
	return checkRoom("out", out, need)
}

func rsGenerator(f Fp, n, k int, alpha uint32) []uint32 {
	g := []uint32{1}
	for i := 1; i <= n-k; i++ {
		g = polyMul(f, g, []uint32{f.Neg(f.Pow(alpha, uint64(i))), 1})
	}
	return g
}

// rsEval uses the shared Horner evaluator on already checked coefficients.
func rsEval(f Fp, p []uint32, x uint32) uint32 { v, _ := Eval(f, p, x); return v }

// RsGenerator writes g(x)=product_{i=1}^{n-k}(x-alpha^i), lowest degree first, zeroing the tail; returns coefficient count; units are GF(p) elements. Errors: InvalidInputError for n/k/alpha, then BufferTooSmallError for out.
func RsGenerator(field Fp, n, k int, alpha uint32, out []uint32) (int, error) {
	if e := rsCheck(field, n, k, alpha, "", nil, 0, out, n-k+1); e != nil {
		return 0, e
	}
	return writePoly("out", rsGenerator(field, n, k, alpha), out)
}

// RsEncode writes x^(n-k)*message minus its remainder modulo g, zeroing the tail; units are GF(p) symbols. Errors: InvalidInputError for n/k/alpha/message, then BufferTooSmallError for out.
func RsEncode(field Fp, n, k int, alpha uint32, message, out []uint32) error {
	if e := rsCheck(field, n, k, alpha, "message", message, k, out, n); e != nil {
		return e
	}
	shifted := make([]uint32, n)
	copy(shifted[n-k:], message)
	_, rem := polyDiv(field, trimPoly(shifted), rsGenerator(field, n, k, alpha))
	clear(out)
	copy(out, polyCalc(field, "sub", 0, [3][]uint32{shifted, rem}))
	return nil
}

// RsSyndromes writes word(alpha^j), j=1..n-k, zeroing the tail; units are GF(p) elements. Errors: InvalidInputError for n/k/alpha/word, then BufferTooSmallError for out.
func RsSyndromes(field Fp, n, k int, alpha uint32, word, out []uint32) error {
	if e := rsCheck(field, n, k, alpha, "word", word, n, out, n-k); e != nil {
		return e
	}
	clear(out)
	for j := 1; j <= n-k; j++ {
		out[j-1] = rsEval(field, word, field.Pow(alpha, uint64(j)))
	}
	return nil
}
