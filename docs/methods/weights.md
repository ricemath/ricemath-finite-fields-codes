# Methods: weights.rs

## weight_distribution
Calculates: out[w] = the number of messages u whose codeword u G has Hamming weight w, for w = 0..=n; later entries are 0.
Steps: check n in 1..=64, k in 1..=n and p^k <= 2^24, the generator has exactly k n entries below p, and `out` has n + 1 entries. Walk through all p^k messages as base-p counters: after each count the weight of the current word is added to `out`; then the next message is reached by adding one row of G to the word for each counter digit that is incremented, and the digit that wraps resets (a carry adds the next row). A count overflow gives `Overflow`.
Errors: `InvalidInput` (names `n`, `k`, `generator`), `BufferTooSmall`, `Overflow`. A matrix of rank below k counts each codeword p^(k-rank) times.
Source: definition of the weight distribution by enumeration.

## krawtchouk
Calculates: K_j(x) for the alphabet size q and length n.
Equation: K_j(x) = sum over s of (-1)^s (q-1)^(j-s) C(x, s) C(n-x, j-s), s from max(0, j - (n - x)) to min(j, x).
Steps: the sum in ascending s with checked `i128` terms, binomials by the product form.
Errors: `InvalidInput` (names `q`, `n`, `j`, `x`; q >= 2, n <= 64, j and x at most n), `Overflow`.
Source: definition of the polynomial by the formula.

## macwilliams
Calculates: the weight distribution of the dual code from the distribution a of a code with q^k words.
Equation: out[j] = q^-k * sum over i of a[i] K_j(i).
Steps: check q >= 2, n <= 64, a has n + 1 entries that add up to q^k; for each j sum a[i] * K_j(i) with checked `i128` arithmetic and divide by q^k; a negative sum or a remainder gives `InvalidInput` (name `a`).
Errors: `InvalidInput`, `BufferTooSmall`, `Overflow`.
Source: the MacWilliams identity (MacWilliams and Sloane); the book was not read, so the function is a gap.
