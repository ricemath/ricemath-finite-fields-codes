//! The bounded-distance decoder of the Reed-Solomon codes over GF(p) of the module
//! `reed_solomon`: Berlekamp-Massey, Chien search and Forney's formula.
//!
//! Status: planned. Row `REED-SOLOMON-DECODE` writes this module and its test file
//! `tests/rs_decode.rs`, and sets `status: implemented` in `spec/rs_decode.yaml`. It needs the
//! module `reed_solomon` (its row is a dependency). Nothing else is in this file yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the routes):
//!
//! ```text
//! pub fn rs_decode(field: Fp, n: usize, k: usize, alpha: u32, word: &[u32], out: &mut [u32]) -> Result<usize, Error>
//! ```
//!
//! Result: the codeword within Hamming distance `t = floor((n - k) / 2)` of `word` (unique when
//! it exists) in `out[..n]` (`out[n..]` zero), and the number of symbols that differ. When no
//! codeword is that close: `Error::DecodingFailure`. The inputs and their checks are those of
//! `rs_syndromes` (`crate::reed_solomon::check_code`, then `word`, then `out` at least `n`).
//!
//! Method:
//!
//! ```text
//! S_j = rs_syndromes(word), j = 1..=n-k. All zero: out = word, return 0.
//! Berlekamp-Massey over GF(p) on S_1..S_(n-k): Lambda = 1, B = 1, L = 0, m = 1, b = 1;
//!     for i = 0..n-k-1: d = S_(i+1) + sum_{j=1..=L} Lambda_j S_(i+1-j); if d = 0: m += 1;
//!     else T = Lambda, Lambda = Lambda - (d / b) x^m B; if 2L <= i: L = i + 1 - L, B = T,
//!     b = d, m = 1; else m += 1.
//! Fail (DecodingFailure) when L > t or deg Lambda != L.
//! Chien search: the positions i in 0..n with Lambda(alpha^(-i)) = 0 (alpha^(-i) = alpha^(n-i));
//!     fail when their number is not L.
//! Forney: Omega = S(x) Lambda(x) mod x^(n-k) with S(x) = sum_{j=0..n-k-1} S_(j+1) x^j;
//!     e_i = -Omega(X^-1) / Lambda'(X^-1), X^-1 = alpha^(-i); fail when Lambda'(X^-1) = 0;
//!     c_i = w_i - e_i.
//! Check: the syndromes of c are all zero (else fail). Return the number of positions.
//! ```
