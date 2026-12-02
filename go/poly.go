package finitefieldscodes

import "math/bits"

// Degree returns the last nonzero coefficient index, or -1 for zero; unitless, no errors or size limit.
func Degree(a []uint32) int {
	for i := len(a) - 1; i >= 0; i-- {
		if a[i] != 0 {
			return i
		}
	}
	return -1
}
func trimPoly(a []uint32) []uint32 { return a[:Degree(a)+1] }

// polyCheck validates arguments in signature order; uppercase names require a nonzero polynomial.
func polyCheck(f Fp, names string, args ...[]uint32) error {
	for i := range args {
		a := args[i]
		name := string(names[i] | 32)
		for _, c := range a {
			if c >= f.p {
				return &InvalidInputError{Name: name, Reason: "each coefficient must be below p"}
			}
		}
		d := Degree(a)
		if d > MaxDegree {
			return &InvalidInputError{Name: name, Reason: "degree above MAX_DEGREE"}
		}
		if names[i] < 'a' && d < 0 {
			return &InvalidInputError{Name: name, Reason: "is the zero polynomial"}
		}
	}
	return nil
}

func writePoly(name string, a, out []uint32) (int, error) {
	if e := checkRoom(name, out, len(a)); e != nil {
		return 0, e
	}
	copy(out, a)
	clear(out[len(a):])
	return len(a), nil
}

func polyRun(f Fp, out []uint32, names string, fn func(Fp, ...[]uint32) []uint32, args ...[]uint32) (int, error) {
	if e := polyCheck(f, names, args...); e != nil {
		return 0, e
	}
	for i := range args {
		args[i] = trimPoly(args[i])
	}
	return writePoly("out", fn(f, args...), out)
}

func polySum(f Fp, a, b []uint32, subtract bool) []uint32 {
	out := make([]uint32, max(len(a), len(b)))
	copy(out, a)
	for i, c := range b {
		if subtract {
			out[i] = f.Sub(out[i], c)
		} else {
			out[i] = f.Add(out[i], c)
		}
	}
	return trimPoly(out)
}

func polyScale(f Fp, a []uint32, c uint32) []uint32 {
	out := make([]uint32, len(a))
	for i, v := range a {
		out[i] = f.Mul(v, c)
	}
	return trimPoly(out)
}

func polyMul(f Fp, args ...[]uint32) []uint32 {
	a, b := args[0], args[1]
	if len(a) == 0 || len(b) == 0 {
		return nil
	}
	out := make([]uint32, len(a)+len(b)-1)
	for k := len(out) - 1; k >= 0; k-- {
		var acc uint64
		for i := max(0, k-len(b)+1); i <= min(k, len(a)-1); i++ {
			acc = (acc + uint64(a[i])*uint64(b[k-i])) % uint64(f.p)
		}
		out[k] = f.Reduce(acc)
	}
	return trimPoly(out)
}

func polyDiv(f Fp, a, b []uint32) ([]uint32, []uint32) {
	r := append([]uint32(nil), a...)
	q := make([]uint32, max(0, len(a)-len(b)+1))
	inv := f.Pow(b[len(b)-1], uint64(f.p)-2)
	for len(r) >= len(b) {
		shift := len(r) - len(b)
		t := f.Mul(r[len(r)-1], inv)
		q[shift] = t
		for j, c := range b {
			r[shift+j] = f.Sub(r[shift+j], f.Mul(t, c))
		}
		r = trimPoly(r)
	}
	return trimPoly(q), r
}

func polyGcd(f Fp, args ...[]uint32) []uint32 {
	a, b := args[0], args[1]
	for len(b) != 0 {
		_, r := polyDiv(f, a, b)
		a, b = b, r
	}
	if len(a) == 0 {
		return nil
	}
	return polyScale(f, a, f.Pow(a[len(a)-1], uint64(f.p)-2))
}

// Add writes a+b in GF(p); returns coefficient count; errors: InvalidInputError for a/b, BufferTooSmallError for out.
func Add(f Fp, a, b, out []uint32) (int, error) {
	return polyRun(f, out, "ab", func(f Fp, v ...[]uint32) []uint32 { return polySum(f, v[0], v[1], false) }, a, b)
}

// Sub writes a-b in GF(p); returns coefficient count; errors: InvalidInputError for a/b, BufferTooSmallError for out.
func Sub(f Fp, a, b, out []uint32) (int, error) {
	return polyRun(f, out, "ab", func(f Fp, v ...[]uint32) []uint32 { return polySum(f, v[0], v[1], true) }, a, b)
}

// Mul writes a*b in GF(p); returns coefficient count; errors: InvalidInputError for a/b, BufferTooSmallError for out.
func Mul(f Fp, a, b, out []uint32) (int, error) { return polyRun(f, out, "ab", polyMul, a, b) }

