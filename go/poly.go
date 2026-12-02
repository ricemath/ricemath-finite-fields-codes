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
func checkPoly(name string, f Fp, a []uint32, nonzero bool) ([]uint32, error) {
	for _, c := range a {
		if c >= f.p {
			return nil, &InvalidInputError{Name: name, Reason: "each coefficient must be below p"}
		}
	}
	d := Degree(a)
	if d > MaxDegree {
		return nil, &InvalidInputError{Name: name, Reason: "degree above MAX_DEGREE"}
	}
	if nonzero && d < 0 {
		return nil, &InvalidInputError{Name: name, Reason: "is the zero polynomial"}
	}
	return a[:d+1], nil
}

func writePoly(name string, a, out []uint32) (int, error) {
	if e := checkRoom(name, out, len(a)); e != nil {
		return 0, e
	}
	copy(out, a)
	clear(out[len(a):])
	return len(a), nil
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

func polyMul(f Fp, a, b []uint32) []uint32 {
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

func polyGcd(f Fp, a, b []uint32) []uint32 {
	for len(b) != 0 {
		_, r := polyDiv(f, a, b)
		a, b = b, r
	}
	if len(a) == 0 {
		return nil
	}
	return polyScale(f, a, f.Pow(a[len(a)-1], uint64(f.p)-2))
}

func binaryPoly(f Fp, a, b, out []uint32, op string) (int, error) {
	a, e := checkPoly("a", f, a, false)
	if e != nil {
		return 0, e
	}
	b, e = checkPoly("b", f, b, op == "rem")
	if e != nil {
		return 0, e
	}
	var r []uint32
	switch op {
	case "add":
		r = polySum(f, a, b, false)
	case "sub":
		r = polySum(f, a, b, true)
	case "mul":
		r = polyMul(f, a, b)
	case "gcd":
		r = polyGcd(f, a, b)
	case "rem":
		_, r = polyDiv(f, a, b)
	}
	return writePoly("out", r, out)
}

// Add writes a+b, coefficients in GF(p), and returns its length; errors: InvalidInputError for a/b, BufferTooSmallError for out.
func Add(field Fp, a, b, out []uint32) (int, error) { return binaryPoly(field, a, b, out, "add") }

// Sub writes a-b, coefficients in GF(p), and returns its length; errors: InvalidInputError for a/b, BufferTooSmallError for out.
func Sub(field Fp, a, b, out []uint32) (int, error) { return binaryPoly(field, a, b, out, "sub") }

// Mul writes a*b, coefficients in GF(p), and returns its length; errors: InvalidInputError for a/b, BufferTooSmallError for out.
func Mul(field Fp, a, b, out []uint32) (int, error) { return binaryPoly(field, a, b, out, "mul") }

// Gcd writes the monic gcd(a,b), zero for gcd(0,0), in GF(p); errors: InvalidInputError for a/b, BufferTooSmallError for out.
func Gcd(field Fp, a, b, out []uint32) (int, error) { return binaryPoly(field, a, b, out, "gcd") }

// Rem writes a mod b in GF(p); errors: InvalidInputError for a/b (including zero b), BufferTooSmallError for out.
func Rem(field Fp, a, b, out []uint32) (int, error) { return binaryPoly(field, a, b, out, "rem") }

// Scale writes c*a in GF(p), reducing c modulo p; errors: InvalidInputError for a, BufferTooSmallError for out.
func Scale(field Fp, a []uint32, c uint32, out []uint32) (int, error) {
	a, e := checkPoly("a", field, a, false)
	if e != nil {
		return 0, e
	}
	return writePoly("out", polyScale(field, a, field.Reduce(uint64(c))), out)
}

// Monic writes a/lead(a) in GF(p); errors: InvalidInputError for invalid or zero a, BufferTooSmallError for out.
func Monic(field Fp, a, out []uint32) (int, error) {
	a, e := checkPoly("a", field, a, true)
	if e != nil {
		return 0, e
	}
	return writePoly("out", polyScale(field, a, field.Pow(a[len(a)-1], uint64(field.p)-2)), out)
}

// DivRem writes q,r with a=q*b+r and deg(r)<deg(b), in GF(p), returning both lengths.
// Errors: InvalidInputError for a/b (including zero b), then BufferTooSmallError for q/r; q is written before checking r.
func DivRem(field Fp, a, b, q, r []uint32) (int, int, error) {
	a, e := checkPoly("a", field, a, false)
	if e != nil {
		return 0, 0, e
	}
	b, e = checkPoly("b", field, b, true)
	if e != nil {
		return 0, 0, e
	}
	qb, rb := polyDiv(field, a, b)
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

// Eval returns a(x) in GF(p), reducing x modulo p; errors: InvalidInputError for a.
func Eval(field Fp, a []uint32, x uint32) (uint32, error) {
	a, e := checkPoly("a", field, a, false)
	if e != nil {
		return 0, e
	}
	x = field.Reduce(uint64(x))
	var acc uint32
	for i := len(a) - 1; i >= 0; i-- {
		acc = field.Add(field.Mul(acc, x), a[i])
	}
	return acc, nil
}

// Derivative writes sum i*a_i*x^(i-1) in GF(p); errors: InvalidInputError for a, BufferTooSmallError for out.
func Derivative(field Fp, a, out []uint32) (int, error) {
	a, e := checkPoly("a", field, a, false)
	if e != nil {
		return 0, e
	}
	r := make([]uint32, max(0, len(a)-1))
	for i := len(a) - 1; i > 0; i-- {
		r[i-1] = field.Mul(field.Reduce(uint64(i)), a[i])
	}
	return writePoly("out", trimPoly(r), out)
}

func polyMulMod(f Fp, a, b, m []uint32) []uint32 { _, r := polyDiv(f, polyMul(f, a, b), m); return r }

// MulMod writes a*b mod m in GF(p); errors: InvalidInputError for a/b/m (including zero m), BufferTooSmallError for out.
func MulMod(field Fp, a, b, m, out []uint32) (int, error) {
	a, e := checkPoly("a", field, a, false)
	if e != nil {
		return 0, e
	}
	b, e = checkPoly("b", field, b, false)
	if e != nil {
		return 0, e
	}
	m, e = checkPoly("m", field, m, true)
	if e != nil {
		return 0, e
	}
	return writePoly("out", polyMulMod(field, a, b, m), out)
}

// PowMod writes a^e mod m (a^0=1 mod m), in GF(p), with a unitless exponent.
// Errors: InvalidInputError for a/m (including zero m), BufferTooSmallError for out.
func PowMod(field Fp, a []uint32, e uint64, m, out []uint32) (int, error) {
	a, err := checkPoly("a", field, a, false)
	if err != nil {
		return 0, err
	}
	m, err = checkPoly("m", field, m, true)
	if err != nil {
		return 0, err
	}
	_, base := polyDiv(field, a, m)
	_, acc := polyDiv(field, []uint32{1}, m)
	for bit := bits.Len64(e) - 1; bit >= 0; bit-- {
		acc = polyMulMod(field, acc, acc, m)
		if e>>uint(bit)&1 != 0 {
			acc = polyMulMod(field, acc, base, m)
		}
	}
	return writePoly("out", acc, out)
}
