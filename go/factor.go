package finitefieldscodes

func factorNext(state *uint64) uint64 {
	*state += 0x9e3779b97f4a7c15
	z := *state
	z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9
	z = (z ^ (z >> 27)) * 0x94d049bb133111eb
	return z ^ (z >> 31)
}

func factorTrial(field Fp, u []uint32, d int, state *uint64) []uint32 {
	a := make([]uint32, len(u)-1)
	for i := range a {
		a[i] = field.Reduce(factorNext(state))
	}
	a = trimPoly(a)
	var b []uint32
	if field.p != 2 {
		b = []uint32{1}
	}
	for i := 0; i < d; i++ {
		if field.p == 2 {
			b = factorCalc(field, "add", b, a)
		} else {
			b = polyMulMod(field, b, a, u)
		}
		if i+1 < d {
			a = polyPow(field, a, uint64(field.p), u)
		}
	}
	if field.p != 2 {
		b = factorCalc(field, "sub", polyPow(field, b, uint64((field.p-1)/2), u), []uint32{1})
	}
	return factorCalc(field, "gcd", b, u)
}

func factorSplit(field Fp, h []uint32, d int, state *uint64, label uint32) []Factor {
	stack := [][]uint32{h}
	var parts []Factor
	for len(stack) > 0 {
		u := stack[len(stack)-1]
		stack = stack[:len(stack)-1]
		if len(u)-1 == d {
			parts = append(parts, factorEntry(u, label))
			continue
		}
		g := factorTrial(field, u, d, state)
		if len(g) > 1 && len(g) < len(u) {
			stack = append(stack, g, factorQuotient(field, u, g))
		} else {
			stack = append(stack, u)
		}
	}
	return parts
}

func factorLess(a, b Factor) bool {
	if a.Len != b.Len {
		return a.Len < b.Len
	}
	for i := a.Len - 1; i >= 0; i-- {
		if a.Coeffs[i] != b.Coeffs[i] {
			return a.Coeffs[i] < b.Coeffs[i]
		}
	}
	return false
}

// EqualDegreeFactorization splits square-free f into monic degree-d factors of multiplicity one.
// Degrees and the returned count are unitless. Errors: InvalidInputError for f, then d,
// then factors of the wrong degree; BufferTooSmallError for out. Unused entries are cleared.
func EqualDegreeFactorization(field Fp, f []uint32, d int, out []Factor) (int, error) {
	if e := polyCheck(field, "F", f); e != nil {
		return 0, e
	}
	f = trimPoly(f)
	degree := len(f) - 1
	if degree == 0 {
		return 0, &InvalidInputError{Name: "f", Reason: "must be nonconstant"}
	}
	if d <= 0 || d > degree || degree%d != 0 {
		return 0, &InvalidInputError{Name: "d", Reason: "must divide the degree of f"}
	}
	groups := make([]Factor, 11)
	n, e := DistinctDegreeFactorization(field, f, groups)
	if e != nil {
		return 0, e
	}
	if n != 1 || groups[0].Multiplicity != uint32(d) {
		return 0, &InvalidInputError{Name: "f", Reason: "all irreducible factors must have degree d"}
	}
	if e = checkRoom("out", out, degree/d); e != nil {
		return 0, e
	}
	state := uint64(0)
	parts := factorSplit(field, factorCalc(field, "monic", f, nil), d, &state, 1)
	return writeFactorParts(parts, out, factorLess)
}

// NewFactor factors f=lead(f)*product(g^multiplicity) into canonical monic irreducibles.
// Multiplicities and the returned count are unitless. Errors: InvalidInputError for
// invalid or zero f; BufferTooSmallError for out. Constants have no factors; unused entries clear.
func NewFactor(field Fp, f []uint32, out []Factor) (int, error) {
	if e := polyCheck(field, "F", f); e != nil {
		return 0, e
	}
	squarefree := make([]Factor, 11)
	n, e := SquarefreeFactorization(field, f, squarefree)
	if e != nil {
		return 0, e
	}
	var parts []Factor
	state := uint64(0)
	for _, g := range squarefree[:n] {
		groups := make([]Factor, 11)
		count, err := DistinctDegreeFactorization(field, g.Poly(), groups)
		if err != nil {
			return 0, err
		}
		for _, h := range groups[:count] {
			parts = append(parts, factorSplit(field, h.Poly(), int(h.Multiplicity), &state, g.Multiplicity)...)
		}
	}
	return writeFactorParts(parts, out, factorLess)
}
