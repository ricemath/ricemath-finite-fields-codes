package finitefieldscodes

import "slices"

// ExtField is GF(p)[x]/(modulus), with coefficient elements in GF(p); reducible moduli are allowed. Construct with NewExtField; no errors.
type ExtField struct {
	field   Fp
	modulus []uint32
}

// NewExtField constructs the quotient by a monic degree-1..32 polynomial, coefficients lowest first. Units are field coefficients; errors: InvalidInputError for modulus coefficients, then degree or leading coefficient.
func NewExtField(field Fp, modulus []uint32) (ExtField, error) {
	if slices.ContainsFunc(modulus, func(c uint32) bool { return c >= field.p }) {
		return ExtField{}, &InvalidInputError{Name: "modulus", Reason: "each coefficient must be below p"}
	}
	m := Degree(modulus)
	var leading uint32
	for _, c := range modulus {
		if c != 0 {
			leading = c
		}
	}
	if m < 1 || m > 32 || leading != 1 {
		return ExtField{}, &InvalidInputError{Name: "modulus", Reason: "must be monic of degree 1..=32"}
	}
	return ExtField{field: field, modulus: append([]uint32(nil), modulus[:m+1]...)}, nil
}

// Degree returns deg(modulus), in coefficients minus one; no errors.
func (f ExtField) Degree() int { return len(f.modulus) - 1 }

func (f ExtField) inputs(out []uint32, room int, args ...[]uint32) error {
	for i, a := range args {
		if len(a) != f.Degree() || slices.ContainsFunc(a, func(c uint32) bool { return c >= f.field.p }) {
			return &InvalidInputError{Name: string(rune('a' + i)), Reason: "must have m coefficients below p"}
		}
	}
	return checkRoom("out", out, room)
}

func (f ExtField) run(a, b, out []uint32, op string, exponent uint64) error {
	args := [][]uint32{a, b}
	if op == "pow" {
		args = args[:1]
	}
	if e := f.inputs(out, f.Degree(), args...); e != nil {
		return e
	}
	_, e := writePoly("out", polyCalc(f.field, op, exponent, [3][]uint32{trimPoly(a), trimPoly(b), f.modulus}), out)
	return e
}

// Add writes a+b modulo p, clearing the tail; units are m coefficients. Errors: InvalidInputError for a then b; BufferTooSmallError for out shorter than m.
func (f ExtField) Add(a, b, out []uint32) error { return f.run(a, b, out, "add", 0) }

// Sub writes a-b modulo p, clearing the tail; units are m coefficients. Errors: InvalidInputError for a then b; BufferTooSmallError for out shorter than m.
func (f ExtField) Sub(a, b, out []uint32) error { return f.run(a, b, out, "sub", 0) }

// Mul writes a*b mod modulus, clearing the tail; units are m coefficients. Errors: InvalidInputError for a then b; BufferTooSmallError for out shorter than m.
func (f ExtField) Mul(a, b, out []uint32) error { return f.run(a, b, out, "mulmod", 0) }

// Inv writes a^(-1) mod modulus by Euclid, clearing the tail; units are m coefficients. Errors: InvalidInputError for a, BufferTooSmallError for out, NoInverseError for a nonunit.
func (f ExtField) Inv(a, out []uint32) error {
	if e := f.inputs(out, f.Degree(), a); e != nil {
		return e
	}
	r, next, s, t := f.modulus, trimPoly(a), []uint32(nil), []uint32{1}
	for len(next) != 0 {
		q, rem := polyDiv(f.field, r, next)
		u := polyCalc(f.field, "sub", 0, [3][]uint32{s, polyMulMod(f.field, q, t, f.modulus)})
		r, next, s, t = next, rem, t, u
	}
	if len(r) != 1 {
		return &NoInverseError{}
	}
	_, e := writePoly("out", polyMul(f.field, s, []uint32{f.field.Pow(r[0], uint64(f.field.p)-2)}), out)
	return e
}

// Pow writes a^e mod modulus (a^0=1), clearing the tail; e is unitless, elements have m coefficients. Errors: InvalidInputError for a; BufferTooSmallError for out shorter than m.
func (f ExtField) Pow(a []uint32, e uint64, out []uint32) error {
	return f.run(a, f.modulus, out, "pow", e)
}

