package finitefieldscodes

import "slices"

func rsLocator(f Fp, s []uint32, lambda []uint32, erased int) ([]uint32, int) {
	previous := lambda
	length, shift, last := erased, 1, uint32(1)
	for i := erased; i < len(s); i++ {
		discrepancy := s[i]
		for j, v := range lambda[1:] {
			discrepancy = f.Add(discrepancy, f.Mul(v, s[i-j-1]))
		}
		saved := lambda
		scale := f.Mul(discrepancy, f.Pow(last, uint64(f.p)-2))
		shifted := append(make([]uint32, shift), previous...)
		lambda = polyCalc(f, "sub", 0, [3][]uint32{lambda, polyMul(f, shifted, []uint32{scale})})
		if discrepancy != 0 && 2*length <= i+erased {
			length, previous, last, shift = i+1+erased-length, saved, discrepancy, 1
		} else {
			shift++
		}
	}
	return lambda, length
}

// RsDecode uses Berlekamp–Massey/Chien/Forney within floor((n-k)/2). Returns changed symbol count in GF(p) symbols; errors: InvalidInputError for n/k/alpha/word, BufferTooSmallError for out, or DecodingFailureError when correction fails.
func RsDecode(field Fp, n, k int, alpha uint32, word, out []uint32) (int, error) {
	return RsDecodeErasures(field, n, k, alpha, word, nil, out)
}

// RsDecodeErasures corrects 2*errors+len(erasures)<=n-k with an erasure-seeded locator. Returns changed symbol count including erasures, in GF(p) symbols. Errors: InvalidInputError for n/k/alpha/word, BufferTooSmallError for out, InvalidInputError for duplicate/out-of-range/excess erasures, or DecodingFailureError when correction fails.
func RsDecodeErasures(field Fp, n, k int, alpha uint32, word []uint32, erasures []int, out []uint32) (int, error) {
	if e := rsCheck(field, n, k, alpha, "word", word, n, out, n); e != nil {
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
	_ = RsSyndromes(field, n, k, alpha, word, s)
	lambda, length := rsLocator(field, s, gamma, len(erasures))
	if 2*length > n-k+len(erasures) || Degree(lambda) != length {
		return 0, &DecodingFailureError{}
	}
	omega := polyMul(field, s, trimPoly(lambda))
	omega = omega[:min(n-k, len(omega))]
	derivative := polyCalc(field, "derivative", 0, [3][]uint32{lambda})
	corrected := slices.Clone(word)
	inverse := field.Pow(alpha, uint64(field.p)-2)
	root, roots, changed, errors := uint32(1), 0, 0, 0
	for i := range n {
		if rsEval(field, lambda, root) == 0 {
			roots++
			denominator := rsEval(field, derivative, root)
			if denominator == 0 {
				return 0, &DecodingFailureError{}
			}
			magnitude := field.Mul(field.Neg(rsEval(field, omega, root)), field.Pow(denominator, uint64(field.p)-2))
			corrected[i] = field.Sub(corrected[i], magnitude)
			changed += int(min(magnitude, 1))
			if !slices.Contains(erasures, i) {
				errors += int(min(magnitude, 1))
			}
		}
		root = field.Mul(root, inverse)
	}
	if roots != len(lambda)-1 || 2*errors+len(erasures) > n-k {
		return 0, &DecodingFailureError{}
	}
	copy(out, corrected)
	clear(out[n:])
	_ = RsSyndromes(field, n, k, alpha, out[:n], s)
	if Degree(s) >= 0 {
		return 0, &DecodingFailureError{}
	}
	return changed, nil
}

func rsErasures(n, count int, erasures []int) error {
	if len(erasures) > count || slices.ContainsFunc(erasures, func(v int) bool { return v < 0 || v >= n || slices.Contains(erasures[slices.Index(erasures, v)+1:], v) }) {
		return &InvalidInputError{Name: "erasures", Reason: "must be distinct positions, count <= n-k"}
	}
	return nil
}
