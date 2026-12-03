package finitefieldscodes

import "math/bits"

func hammingDims(r uint32) (n, k uint32, err error) {
	if r < 2 || r > 6 {
		return 0, 0, &InvalidInputError{Name: "r", Reason: "must be in 2..=6"}
	}
	return 1<<r - 1, 1<<r - 1 - r, nil
}

func hammingMask(width uint32) uint64 {
	if width == 64 {
		return ^uint64(0)
	}
	return 1<<width - 1
}

func hammingBit(position uint32) uint64 { return 1 << (position - 1) }

func isPowerOfTwo(x uint32) bool { return x != 0 && x&(x-1) == 0 }

func hammingSyndromeOf(n uint32, word uint64) uint32 {
	var syndrome uint32
	for position := uint32(1); position <= n; position++ {
		if word&hammingBit(position) != 0 {
			syndrome ^= position
		}
	}
	return syndrome
}

func hammingBody(n uint32, message uint64) uint64 {
	var word uint64
	var source uint32
	for position := uint32(1); position <= n; position++ {
		if !isPowerOfTwo(position) {
			word |= (message >> source & 1) << (position - 1)
			source++
		}
	}
	syndrome := hammingSyndromeOf(n, word)
	for parity := uint32(1); parity <= n; parity <<= 1 {
		if syndrome&parity != 0 {
			word |= hammingBit(parity)
		}
	}
	return word
}

func hammingMessage(n uint32, word uint64) uint64 {
	var message uint64
	var target uint32
	for position := uint32(1); position <= n; position++ {
		if !isPowerOfTwo(position) {
			message |= (word >> (position - 1) & 1) << target
			target++
		}
	}
	return message
}

func hammingCheckedMessage(r uint32, message uint64) (uint32, error) {
	n, k, err := hammingDims(r)
	if err == nil && message > hammingMask(k) {
		err = &InvalidInputError{Name: "message", Reason: "out of range"}
	}
	return n, err
}

// HammingEncode returns the [2^r-1, 2^r-1-r, 3] codeword of message (bit i-1 is position i, parity
// at positions 2^b); the unit is a bit.
// Errors: InvalidInputError "r" outside 2..=6, then "message" at or above 2^k.
func HammingEncode(r uint32, message uint64) (uint64, error) {
	n, err := hammingCheckedMessage(r, message)
	if err != nil {
		return 0, err
	}
	return hammingBody(n, message), nil
}

// HammingSyndrome returns the XOR of the positions of the set bits of word; the unit is a position.
// Errors: InvalidInputError "r" outside 2..=6, then "word" at or above 2^n.
func HammingSyndrome(r uint32, word uint64) (uint32, error) {
	n, _, err := hammingDims(r)
	if err != nil {
		return 0, err
	}
	if word&^hammingMask(n) != 0 {
		return 0, &InvalidInputError{Name: "word", Reason: "out of range"}
	}
	return hammingSyndromeOf(n, word), nil
}

// HammingDecode flips the bit at position s when syndrome s is not 0; the unit is a bit.
// Errors: those of HammingSyndrome.
func HammingDecode(r uint32, word uint64) (BinaryDecoded, error) {
	syndrome, err := HammingSyndrome(r, word)
	if err != nil {
		return BinaryDecoded{}, err
	}
	var flipped uint32
	if syndrome != 0 {
		word ^= hammingBit(syndrome)
		flipped = 1
	}
	return BinaryDecoded{Codeword: word, Message: hammingMessage(1<<r-1, word), Errors: flipped}, nil
}

// ExtendedHammingEncode returns the [2^r, 2^r-1-r, 4] codeword: HammingEncode plus an overall
// parity bit at bit 2^r-1; the unit is a bit.
// Errors: InvalidInputError "r" outside 2..=6, then "message" at or above 2^k.
func ExtendedHammingEncode(r uint32, message uint64) (uint64, error) {
	n, err := hammingCheckedMessage(r, message)
	if err != nil {
		return 0, err
	}
	word := hammingBody(n, message)
	if bits.OnesCount64(word)%2 != 0 {
		word |= 1 << n
	}
	return word, nil
}

// ExtendedHammingDecode uses syndrome s of bits 0..n-1 and parity q of all bits: q=1, s!=0 flips
// position s; q=1, s=0 flips bit n; q=0, s=0 keeps word; the unit is a bit.
// Errors: InvalidInputError "r" outside 2..=6, then "word" at or above 2^(n+1);
// DecodingFailureError when q=0 and s!=0.
func ExtendedHammingDecode(r uint32, word uint64) (BinaryDecoded, error) {
	n, _, err := hammingDims(r)
	if err != nil {
		return BinaryDecoded{}, err
	}
	if word&^hammingMask(n+1) != 0 {
		return BinaryDecoded{}, &InvalidInputError{Name: "word", Reason: "out of range"}
	}
	syndrome := hammingSyndromeOf(n, word&hammingMask(n))
	odd := bits.OnesCount64(word)%2 != 0
	if !odd && syndrome != 0 {
		return BinaryDecoded{}, &DecodingFailureError{}
	}
	var flipped uint32
	if odd {
		flipped = 1
		if syndrome == 0 {
			word ^= 1 << n
		} else {
			word ^= hammingBit(syndrome)
		}
	}
	return BinaryDecoded{Codeword: word, Message: hammingMessage(n, word), Errors: flipped}, nil
}
