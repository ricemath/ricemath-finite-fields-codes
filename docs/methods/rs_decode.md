# Methods: rs_decode.rs

Decoding of the Reed-Solomon codes of `reed_solomon.rs` (same input checks), with up to n - k erasures at known places.

## rs_decode
Calculates: the codeword within distance t = floor((n - k) / 2) of the word, and the number of symbols that changed.
Steps: the call `rs_decode_erasures` with no erasures.
Range and errors: `DecodingFailure` when no codeword is within t; `InvalidInput`, `BufferTooSmall`.
Source: Berlekamp-Massey decoding (Massey 1969); the paper was not read, so the function is a gap.

## rs_decode_erasures
Calculates: the codeword nearest the word given the erased places, and the number of symbols that changed.
Steps:
1. Check the code, the word and the erasures (distinct, below n, at most n - k; `InvalidInput`, name `erasures`).
2. Gamma(x) = product over erased places e of (1 - alpha^e x).
3. Syndromes S_1..S_(n-k) from `rs_syndromes`.
4. Berlekamp-Massey seeded with Gamma and length = number of erasures: for i from that number to n - k - 1 the discrepancy is S_(i+1) plus the sum of Lambda_j S_(i+1-j); if zero only the shift grows, else Lambda = Lambda - (d / last) x^shift B, and if 2 * length <= i + erasures the length, B and last are updated.
5. Fail when 2 * length > n - k + erasures or deg Lambda differs from the length.
6. Omega = S Lambda mod x^(n-k).
7. Chien search: for each place i, Lambda(alpha^-i) = 0 marks a root; the value is e_i = -Omega(alpha^-i) / Lambda'(alpha^-i) (Forney), subtracted from the symbol; a zero derivative fails.
8. Fail when the root count differs from the length or 2 * (errors outside the erasures) + erasures > n - k.
9. The corrected word must have all syndromes 0. Return the number of nonzero corrections.
Range and errors: `DecodingFailure`, `InvalidInput`, `BufferTooSmall`, `Overflow`.
Source: Berlekamp-Massey (Massey 1969, not read); Chien search and Forney's formula are named in the code doc and no source was read for them. The function is a gap.
