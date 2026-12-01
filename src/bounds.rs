//! Bounds on the size `A_q(n, d)` of a code of length `n` and minimum distance `d` over an
//! alphabet of `q` symbols, the Hamming-sphere volume, and the Griesmer bound on the length of
//! a linear code.
//!
//! Status: planned. Row `CODE-SIZE-BOUNDS` writes this module and its test file
//! `tests/bounds.rs`, and sets `status: implemented` in `spec/bounds.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the routes):
//!
//! ```text
//! pub fn sphere_volume(q: u32, n: u32, r: u32) -> Result<u128, Error>
//! pub fn singleton_bound(q: u32, n: u32, d: u32) -> Result<u128, Error>
//! pub fn hamming_bound(q: u32, n: u32, d: u32) -> Result<u128, Error>
//! pub fn gilbert_varshamov_bound(q: u32, n: u32, d: u32) -> Result<u128, Error>
//! pub fn plotkin_bound(n: u32, d: u32) -> Result<u128, Error>
//! pub fn griesmer_length(q: u32, k: u32, d: u64) -> Result<u64, Error>
//! ```
//!
//! Values (exact integers; `Error::Overflow` when a value does not fit the return type):
//!
//! ```text
//! sphere_volume            V_q(n, r) = sum_{i=0..=r} C(n, i) (q - 1)^i   (C(n, i) in u128)
//! singleton_bound          q^(n - d + 1)                                  (upper bound)
//! hamming_bound            floor(q^n / V_q(n, floor((d - 1) / 2)))         (upper bound)
//! gilbert_varshamov_bound  ceil(q^n / V_q(n, d - 1))                       (lower bound: a code
//!                          of this size exists)
//! plotkin_bound (q = 2)    d even, 2d > n: 2 floor(d / (2d - n)); d even, n = 2d: 4d;
//!                          d odd, 2d + 1 > n: 2 floor((d + 1) / (2d + 1 - n)); d odd,
//!                          n = 2d + 1: 4d + 4; else Error::NoValue (the bound needs n <= 2d
//!                          or n <= 2d + 1)
//! griesmer_length          sum_{i=0..k-1} ceil(d / q^i): the least length of a linear
//!                          [n, k, d] code over GF(q) allowed by the bound (a term is 1 once
//!                          q^i >= d; form q^i in u128 with saturation, so no q^i overflows)
//! ```
//!
//! `hamming_bound` and `gilbert_varshamov_bound` give `Overflow` when `q^n` is above
//! `u128::MAX` (checked first, after the inputs); `sphere_volume` when a term or the sum is.
//!
//! Inputs, checked first in the order of the arguments: `q >= 2` (else `InvalidInput` `"q"`);
//! `n >= 1` (`"n"`; not checked by `sphere_volume`, where `n = 0` is valid); `d` in `1..=n`
//! (`"d"`); `r <= n` (`"r"`); `k >= 1` (`"k"`); for `griesmer_length` `d >= 1` (`"d"`).
//! `plotkin_bound` checks `n` and `d` only.
