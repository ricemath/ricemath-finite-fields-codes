package finitefieldscodes

import "math/big"

// ExtField represents GF(p)[x]/(modulus), with coefficient elements in GF(p); no errors on valid fields.
// Reducible monic moduli are allowed; construct with NewExtField.
type ExtField struct {
	field   Fp
	modulus []uint32
	m       int
}

// NewExtField constructs the quotient by a monic degree-1..32 polynomial, coefficients lowest first.
// Units are field coefficients; errors: InvalidInputError for modulus coefficients, then degree or leading coefficient.
func NewExtField(field Fp, modulus []uint32) (ExtField, error) {
	for _, c := range modulus {
		if c >= field.p {
			return ExtField{}, &InvalidInputError{Name: "modulus", Reason: "each coefficient must be below p"}
		}
	}
	m := Degree(modulus)
	if m < 1 || m > 32 || modulus[m] != 1 {
		return ExtField{}, &InvalidInputError{Name: "modulus", Reason: "must be monic of degree 1..=32"}
	}
	return ExtField{field: field, modulus: append([]uint32(nil), modulus[:m+1]...), m: m}, nil
}

// Degree returns deg(modulus), in coefficients minus one; no errors.
func (f ExtField) Degree() int { return f.m }

func (f ExtField) check(name string, a []uint32) error {
	if len(a) != f.m {
		return &InvalidInputError{Name: name, Reason: "must have m coefficients below p"}
	}
	for _, c := range a {
		if c >= f.field.p {
			return &InvalidInputError{Name: name, Reason: "must have m coefficients below p"}
		}
	}
	return nil
}

func (f ExtField) run(a, b, out []uint32, op string) error {
	if e := f.check("a", a); e != nil {
		return e
	}
	if e := f.check("b", b); e != nil {
		return e
	}
	if e := checkRoom("out", out, f.m); e != nil {
		return e
	}
	v := polyCalc(f.field, op, 0, [3][]uint32{trimPoly(a), trimPoly(b), f.modulus})
	_, e := writePoly("out", v, out)
	return e
}

// Add writes a+b modulo p, clearing the tail; units are m coefficients.
// Errors: InvalidInputError for a then b; BufferTooSmallError for out shorter than m.
func (f ExtField) Add(a, b, out []uint32) error { return f.run(a, b, out, "add") }

// Sub writes a-b modulo p, clearing the tail; units are m coefficients.
// Errors: InvalidInputError for a then b; BufferTooSmallError for out shorter than m.
func (f ExtField) Sub(a, b, out []uint32) error { return f.run(a, b, out, "sub") }

// Mul writes a*b mod modulus, clearing the tail; units are m coefficients.
// Errors: InvalidInputError for a then b; BufferTooSmallError for out shorter than m.
func (f ExtField) Mul(a, b, out []uint32) error { return f.run(a, b, out, "mulmod") }

