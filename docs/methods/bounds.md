# Methods: bounds.rs

All results are exact integers in `u128` (`griesmer_length` returns `u64`). An overflow is `Error::Overflow`; nothing is rounded except the floors and ceilings written below.

## sphere_volume
Calculates: V(q, n, r), the number of words within Hamming distance r of a fixed word.
Equation: V = sum for i = 0..r of C(n, i) (q-1)^i. Derivation: a word at distance exactly i differs in a set of i of the n positions (C(n, i) ways) and takes one of q - 1 other symbols in each.
Steps: running binomial C(n, i) updated by the exact step C(n,i) = C(n,i-1) (n-i+1) / i, divided by the gcd first to keep it an integer; power of q-1 and the sum with checked arithmetic.
Range and errors: `InvalidInput` for q < 2 or r > n; `Overflow`.

## singleton_bound
Calculates: q^(n-d+1), an upper bound on the size of a code.
Steps: validate q >= 2, n >= 1, 1 <= d <= n; the power by checked repeated multiplication.
Errors: `InvalidInput`, `Overflow`. Source: Singleton (1964), not read.

## hamming_bound
Calculates: floor(q^n / V(q, n, floor((d-1)/2))).
Steps: validate as above; q^n by checked powers; divide by `sphere_volume` at the packing radius.
Errors: `InvalidInput`, `Overflow`. Source: the sphere-packing argument of Hamming (1950); not read.

## gilbert_varshamov_bound
Calculates: ceil(q^n / V(q, n, d-1)).
Steps: validate; q^n; V at radius d - 1; quotient plus 1 when the remainder is not 0.
Errors: `InvalidInput`, `Overflow`. Source: Gilbert (1952), not read. The code does not use the Varshamov linear-code form.

## plotkin_bound
Calculates: the binary Plotkin bound in four cases.
Equation: d even, n < 2d: 2 floor(d / (2d - n)); d even, n = 2d: 4d; d odd, n < 2d + 1: 2 floor((d+1) / (2d + 1 - n)); d odd, n = 2d + 1: 4d + 4.
Errors: `InvalidInput` (n = 0 or d outside 1..=n), `NoValue` outside the four cases, `Overflow` when 2d does not fit `u32`. Source: Plotkin (1960), not read.

## griesmer_length
Calculates: the sum of ceil(d / q^i) for i = 0..k-1.
Steps: for each i, add d / q^i plus 1 when it does not divide; the power saturates in `u128`; the total converts to `u64`.
Errors: `InvalidInput` for q < 2, k = 0 or d = 0; `Overflow`. Source: Griesmer (1960), not read.

## Large dimension

`griesmer_length` stops summing at the first power `q^i >= d`, where every later term is 1, and adds the count of the remaining terms. The result is the same for every input that finished before; the time no longer grows with `k` once `q^i >= d`.
