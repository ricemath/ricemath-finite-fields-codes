package finitefieldscodes

import "sort"

func factorEntry(a []uint32, label uint32) Factor {
	g := Factor{Len: len(a), Multiplicity: label}
	copy(g.Coeffs[:], a)
	return g
}

func factorCalc(f Fp, op string, a, b []uint32) []uint32 {
	return polyCalc(f, op, 0, [3][]uint32{a, b})
}
func factorQuotient(f Fp, a, b []uint32) []uint32 { q, _ := polyDiv(f, a, b); return q }
func addFactorPart(f Fp, parts []Factor, a []uint32, label uint32) []Factor {
	for i, g := range parts {
		if g.Multiplicity == label {
			parts[i] = factorEntry(polyMul(f, g.Poly(), a), label)
			return parts
		}
	}
	return append(parts, factorEntry(a, label))
}

func writeFactorParts(parts, out []Factor, less func(Factor, Factor) bool) (int, error) {
	if e := checkRoom("out", out, len(parts)); e != nil {
		return 0, e
	}
	sort.Slice(parts, func(i, j int) bool { return less(parts[i], parts[j]) })
	clear(out)
	copy(out, parts)
	return len(parts), nil
}

func writeLabeled(parts, out []Factor) (int, error) {
	return writeFactorParts(parts, out, func(a, b Factor) bool { return a.Multiplicity < b.Multiplicity })
}

// SquarefreeFactorization returns monic parts g_i with f=lead(f)*product(g_i^i), sorted by i.
// Multiplicity is a unitless exponent. Errors: InvalidInputError for invalid or zero f,
// BufferTooSmallError for out; unused output entries are cleared.
func SquarefreeFactorization(field Fp, f []uint32, out []Factor) (int, error) {
	if e := polyCheck(field, "F", f); e != nil {
		return 0, e
	}
	f = factorCalc(field, "monic", trimPoly(f), nil)
	var parts []Factor
	k := uint32(1)
	for len(f) > 1 {
		c := factorCalc(field, "gcd", f, factorCalc(field, "derivative", f, nil))
		w := factorQuotient(field, f, c)
		i := uint32(1)
		for len(w) > 1 {
			y := factorCalc(field, "gcd", w, c)
			z := factorQuotient(field, w, y)
			if len(z) > 1 {
				parts = addFactorPart(field, parts, z, i*k)
			}
			i++
			w = y
			c = factorQuotient(field, c, y)
		}
		if len(c) < 2 {
			break
		}
		root := make([]uint32, 1+(len(c)-1)/int(field.p))
		for i := range root {
			root[i] = c[i*int(field.p)]
		}
		f = trimPoly(root)
		k *= field.p
	}
	return writeLabeled(parts, out)
}

// DistinctDegreeFactorization groups square-free f as product(h_d) in ascending d.
// Multiplicity stores the unitless irreducible degree d. Errors: InvalidInputError
// for invalid, zero or nonsquare-free f; BufferTooSmallError for out.
func DistinctDegreeFactorization(field Fp, f []uint32, out []Factor) (int, error) {
	if e := polyCheck(field, "F", f); e != nil {
		return 0, e
	}
	f = trimPoly(f)
	if len(f) > 1 && len(factorCalc(field, "gcd", f, factorCalc(field, "derivative", f, nil))) > 1 {
		return 0, &InvalidInputError{Name: "f", Reason: "must be square-free"}
	}
	f = factorCalc(field, "monic", f, nil)
	var parts []Factor
	x := []uint32{0, 1}
	_, h := polyDiv(field, x, f)
	d := 0
	for Degree(f) >= 2*(d+1) {
		d++
		h = polyPow(field, h, uint64(field.p), f)
		g := factorCalc(field, "gcd", factorCalc(field, "sub", h, x), f)
		if len(g) > 1 {
			parts = addFactorPart(field, parts, g, uint32(d))
			f = factorQuotient(field, f, g)
			_, h = polyDiv(field, h, f)
		}
	}
	if len(f) > 1 {
		parts = addFactorPart(field, parts, f, narrow(uint64(len(f)-1)))
	}
	return writeLabeled(parts, out)
}
