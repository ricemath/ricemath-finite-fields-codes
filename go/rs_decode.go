package finitefieldscodes

import "slices"

func rsLocator(f Fp, s []uint32, lambda [MaxLen]uint32, erased int) ([MaxLen]uint32, int, error) {
	previous := lambda
	length, shift, last := erased, 1, uint32(1)
	for i := erased; i < len(s); i++ {
		discrepancy := s[i]
		for j := 1; j <= length; j++ {
			discrepancy = f.Add(discrepancy, f.Mul(lambda[j], s[i-j]))
		}
		if discrepancy == 0 {
			shift++
			continue
		}
		saved := lambda
		scale, e := f.Div(discrepancy, last)
		if e != nil {
			return lambda, 0, e
		}
		for j := 0; j <= Degree(previous[:]); j++ {
			degree := j + shift
			if degree < len(lambda) {
				lambda[degree] = f.Sub(lambda[degree], f.Mul(scale, previous[j]))
			}
		}
		if 2*length <= i+erased {
			length, previous, last, shift = i+1+erased-length, saved, discrepancy, 1
		} else {
			shift++
		}
	}
	return lambda, length, nil
}

// RsDecode uses Berlekamp–Massey, Chien search and Forney correction within floor((n-k)/2).
// Returns changed symbol count; units are GF(p) symbols. Errors: InvalidInputError for n/k/alpha/word,
// BufferTooSmallError for out, or DecodingFailureError when correction fails.
func RsDecode(field Fp, n, k int, alpha uint32, word, out []uint32) (int, error) {
	return RsDecodeErasures(field, n, k, alpha, word, nil, out)
}

// RsDecodeErasures corrects 2*errors+len(erasures)<=n-k with an erasure-seeded locator.
// Returns changed symbol count, including erased positions; units are GF(p) symbols.
// Errors: InvalidInputError for n/k/alpha/word, BufferTooSmallError for out, InvalidInputError
// for duplicate/out-of-range/excess erasures, or DecodingFailureError when correction fails.
func RsDecodeErasures(field Fp, n, k int, alpha uint32, word []uint32, erasures []int, out []uint32) (int, error) {
	if e := checkRs(field, n, k, alpha); e != nil {
		return 0, e
	}
	if e := rsSymbols(field, "word", word, n); e != nil {
		return 0, e
	}
	if e := checkRoom("out", out, n); e != nil {
		return 0, e
	}
	if e := rsErasures(n, n-k, erasures); e != nil {
		return 0, e
	}
	gamma := []uint32{1}
	for _, position := range erasures {
		gamma = polyMul(field, gamma, []uint32{1, field.Neg(field.Pow(alpha, uint64(max(position, 0))))})
	}
	s := make([]uint32, n-k)
	if e := RsSyndromes(field, n, k, alpha, word, s); e != nil {
		return 0, e
	}
	var initial [MaxLen]uint32
	copy(initial[:], gamma)
	lambda, length, e := rsLocator(field, s, initial, len(erasures))
	if e != nil {
		return 0, e
	}
	if 2*length > n-k+len(erasures) || Degree(lambda[:]) != length {
		return 0, &DecodingFailureError{}
	}
	omega := polyMul(field, s, trimPoly(lambda[:]))
	omega = omega[:min(n-k, len(omega))]
	derivative := make([]uint32, length)
	for i := range derivative {
		derivative[i] = field.Mul(field.Reduce(uint64(i+1)), lambda[i+1])
	}
	corrected, changed, e := rsCorrect(field, n, n-k, alpha, word, erasures, lambda[:length+1], omega, derivative)
	if e != nil {
		return 0, e
	}
	copy(out, corrected)
	clear(out[n:])
	if e := RsSyndromes(field, n, k, alpha, out[:n], s); e != nil {
		return 0, e
	}
	if Degree(s) >= 0 {
		return 0, &DecodingFailureError{}
	}
	return changed, nil
}

func rsErasures(n, count int, erasures []int) error {
	valid := len(erasures) <= count
	for i, v := range erasures {
		if v < 0 || v >= n || slices.Contains(erasures[:i], v) {
			valid = false
		}
	}
	if !valid {
		return &InvalidInputError{Name: "erasures", Reason: "must be distinct positions, count <= n-k"}
	}
	return nil
}

func rsCorrect(f Fp, n, count int, alpha uint32, word []uint32, erasures []int, lambda, omega, derivative []uint32) ([]uint32, int, error) {
	corrected := slices.Clone(word)
	inverse, e := f.Inv(alpha)
	if e != nil {
		return nil, 0, e
	}
	root, roots, changed, errors := uint32(1), 0, 0, 0
	for i := range n {
		if rsEval(f, lambda, root) == 0 {
			roots++
			denominator := rsEval(f, derivative, root)
			if denominator == 0 {
				return nil, 0, &DecodingFailureError{}
			}
			magnitude, e := f.Div(f.Neg(rsEval(f, omega, root)), denominator)
			if e != nil {
				return nil, 0, e
			}
			corrected[i] = f.Sub(corrected[i], magnitude)
			if magnitude != 0 {
				changed++
				if !slices.Contains(erasures, i) {
					errors++
				}
			}
		}
		root = f.Mul(root, inverse)
	}
	if roots != len(lambda)-1 || 2*errors+len(erasures) > count {
		return nil, 0, &DecodingFailureError{}
	}
	return corrected, changed, nil
}
