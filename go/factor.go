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
			b = polyCalc(field, "add", 0, [3][]uint32{b, a})
		} else {
			b = polyMulMod(field, b, a, u)
		}
		if i+1 < d {
			a = polyPow(field, a, uint64(field.p), u)
		}
	}
	if field.p != 2 {
		b = polyCalc(field, "sub", 0, [3][]uint32{polyPow(field, b, uint64((field.p-1)/2), u), {1}})
	}
	return polyCalc(field, "gcd", 0, [3][]uint32{b, u})
}

func factorSplit(field Fp, h []uint32, d int, state *uint64, label uint32) []Factor {
	if len(h)-1 == d {
		return []Factor{factorEntry(h, label)}
	}
	for {
		g := factorTrial(field, h, d, state)
		if len(g) > 1 && len(g) < len(h) {
			return append(factorSplit(field, factorQuotient(field, h, g), d, state, label), factorSplit(field, g, d, state, label)...)
		}
	}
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

// EqualDegreeFactorization writes monic degree-d factors with unitless multiplicity one; errors: InvalidInputError for f then d then wrong-degree factors, BufferTooSmallError for out.
func EqualDegreeFactorization(field Fp, f []uint32, d int, out []Factor) (int, error) {
	return factorRun(field, f, d, out, "equal")
}

// NewFactor writes f=lead(f)*product(g^multiplicity) in canonical order, returning a unitless count; errors: InvalidInputError for f, BufferTooSmallError for out.
func NewFactor(field Fp, f []uint32, out []Factor) (int, error) {
	return factorRun(field, f, 0, out, "full")
}

func factorDegree(f []uint32, d int) error {
	if len(f) == 1 {
		return &InvalidInputError{Name: "f", Reason: "must be nonconstant"}
	}
	if d <= 0 || d >= len(f) || (len(f)-1)%d != 0 {
		return &InvalidInputError{Name: "d", Reason: "must divide the degree of f"}
	}
	return nil
}

func factorRun(field Fp, f []uint32, d int, out []Factor, stage string) (int, error) {
	if e := polyCheck(field, "F", f); e != nil {
		return 0, e
	}
	f = trimPoly(f)
	if stage == "equal" {
		if e := factorDegree(f, d); e != nil {
			return 0, e
		}
	}
	if (stage == "equal" || stage == "distinct") && len(polyCalc(field, "gcd", 0, [3][]uint32{f, polyCalc(field, "derivative", 0, [3][]uint32{f})})) > 1 {
		return 0, &InvalidInputError{Name: "f", Reason: "must be square-free"}
	}
	f = polyCalc(field, "monic", 0, [3][]uint32{f})
	var parts []Factor
	state := uint64(0)
	less := factorLess
	switch stage {
	case "squarefree", "distinct":
		parts = distinctOrSquarefree(field, f, stage)
		less = func(a, b Factor) bool { return a.Multiplicity < b.Multiplicity }
	case "equal":
		groups := distinctParts(field, f)
		if len(groups) != 1 || int(groups[0].Multiplicity) != d {
			return 0, &InvalidInputError{Name: "f", Reason: "all irreducible factors must have degree d"}
		}
		if e := checkRoom("out", out, (len(f)-1)/d); e != nil {
			return 0, e
		}
		parts = factorSplit(field, f, d, &state, 1)
	case "full":
		for _, g := range squarefreeParts(field, f) {
			for _, h := range distinctParts(field, g.Poly()) {
				parts = append(parts, factorSplit(field, h.Poly(), int(h.Multiplicity), &state, g.Multiplicity)...)
			}
		}
	}
	return writeFactorParts(parts, out, less)
}

func distinctOrSquarefree(field Fp, f []uint32, stage string) []Factor {
	if stage == "distinct" {
		return distinctParts(field, f)
	}
	return squarefreeParts(field, f)
}
