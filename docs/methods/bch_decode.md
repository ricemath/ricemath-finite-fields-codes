# Methods: bch_decode.rs

## bch_decode
Calculates: the codeword within distance t of the received word, its message and the number of repaired bits.
Steps:
1. `check_code` and word < 2^n (`InvalidInput`).
2. Syndromes S_1..S_2t from `bch_syndromes`. All zero: the word is accepted with 0 errors.
3. Otherwise run the Berlekamp-Massey iteration over GF(2^m): for each i, the discrepancy is S_i plus the sum of lambda_j S_(i-j); if zero, only the shift grows; otherwise lambda is corrected by (discrepancy / last discrepancy) times the saved polynomial, and when 2 * length <= i the length, saved polynomial and last discrepancy are updated. Inverses are a^(n-1).
4. Reject (`DecodingFailure`) when the length exceeds t or the degree of lambda differs from the length.
5. Search all n positions: lambda is evaluated at alpha^-i by Horner's rule; a root flips bit i.
6. The number of roots must equal the length, and the syndromes of the corrected word must all be zero; otherwise `DecodingFailure`.
7. The message is the corrected word shifted right by deg g.
Range and errors: `InvalidInput`, `DecodingFailure`. With more than t wrong bits the result can be a different codeword.
Source: Massey (1969) describes the iteration; the paper was not read, so the function is a gap.
