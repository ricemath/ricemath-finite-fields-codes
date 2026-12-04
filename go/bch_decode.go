package finitefieldscodes

import "math/bits"

func bchLocator(s []uint32, n, prim, m uint32) (locator [65]uint32, degree int) {
	lambda, previous := [65]uint32{1}, [65]uint32{1}
	length, shift, last := 0, 1, uint32(1)
	for i, syndrome := range s {
		discrepancy := syndrome
		for j := 1; j <= length; j++ {
			discrepancy ^= bchMul(lambda[j], s[i-j], prim, m)
		}
		old := lambda
		inverse := uint32(1)
		for j := uint32(1); j < n; j++ {
			inverse = bchMul(inverse, last, prim, m)
		}
		scale := bchMul(discrepancy, inverse, prim, m)
		for j := shift; j < len(lambda); j++ {
			lambda[j] ^= bchMul(scale, previous[j-shift], prim, m)
		}
		if discrepancy != 0 && 2*length <= i {
			length, previous, last, shift = i+1-length, old, discrepancy, 1
		} else {
			shift++
		}
	}
	return lambda, length
}

// BchDecode returns the BCH codeword within distance t, message=codeword>>deg(g), and corrected bit count. Units are coordinate bits; errors: InvalidInputError for m, prim, t, then word, or DecodingFailureError.
func BchDecode(m, prim, t uint32, word uint64) (BinaryDecoded, error) {
	var syndromes [64]uint32
	if e := BchSyndromes(m, prim, t, word, syndromes[:]); e != nil {
		return BinaryDecoded{}, e
	}
	n := uint32(1)<<m - 1
	g, s := bchGenerator(n, prim, m, t), syndromes[:2*t]
	codeword, corrected := word, uint32(0)
	if Degree(s) >= 0 {
		lambda, length := bchLocator(s, n, prim, m)
		if length > int(t) || Degree(lambda[:]) != length {
			return BinaryDecoded{}, &DecodingFailureError{}
		}
		step, point := narrow(binaryRem(uint64(1)<<(n-1), uint64(prim))), uint32(1)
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
		if e := BchSyndromes(m, prim, t, codeword, s); e != nil || Degree(s) >= 0 {
			return BinaryDecoded{}, &DecodingFailureError{}
		}
	}
	return BinaryDecoded{Codeword: codeword, Message: codeword >> uint(bits.Len64(g)-1), Errors: corrected}, nil
}
