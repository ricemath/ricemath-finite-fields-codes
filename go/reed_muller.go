package finitefieldscodes

import "math/bits"

func checkRm(r, m uint32) error {
	if m < 1 || m > 6 {
		return &InvalidInputError{Name: "m", Reason: "must be in 1..=6"}
	}
	if r > m {
		return &InvalidInputError{Name: "r", Reason: "must be at most m"}
	}
	return nil
}

func rmMonomials(r, m uint32) []uint32 {
	masks := make([]uint32, 0, 64)
	for s := uint32(0); s <= r; s++ {
		for rev := uint32(1) << m; rev > 0; rev-- {
			v := rev - 1
			if bits.OnesCount32(v) == int(s) {
				masks = append(masks, bits.Reverse32(v)>>(32-m))
			}
		}
	}
	return masks
}

func rmRow(mask, m uint32) uint64 {
	var row uint64
	for j := uint32(0); j < 1<<m; j++ {
		if j&mask == mask {
			row |= 1 << j
		}
	}
	return row
}

// RmDimension returns k=sum_{i=0}^r C(m,i), in message bits. Errors: InvalidInputError for m, then r.
func RmDimension(r, m uint32) (uint32, error) {
	if e := checkRm(r, m); e != nil {
		return 0, e
	}
	return narrow(uint64(len(rmMonomials(r, m)))), nil
}

// RmGenerator writes the k monomial evaluation rows of RM(r,m), zeroing the tail; returns row count.
// Units are coordinate bits. Errors: InvalidInputError for m/r, then BufferTooSmallError for rows.
func RmGenerator(r, m uint32, rows []uint64) (int, error) {
	if e := checkRm(r, m); e != nil {
		return 0, e
	}
	masks := rmMonomials(r, m)
	if e := checkRoom("rows", rows, len(masks)); e != nil {
		return 0, e
	}
	clear(rows)
	for i, mask := range masks {
		rows[i] = rmRow(mask, m)
	}
	return len(masks), nil
}

// RmEncode returns XOR of monomial rows selected by message bits; units are bits.
// Errors: InvalidInputError for m, r, then message>=2^k (unless k=64).
func RmEncode(r, m uint32, message uint64) (uint64, error) {
	if e := checkRm(r, m); e != nil {
		return 0, e
	}
	masks := rmMonomials(r, m)
	if len(masks) < 64 && message>>len(masks) != 0 {
		return 0, &InvalidInputError{Name: "message", Reason: "must be below 2^k"}
	}
	var word uint64
	for i, mask := range masks {
		if message>>i&1 != 0 {
			word ^= rmRow(mask, m)
		}
	}
	return word, nil
}

func rmVotes(w uint64, mask, m uint32) uint32 {
	var ones uint32
	for base := uint32(0); base < 1<<m; base++ {
		if base&mask != 0 {
			continue
		}
		var vote uint64
		for sub := mask; ; sub = (sub - 1) & mask {
			vote ^= w >> (base | sub) & 1
			if sub == 0 {
				break
			}
		}
		ones += narrow(vote)
	}
	return ones
}

// RmDecode applies Reed majority votes degree by degree; Errors counts Hamming distance in bits.
// Errors: InvalidInputError for m/r/word, or DecodingFailureError for a tied vote.
func RmDecode(r, m uint32, word uint64) (BinaryDecoded, error) {
	if e := checkRm(r, m); e != nil {
		return BinaryDecoded{}, e
	}
	if m < 6 && word>>(1<<m) != 0 {
		return BinaryDecoded{}, &InvalidInputError{Name: "word", Reason: "must be below 2^(2^m)"}
	}
	masks := rmMonomials(r, m)
	w, message, end := word, uint64(0), len(masks)
	for s := int(r); s >= 0; s-- {
		start := end
		for start > 0 && bits.OnesCount32(masks[start-1]) == s {
			start--
		}
		var adjust uint64
		for t := start; t < end; t++ {
			mask := masks[t]
			ones, total := rmVotes(w, mask, m), uint32(1)<<(m-narrow(uint64(max(s, 0))))
			if 2*ones == total {
				return BinaryDecoded{}, &DecodingFailureError{}
			}
			if 2*ones > total {
				message |= 1 << t
				adjust ^= rmRow(mask, m)
			}
		}
		w ^= adjust
		end = start
	}
	codeword, e := RmEncode(r, m, message)
	return BinaryDecoded{Codeword: codeword, Message: message, Errors: narrow(uint64(max(0, bits.OnesCount64(codeword^word))))}, e
}

// Rm1DecodeMl minimizes Hamming distance to RM(1,m), breaking ties by smallest codeword integer.
// Units are bits. Errors: InvalidInputError for m, then word above 2^m bits.
func Rm1DecodeMl(m uint32, word uint64) (BinaryDecoded, error) {
	if e := checkRm(1, m); e != nil {
		return BinaryDecoded{}, e
	}
	if m < 6 && word>>(1<<m) != 0 {
		return BinaryDecoded{}, &InvalidInputError{Name: "word", Reason: "must be below 2^(2^m)"}
	}
	var scores [64]int64
	for j := range 1 << m {
		scores[j] = 1
		if word>>j&1 != 0 {
			scores[j] = -1
		}
	}
	return rmTransform(m, word, scores), nil
}

// Rm1DecodeSoft maximizes sum soft[j]*(-1)^codeword[j], breaking ties by smallest codeword.
// Scores are signed reliability units; Errors counts differing hard-sign bits.
// Errors: InvalidInputError for m, then soft length !=2^m or magnitude >2^20.
func Rm1DecodeSoft(m uint32, soft []int32) (BinaryDecoded, error) {
	if e := checkRm(1, m); e != nil {
		return BinaryDecoded{}, e
	}
	if len(soft) != 1<<m {
		return BinaryDecoded{}, &InvalidInputError{Name: "soft", Reason: "must have length 2^m and magnitude at most 2^20"}
	}
	var scores [64]int64
	var word uint64
	for j, v := range soft {
		if v < -(1<<20) || v > 1<<20 {
			return BinaryDecoded{}, &InvalidInputError{Name: "soft", Reason: "must have length 2^m and magnitude at most 2^20"}
		}
		scores[j] = int64(v)
		if v < 0 {
			word |= 1 << j
		}
	}
	return rmTransform(m, word, scores), nil
}

func rmTransform(m uint32, word uint64, scores [64]int64) BinaryDecoded {
	n := 1 << m
	// Every intermediate has magnitude <=64*2^20, so int64 operations cannot overflow.
	for half := 1; half < n; half *= 2 {
		for base := 0; base < n; base += 2 * half {
			for j := range half {
				x, y := scores[base+j], scores[base+j+half]
				scores[base+j], scores[base+j+half] = x+y, x-y
			}
		}
	}
	best, score := BinaryDecoded{Codeword: ^uint64(0)}, int64(-1<<63)
	mask := ^uint64(0) >> (64 - n)
	for u, v := range scores[:n] {
		var linear uint64
		for i := uint32(0); i < m; i++ {
			if u&(1<<i) != 0 {
				linear ^= rmRow(1<<i, m)
			}
		}
		for constant := uint64(0); constant <= 1; constant++ {
			candidate, value := linear, v
			if constant == 1 {
				candidate ^= mask
				value = -v
			}
			if value > score || value == score && candidate < best.Codeword {
				score = value
				best.Codeword = candidate
				best.Message = uint64(u)<<1 | constant
			}
		}
	}
	best.Errors = narrow(uint64(max(0, bits.OnesCount64(best.Codeword^word))))
	return best
}