// Gcd writes monic gcd(a,b) in GF(p), including gcd(0,0)=0; errors: InvalidInputError for a/b, BufferTooSmallError for out.
func Gcd(f Fp, a, b, out []uint32) (int, error) { return polyRun(f, out, "ab", polyGcd, a, b) }

// Rem writes a mod b in GF(p); returns coefficient count; errors: InvalidInputError for a/b (zero b), BufferTooSmallError for out.
func Rem(f Fp, a, b, out []uint32) (int, error) {
	return polyRun(f, out, "aB", func(f Fp, v ...[]uint32) []uint32 { _, r := polyDiv(f, v[0], v[1]); return r }, a, b)
}

// Scale writes c*a in GF(p), reducing c; returns coefficient count; errors: InvalidInputError for a, BufferTooSmallError for out.
func Scale(f Fp, a []uint32, c uint32, out []uint32) (int, error) {
	return polyRun(f, out, "a", func(f Fp, v ...[]uint32) []uint32 { return polyScale(f, v[0], f.Reduce(uint64(c))) }, a)
}

// Monic writes a/lead(a) in GF(p); returns coefficient count; errors: InvalidInputError for invalid/zero a, BufferTooSmallError for out.
func Monic(f Fp, a, out []uint32) (int, error) {
	return polyRun(f, out, "A", func(f Fp, v ...[]uint32) []uint32 { return polyScale(f, v[0], f.Pow(v[0][len(v[0])-1], uint64(f.p)-2)) }, a)
}

// DivRem writes a=q*b+r in GF(p), deg(r)<deg(b), returning coefficient counts.
// Errors: InvalidInputError for a/b (zero b), BufferTooSmallError for q/r; q is written before checking r.
func DivRem(f Fp, a, b, q, r []uint32) (int, int, error) {
	v := [][]uint32{a, b}
	if e := polyCheck(f, "aB", v...); e != nil {
		return 0, 0, e
	}
	qb, rb := polyDiv(f, trimPoly(v[0]), trimPoly(v[1]))
	nq, e := writePoly("q", qb, q)
	if e != nil {
		return 0, 0, e
	}
	nr, e := writePoly("r", rb, r)
	if e != nil {
		return 0, 0, e
	}
	return nq, nr, nil
}

// Eval returns a(x) in GF(p), reducing x; errors: InvalidInputError for a.
func Eval(f Fp, a []uint32, x uint32) (uint32, error) {
	v := [][]uint32{a}
	if e := polyCheck(f, "a", v...); e != nil {
		return 0, e
	}
	x = f.Reduce(uint64(x))
	var acc uint32
	for i := len(v[0]) - 1; i >= 0; i-- {
		acc = f.Add(f.Mul(acc, x), v[0][i])
	}
	return acc, nil
}

// Derivative writes sum i*a_i*x^(i-1) in GF(p); returns coefficient count; errors: InvalidInputError for a, BufferTooSmallError for out.
func Derivative(f Fp, a, out []uint32) (int, error) { return polyRun(f, out, "a", polyDerivative, a) }

func polyDerivative(f Fp, v ...[]uint32) []uint32 {
	a := v[0]
	r := make([]uint32, max(0, len(a)-1))
	for i := len(a) - 1; i > 0; i-- {
		r[i-1] = f.Mul(f.Reduce(uint64(i)), a[i])
	}
	return trimPoly(r)
}

func polyMulMod(f Fp, v ...[]uint32) []uint32 {
	_, r := polyDiv(f, polyMul(f, v[0], v[1]), v[2])
	return r
}

// MulMod writes a*b mod m in GF(p); returns coefficient count; errors: InvalidInputError for a/b/m (zero m), BufferTooSmallError for out.
func MulMod(f Fp, a, b, m, out []uint32) (int, error) {
	return polyRun(f, out, "abM", polyMulMod, a, b, m)
}

// PowMod writes a^e mod m in GF(p), a^0=1 mod m; exponent unitless; errors: InvalidInputError for a/m (zero m), BufferTooSmallError for out.
func PowMod(f Fp, a []uint32, e uint64, m, out []uint32) (int, error) {
	return polyRun(f, out, "aM", func(f Fp, v ...[]uint32) []uint32 { return polyPow(f, v[0], e, v[1]) }, a, m)
}

func polyPow(f Fp, a []uint32, e uint64, m []uint32) []uint32 {
	_, base := polyDiv(f, a, m)
	_, acc := polyDiv(f, []uint32{1}, m)
	for bit := bits.Len64(e) - 1; bit >= 0; bit-- {
		acc = polyMulMod(f, acc, acc, m)
		if e>>uint(bit)&1 != 0 {
			acc = polyMulMod(f, acc, base, m)
		}
	}
	return acc
}
