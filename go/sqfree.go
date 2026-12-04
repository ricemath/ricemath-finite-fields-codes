package finitefieldscodes

import "sort"

func factorEntry(a []uint32, label uint32) Factor {
	g := Factor{Len: len(a), Multiplicity: label}
	copy(g.Coeffs[:], a)
	return g
}

func factorQuotient(f Fp, a, b []uint32) []uint32 { q, _ := polyDiv(f, a, b); return q }
func addFactorPart(f Fp, parts []Factor, a []uint32, label uint32) []Factor {
	for i := range parts {
		g := &parts[i]
		if g.Multiplicity == label {
			parts[i] = factorEntry(polyMul(f, g.Poly(), a), label)
			return parts
		}
	}
	return append(parts, factorEntry(a, label))
}

func writeFactorParts(parts, out []Factor, less func(*Factor, *Factor) bool) (int, error) {
	if e := checkRoom("out", out, len(parts)); e != nil {
		return 0, e
	}
	sort.Slice(parts, func(i, j int) bool { return less(&parts[i], &parts[j]) })
	clear(out)
	copy(out, parts)
	return len(parts), nil
}

// SquarefreeFactorization writes f=lead(f)*product(g_i^i), with unitless exponents i; errors: InvalidInputError for f, BufferTooSmallError for out.
func SquarefreeFactorization(field Fp, f []uint32, out []Factor) (int, error) {
	return factorRun(field, f, 0, out, "squarefree")
}

func squarefreeParts(field Fp, f []uint32) []Factor {
	var parts []Factor
	c := polyCalc(field, "gcd", 0, [3][]uint32{f, polyCalc(field, "derivative", 0, [3][]uint32{f})})
	w := factorQuotient(field, f, c)
	for i := uint32(1); len(w) > 1; i++ {
		y := polyCalc(field, "gcd", 0, [3][]uint32{w, c})
		if z := factorQuotient(field, w, y); len(z) > 1 {
			parts = append(parts, factorEntry(z, i))
		}
		w, c = y, factorQuotient(field, c, y)
	}
	if len(c) > 1 {
		root := make([]uint32, 1+(len(c)-1)/int(field.p))
		for i := range root {
			root[i] = c[i*int(field.p)]
		}
		groups := squarefreeParts(field, root)
		for i := range groups {
			g := &groups[i]
			parts = addFactorPart(field, parts, g.Poly(), g.Multiplicity*field.p)
		}
	}
	return parts
}

// DistinctDegreeFactorization writes product(h_d) grouped by unitless irreducible degree d; errors: InvalidInputError for invalid/zero/nonsquare-free f, BufferTooSmallError for out.
func DistinctDegreeFactorization(field Fp, f []uint32, out []Factor) (int, error) {
	return factorRun(field, f, 0, out, "distinct")
}

func distinctParts(field Fp, f []uint32) []Factor {
	var parts []Factor
	_, h := polyDiv(field, polyX, f)
	d := 0
	for Degree(f) >= 2*(d+1) {
		d++
		h = polyPow(field, h, uint64(field.p), f)
		g := polyCalc(field, "gcd", 0, [3][]uint32{polyCalc(field, "sub", 0, [3][]uint32{h, polyX}), f})
		if len(g) > 1 {
			parts = append(parts, factorEntry(g, uint32(d)))
			f = factorQuotient(field, f, g)
			_, h = polyDiv(field, h, f)
		}
	}
	if degree := len(f) - 1; degree > 0 && degree <= MaxDegree {
		parts = append(parts, factorEntry(f, uint32(degree)))
	}
	return parts
}
