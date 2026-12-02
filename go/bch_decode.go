package finitefieldscodes

import "math/bits"

func bchInverse(a, n, prim, m uint32) uint32 {
	power := uint32(1)
	for i := uint32(1); i < n; i++ {
		power = bchMul(power, a, prim, m)
	}
	return power
}

func bchLocator(s []uint32, n, prim, m uint32) ([65]uint32, int, error) {
	lambda, previous := [65]uint32{1}, [65]uint32{1}
	length, shift, last := 0, 1, uint32(1)
	for i, syndrome := range s {
		discrepancy := syndrome
		for j := 1; j <= length; j++ {
			discrepancy ^= bchMul(lambda[j], s[i-j], prim, m)
		}
		if discrepancy == 0 {
			shift++
			continue
		}
		old := lambda
		scale := bchMul(discrepancy, bchInverse(last, n, prim, m), prim, m)
		for j := shift; j < len(lambda); j++ {
			lambda[j] ^= bchMul(scale, previous[j-shift], prim, m)
		}
		if 2*length <= i {
			length, previous, last, shift = i+1-length, old, discrepancy, 1
		} else {
			shift++
		}
	}
	if length > len(s)/2 || Degree(lambda[:]) != length {
		return lambda, 0, &DecodingFailureError{}
	}
	return lambda, length, nil
}

// BchDecode returns the BCH codeword within distance t, message=codeword>>deg(g), and corrected bit count.
// Units are coordinate bits; errors: InvalidInputError for m, prim, t, then word, or DecodingFailureError.
func BchDecode(m, prim, t uint32, word uint64) (BinaryDecoded, error) {
	n, g, e := checkBch(m, prim, t)
	if e != nil {
		return BinaryDecoded{}, e
	}
	if word >= uint64(1)<<n {
		return BinaryDecoded{}, &InvalidInputError{Name: "word", Reason: "must be below 2^n"}
	}
	s := make([]uint32, 2*t)
	if e = BchSyndromes(m, prim, t, word, s); e != nil {
		return BinaryDecoded{}, e
	}
	codeword, corrected := word, uint32(0)
	if Degree(s) >= 0 {
		lambda, length, err := bchLocator(s, n, prim, m)
		if err != nil {
			return BinaryDecoded{}, err
		}
		step, point := bchInverse(2, n, prim, m), uint32(1)
		for i := uint32(0); i < n; i++ {
			v := uint32(0)
			for j := length; j >= 0; j-- {
				v = bchMul(v, point, prim, m) ^ lambda[j]
			}
			if v == 0 {
				codeword ^= uint64(1) << i
				corrected++
			}
			point = bchMul(point, step, prim, m)
		}
		if int(corrected) != length {
			return BinaryDecoded{}, &DecodingFailureError{}
		}
		if e = BchSyndromes(m, prim, t, codeword, s); e != nil {
			return BinaryDecoded{}, e
		}
		if Degree(s) >= 0 {
			return BinaryDecoded{}, &DecodingFailureError{}
		}
	}
	return BinaryDecoded{Codeword: codeword, Message: codeword >> uint(bits.Len64(g)-1), Errors: corrected}, nil
}
