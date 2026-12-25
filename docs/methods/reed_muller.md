# Methods: reed_muller.rs

Binary Reed-Muller codes RM(r, m) with 1 <= m <= 6 and 0 <= r <= m. Coordinate j (bit j of a u64 word) is the point v with v_i = bit i of j. A monomial is a set S of variables; its row has bit j set when v_i = 1 for all i in S. The monomials are ordered by degree, then in lexicographic order of the ascending index lists. Inputs: `m` outside 1..=6 gives `InvalidInput` (name `m`), r > m gives `InvalidInput` (name `r`).

## rm_dimension
Calculates: k, the number of monomials of degree at most r.
Equation: k = sum over i <= r of C(m, i).
Steps: build the monomial list (`monomials`) and count it.
Errors: `InvalidInput`.
Source: definition: the code is spanned by the monomials of degree at most r.

## rm_generator
Calculates: the k generator rows in the monomial order, as u64 words; returns k.
Steps: for each monomial mask S, the row has bit j set when (j & S) = S. Entries after k are set to 0.
Errors: `InvalidInput`, `BufferTooSmall` (name `rows`).
Source: definition of the code as the evaluation of polynomials of degree at most r.

## rm_encode
Calculates: the codeword of a message of k bits.
Steps: the XOR of the rows of the monomials whose message bit is 1.
Errors: `InvalidInput` when message >= 2^k (name `message`; no check when k = 64).
Source: definition.

## rm_decode
Calculates: the codeword within the correction radius, its message and the number of wrong bits.
Steps: Reed's majority-logic scheme. For s from r down to 0 and each monomial S of degree s: for each assignment b of the variables outside S, the vote is the XOR of the word bits at the 2^s points that agree with b outside S; the message bit of S is 1 when more than half of the 2^(m-s) votes are 1, 0 when fewer; a tie gives `DecodingFailure`. After the monomials of degree s, the rows of the set coefficients are XORed into the word. The codeword is `rm_encode` of the message; `errors` is the weight of codeword XOR word.
Range and errors: it corrects every pattern of at most 2^(m-r-1) - 1 errors; `InvalidInput` for word >= 2^(2^m) when m < 6; `DecodingFailure`.
Source: Reed's decoder is described in MacWilliams and Sloane; the book was not read, so the function is a gap.

## rm1_decode_ml
Calculates: the nearest codeword of RM(1, m) to the hard word (maximum likelihood), with its message and error count.
Steps: the score of coordinate j is +1 for a 0 bit and -1 for a 1 bit. A fast Walsh-Hadamard transform in place (m passes of butterflies x + y, x - y, checked 64-bit sums) gives one score for each linear function u. For each u and both constants, the candidate is the linear row sum (XOR of the rows of the set bits of u) and, for constant 1, its complement; the value is the score, negated for the complement. The largest value wins; ties go to the smaller codeword. Message = (u << 1) | constant.
Errors: `InvalidInput`, `Overflow`.
Source: the Hadamard-transform decoder of the first-order code (MacWilliams and Sloane); the book was not read, so the function is a gap.

## rm1_decode_soft
Calculates: the same as `rm1_decode_ml` for soft inputs.
Steps: soft must have 2^m values with magnitude at most 2^20 (`InvalidInput`, name `soft`). The score of coordinate j is the value; the hard word has bit j set where the value is negative. The transform and the choice are those of `rm1_decode_ml`; `errors` counts the differences from the hard word.
Source: as for `rm1_decode_ml`; the book was not read, so the function is a gap.
