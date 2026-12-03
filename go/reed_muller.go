package finitefieldscodes

import (
	"math/bits"
	"slices"
)

func rmParameters(r, m uint32, name string, word uint64) ([]uint32, error) {
	switch {
	case m < 1 || m > 6:
		return nil, &InvalidInputError{Name: "m", Reason: "must be in 1..=6"}
	case r > m:
		return nil, &InvalidInputError{Name: "r", Reason: "must be at most m"}
	}
	masks := make([]uint32, 0, 64)
	for rev := uint32(1) << m; rev > 0; rev-- {
		if v := rev - 1; bits.OnesCount32(v) <= int(r) {
			masks = append(masks, bits.Reverse32(v)>>(32-m))
		}
	}
	slices.SortStableFunc(masks, func(a, b uint32) int { return bits.OnesCount32(a) - bits.OnesCount32(b) })
	width := uint32(1) << m
	if name == "message" {
		width = narrow(uint64(len(masks)))
	}
	if name != "" && word&^hammingMask(width) != 0 {
		return nil, &InvalidInputError{Name: name, Reason: "out of range"}
	}
	return masks, nil
}

func rmRow(mask, m uint32) uint64 {
	var row uint64
	for j := mask; j < 1<<m; j = (j + 1) | mask {
		row |= 1 << j
	}
	return row
}

// RmDimension returns k=sum_{i=0}^r C(m,i), in message bits. Errors: InvalidInputError for m, then r.
func RmDimension(r, m uint32) (uint32, error) {
	masks, e := rmParameters(r, m, "", 0)
	return narrow(uint64(len(masks))), e
}

// RmGenerator writes the k monomial evaluation rows of RM(r,m), zeroing the tail; returns row count in coordinate bits. Errors: InvalidInputError for m/r, then BufferTooSmallError for rows.
func RmGenerator(r, m uint32, rows []uint64) (int, error) {
	masks, e := rmParameters(r, m, "", 0)
	if e == nil {
		e = checkRoom("rows", rows, len(masks))
	}
	if e != nil {
		return 0, e
	}
	clear(rows)
	for i, mask := range masks {
		rows[i] = rmRow(mask, m)
	}
	return len(masks), nil
}

// RmEncode returns XOR of monomial rows selected by message bits; units are bits. Errors: InvalidInputError for m, r, then message>=2^k (unless k=64).
func RmEncode(r, m uint32, message uint64) (uint64, error) {
	masks, e := rmParameters(r, m, "message", message)
	if e != nil {
		return 0, e
	}
	var word uint64
	for i, mask := range masks {
		word ^= rmRow(mask, m) * (message >> i & 1)
	}
	return word, nil
}

// RmDecode applies Reed majority votes degree by degree; Errors counts Hamming distance in bits. Errors: InvalidInputError for m/r/word, or DecodingFailureError for a tied vote.
func RmDecode(r, m uint32, word uint64) (BinaryDecoded, error) {
	masks, e := rmParameters(r, m, "word", word)
	if e != nil {
		return BinaryDecoded{}, e
	}
	w, message := word, uint64(0)
	for s := int(r); s >= 0; s-- {
		var adjust uint64
		for t, mask := range masks {
			if bits.OnesCount32(mask) != s {
				continue
			}
			// Fold parity along the monomial's variables, then count one vote per coset.
			votes := w
			for sub := mask; sub != 0; sub &= sub - 1 {
				votes ^= votes >> (uint32(1) << bits.TrailingZeros32(sub))
			}
			ones, total := bits.OnesCount64(votes&(rmRow(mask, m)>>mask)), 1<<(int(m)-s)
			if 2*ones == total {
				return BinaryDecoded{}, &DecodingFailureError{}
			}
			if 2*ones > total {
				message |= 1 << t
				adjust ^= rmRow(mask, m)
			}
		}
		w ^= adjust
	}
	return BinaryDecoded{Codeword: word ^ w, Message: message, Errors: narrow(uint64(max(0, bits.OnesCount64(w))))}, nil
}

// Rm1DecodeMl minimizes Hamming distance to RM(1,m), breaking ties by smallest codeword integer, in bits. Errors: InvalidInputError for m, then word above 2^m bits.
func Rm1DecodeMl(m uint32, word uint64) (BinaryDecoded, error) {
	if _, e := rmParameters(1, m, "word", word); e != nil {
		return BinaryDecoded{}, e
	}
	soft := make([]int32, 1<<m)
	for j := range soft {
		soft[j] = 1 - 2*int32(word>>j&1)
	}
	return Rm1DecodeSoft(m, soft)
}

// Rm1DecodeSoft maximizes sum soft[j]*(-1)^codeword[j], ties by smallest codeword, in reliability units. Errors: InvalidInputError for m, then soft length !=2^m or magnitude >2^20.
func Rm1DecodeSoft(m uint32, soft []int32) (BinaryDecoded, error) {
	if _, e := rmParameters(1, m, "", 0); e != nil {
		return BinaryDecoded{}, e
	}
	if len(soft) != 1<<m || slices.ContainsFunc(soft, func(v int32) bool { return v < -(1<<20) || v > 1<<20 }) {
		return BinaryDecoded{}, &InvalidInputError{Name: "soft", Reason: "must have length 2^m and magnitude at most 2^20"}
	}
	var scores [64]int64
	var word uint64
	for j, v := range soft {
		scores[j] = int64(v)
		if v < 0 {
			word |= 1 << j
		}
	}
	n := 1 << m
	// Every intermediate has magnitude <=64*2^20, so int64 operations cannot overflow.
	for half := 1; half < n; half *= 2 {
		for j := 0; j < n/2; j++ {
			a := j/half*(2*half) + j%half
			x, y := scores[a], scores[a+half]
			scores[a], scores[a+half] = x+y, x-y
		}
	}
	best, score := BinaryDecoded{Codeword: ^uint64(0)}, int64(-1<<63)
	for u, v := range scores[:n] {
		constant := uint64(0)
		if v < 0 {
			constant, v = 1, -v
		}
		message := uint64(u)<<1 | constant
		candidate, _ := RmEncode(1, m, message)
		if v > score || v == score && candidate < best.Codeword {
			score, best = v, BinaryDecoded{Codeword: candidate, Message: message}
		}
	}
	best.Errors = narrow(uint64(max(0, bits.OnesCount64(best.Codeword^word))))
	return best, nil
}
