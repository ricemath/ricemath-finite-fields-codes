# Methods: hamming.rs

Hamming codes with r in 2..=6: length n = 2^r - 1, message bits k = n - r. Position p (1-based) is bit p - 1 of the word. Positions that are powers of two hold parity; the others hold message bits, from the low bit of the message upward.

## hamming_encode
Calculates: the codeword of a k-bit message.
Steps: place message bits in the non-power-of-two positions; for each parity position 2^i, the parity bit is the XOR of all set bits at positions whose number has bit i set.
Errors: `InvalidInput` for r outside 2..=6 or message above 2^k - 1.
Source: Hamming (1950); not read.

## hamming_syndrome
Calculates: the syndrome of a word below 2^n.
Equation: the XOR of the 1-based positions of all set bits.
Steps: loop over positions, XOR the position number when its bit is set.
Derivation: a codeword has parity bits chosen so that for each i the XOR of positions with bit i set is 0, so its syndrome is 0. Flipping bit at position p XORs p into the syndrome, so a single error gives syndrome = p.
Errors: `InvalidInput` for r or word out of range.

## hamming_decode
Calculates: the corrected word, its message and the error count (0 or 1).
Steps: syndrome s; if s is not 0, flip bit s - 1; extract the bits at non-power-of-two positions. With two or more errors the result is a wrong codeword and no error is returned.
Errors: as `hamming_syndrome`. Source: Hamming (1950); not read.

## extended_hamming_encode
Calculates: the Hamming codeword of the message with an overall even-parity bit at bit 2^r - 1.
Errors: as `hamming_encode`. Source: the extended code (MacWilliams and Sloane); not read.

## extended_hamming_decode
Calculates: the corrected word, message and error count, for words below 2^(2^r).
Steps: s = syndrome of the low n bits; odd = parity of the whole word. If the parity is even and s is not 0: two errors, `DecodingFailure`. If the parity is odd: flip bit s - 1, or the overall bit when s = 0. If even and s = 0: accept.
Source: as above; not read.