// Inv writes a^(-1) mod modulus by Euclid, clearing the tail; units are m coefficients.
// Errors: InvalidInputError for a, BufferTooSmallError for out, NoInverseError for a nonunit.
func (f ExtField) Inv(a, out []uint32) error {
	if e := f.check("a", a); e != nil {
		return e
	}
	if e := checkRoom("out", out, f.m); e != nil {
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
	scale, e := f.field.Inv(r[0])
	if e != nil {
		return e
	}
	_, e = writePoly("out", polyMul(f.field, s, []uint32{scale}), out)
	return e
}

// Pow writes a^e mod modulus (a^0=1), clearing the tail; e is unitless, elements have m coefficients.
// Errors: InvalidInputError for a; BufferTooSmallError for out shorter than m.
func (f ExtField) Pow(a []uint32, e uint64, out []uint32) error {
	if err := f.check("a", a); err != nil {
		return err
	}
	if err := checkRoom("out", out, f.m); err != nil {
		return err
	}
	_, err := writePoly("out", polyPow(f.field, trimPoly(a), e, f.modulus), out)
	return err
}

// Frobenius writes a^p mod modulus, clearing the tail; units are m coefficients.
// Errors: InvalidInputError for a; BufferTooSmallError for out shorter than m.
func (f ExtField) Frobenius(a, out []uint32) error { return f.Pow(a, uint64(f.field.p), out) }

func (f ExtField) matrix(a []uint32) [][]uint32 {
	rows := make([][]uint32, f.m)
	for i := range rows {
		rows[i] = make([]uint32, f.m)
	}
	column := trimPoly(a)
	for j := 0; j < f.m; j++ {
		for i, c := range column {
			rows[i][j] = c
		}
		column = polyMulMod(f.field, column, []uint32{0, 1}, f.modulus)
	}
	return rows
}

// Trace returns tr(M_a), the multiplication-map trace, in GF(p), including reducible quotients.
// Errors: InvalidInputError for a not containing m coefficients below p.
func (f ExtField) Trace(a []uint32) (uint32, error) {
	if e := f.check("a", a); e != nil {
		return 0, e
	}
	var sum uint32
	for i, row := range f.matrix(a) {
		sum = f.field.Add(sum, row[i])
	}
	return sum, nil
}

// Norm returns det(M_a), the multiplication-map determinant, in GF(p), including reducible quotients.
// Errors: InvalidInputError for a not containing m coefficients below p.
func (f ExtField) Norm(a []uint32) (uint32, error) {
	if e := f.check("a", a); e != nil {
		return 0, e
	}
	rows, det := f.matrix(a), uint32(1)
	for k := 0; k < f.m; k++ {
		pivot := k
		for pivot < f.m && rows[pivot][k] == 0 {
			pivot++
		}
		if pivot == f.m {
			return 0, nil
		}
		if pivot != k {
			rows[k], rows[pivot] = rows[pivot], rows[k]
			det = f.field.Neg(det)
		}
		row := rows[k]
		det = f.field.Mul(det, row[k])
		inverse := f.field.Pow(row[k], uint64(f.field.p)-2)
		for _, target := range rows[k+1:] {
			scale := f.field.Mul(target[k], inverse)
			for j := k; j < f.m; j++ {
				target[j] = f.field.Sub(target[j], f.field.Mul(scale, row[j]))
			}
		}
	}
	return det, nil
}

// MinPoly writes the least monic polynomial annihilating a, clearing the tail; returns coefficient count.
// Errors: InvalidInputError for a, BufferTooSmallError for out shorter than m+1, NoValueError if no dependence exists.
func (f ExtField) MinPoly(a, out []uint32) (int, error) {
	if e := f.check("a", a); e != nil {
		return 0, e
	}
	if e := checkRoom("out", out, f.m+1); e != nil {
		return 0, e
	}
	rows := make([][]uint32, f.m)
	for i := range rows {
		rows[i] = make([]uint32, f.m+1)
	}
	power := []uint32{1}
	for j := 0; j <= f.m; j++ {
		for i, c := range power {
			rows[i][j] = c
		}
		power = polyMulMod(f.field, power, trimPoly(a), f.modulus)
	}
	for k := 0; k <= f.m; k++ {
		pivot := k
		for pivot < f.m && rows[pivot][k] == 0 {
			pivot++
		}
		if pivot >= f.m {
			clear(out)
			for i := 0; i < k; i++ {
				out[i] = f.field.Neg(rows[i][k])
			}
			out[k] = 1
			return k + 1, nil
		}
		rows[k], rows[pivot] = rows[pivot], rows[k]
		row := rows[k]
		inverse := f.field.Pow(row[k], uint64(f.field.p)-2)
		for j, c := range row {
			row[j] = f.field.Mul(c, inverse)
		}
		for i, target := range rows {
			if i != k {
				scale := target[k]
				for j, c := range row {
					target[j] = f.field.Sub(target[j], f.field.Mul(scale, c))
				}
			}
		}
	}
	return 0, &NoValueError{Reason: "no dependence found"}
}

// Order returns the least e>=1 with a^e=1, in powers, requiring a^(p^m-1)=1.
// Errors: InvalidInputError for a, OverflowError if p^m-1 exceeds uint64, NoValueError if the group condition fails.
func (f ExtField) Order(a []uint32) (uint64, error) {
	if e := f.check("a", a); e != nil {
		return 0, e
	}
	size := new(big.Int).Exp(new(big.Int).SetUint64(uint64(f.field.p)), big.NewInt(int64(f.m)), nil)
	size.Sub(size, big.NewInt(1))
	if !size.IsUint64() {
		return 0, &OverflowError{Reason: "p^m - 1 exceeds u64"}
	}
	e := size.Uint64()
	isOne := func(n uint64) bool { v := polyPow(f.field, trimPoly(a), n, f.modulus); return len(v) == 1 && v[0] == 1 }
	if !isOne(e) {
		return 0, &NoValueError{Reason: "a^(p^m - 1) must equal one"}
	}
	var primes [maxPrimeFactors]uint64
	count := distinctPrimeFactors(e, &primes)
	for _, q := range primes[:count] {
		for e%q == 0 && isOne(e/q) {
			e /= q
		}
	}
	return e, nil
}