// Frobenius writes a^p mod modulus, clearing the tail; units are m coefficients. Errors: InvalidInputError for a; BufferTooSmallError for out shorter than m.
func (f ExtField) Frobenius(a, out []uint32) error { return f.Pow(a, uint64(f.field.p), out) }

func (f ExtField) matrix(a, step []uint32, width int) [][]uint32 {
	rows := slices.Collect(slices.Chunk(make([]uint32, f.Degree()*width), width))
	for j, column := 0, trimPoly(a); j < width; j, column = j+1, polyMulMod(f.field, column, step, f.modulus) {
		for i, c := range column {
			rows[i][j] = c
		}
	}
	return rows
}

// Trace returns tr(M_a), the multiplication-map trace, in GF(p), including reducible quotients. Errors: InvalidInputError for a not containing m coefficients below p.
func (f ExtField) Trace(a []uint32) (uint32, error) { return f.scalar(a, false) }

func (f ExtField) scalar(a []uint32, norm bool) (uint32, error) {
	if e := f.inputs(nil, 0, a); e != nil {
		return 0, e
	}
	rows, result := f.matrix(a, []uint32{0, 1}, f.Degree()), map[bool]uint32{true: 1}[norm]
	for k, row := range rows {
		if norm {
			result = f.field.Mul(result, f.eliminate(rows, k))
		} else {
			result = f.field.Add(result, row[k])
		}
	}
	return result, nil
}

// eliminate normalizes pivot k and clears its column; returns the signed pivot, or zero.
func (f ExtField) eliminate(rows [][]uint32, k int) uint32 {
	pivot := slices.IndexFunc(rows[k:], func(row []uint32) bool { return row[k] != 0 })
	if pivot < 0 {
		return 0
	}
	pivot += k
	rows[k], rows[pivot] = rows[pivot], rows[k]
	row, factor := rows[k], rows[k][k]
	copy(row, polyMul(f.field, row, []uint32{f.field.Pow(factor, uint64(f.field.p)-2)}))
	for i, target := range rows {
		if i != k {
			scale := target[k]
			for j, c := range row {
				target[j] = f.field.Sub(target[j], f.field.Mul(scale, c))
			}
		}
	}
	if pivot != k {
		factor = f.field.Neg(factor)
	}
	return factor
}

// Norm returns det(M_a), the multiplication-map determinant, in GF(p), including reducible quotients. Errors: InvalidInputError for a not containing m coefficients below p.
func (f ExtField) Norm(a []uint32) (uint32, error) { return f.scalar(a, true) }

// MinPoly writes the least monic polynomial annihilating a, clearing the tail; returns coefficient count. Errors: InvalidInputError for a, BufferTooSmallError for out shorter than m+1. A dependence exists by dimension.
func (f ExtField) MinPoly(a, out []uint32) (int, error) {
	if e := f.inputs(out, f.Degree()+1, a); e != nil {
		return 0, e
	}
	rows := f.matrix([]uint32{1}, trimPoly(a), f.Degree()+1)
	k := 0
	for f.eliminate(rows, k) != 0 {
		k++
	}
	clear(out)
	for i := 0; i < k; i++ {
		out[i] = f.field.Neg(rows[i][k])
	}
	out[k] = 1
	return k + 1, nil
}

// Order returns the least e>=1 with a^e=1, in powers, requiring a^(p^m-1)=1. Errors: InvalidInputError for a, OverflowError if p^m-1 exceeds uint64, NoValueError if the group condition fails.
func (f ExtField) Order(a []uint32) (uint64, error) {
	if e := f.inputs(nil, 0, a); e != nil {
		return 0, e
	}
	size, err := SingletonBound(f.field.p, narrow(uint64(len(f.modulus)))-1, 1)
	if err != nil || !size.IsUint64() {
		return 0, &OverflowError{Reason: "p^m - 1 exceeds u64"}
	}
	e := size.Uint64() - 1
	isOne := func(n uint64) bool { v := polyPow(f.field, trimPoly(a), n, f.modulus); return len(v) == 1 && v[0] == 1 }
	if !isOne(e) {
		return 0, &NoValueError{Reason: "a^(p^m - 1) must equal one"}
	}
	var primes [maxPrimeFactors]uint64
	for _, q := range primes[:distinctPrimeFactors(e, &primes)] {
		for e%q == 0 && isOne(e/q) {
			e /= q
		}
	}
	return e, nil
}
