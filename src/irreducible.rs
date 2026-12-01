//! Irreducible and primitive polynomials over GF(p): the tests, the order of `x`, and the
//! first such polynomial of a degree.
//!
//! Status: planned. Row `IRREDUCIBLE-AND-PRIMITIVE-TESTS` writes this module and its test file
//! `tests/irreducible.rs`, and sets `status: implemented` in `spec/irreducible.yaml`. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the routes):
//!
//! ```text
//! pub fn is_irreducible(field: Fp, f: &[u32]) -> Result<bool, Error>
//! pub fn order_of_x(field: Fp, f: &[u32]) -> Result<u64, Error>
//! pub fn is_primitive(field: Fp, f: &[u32]) -> Result<bool, Error>
//! pub fn first_irreducible(field: Fp, m: usize, out: &mut [u32]) -> Result<usize, Error>
//! pub fn first_primitive(field: Fp, m: usize, out: &mut [u32]) -> Result<usize, Error>
//! ```
//!
//! Inputs, checked first (helpers `crate::poly::check_poly`, `crate::error::invalid`): `f`
//! every coefficient below `p`, degree `1..=MAX_DEGREE` (else `InvalidInput` `"f"`; `f` need
//! not be monic: the tests use `f / lead(f)`); `m` in `1..=MAX_DEGREE` (`"m"`); `out` at least
//! `m + 1` entries (`BufferTooSmall` `"out"`; the functions return `m + 1` and zero `out[m+1..]`).
//!
//! Method (use `crate::poly::{Buf, pow_mod_buf, sub_buf, gcd_buf, monic_buf}` and the
//! crate-internal `crate::field::{distinct_prime_factors, MAX_PRIME_FACTORS}`):
//!
//! ```text
//! is_irreducible (Rabin): n = deg f, F = f monic, h_k = x^(p^k) mod F, computed as h_0 = x mod F
//!     and h_k = h_(k-1)^p mod F (pow_mod with e = p; no p^k is formed). f is irreducible
//!     exactly when h_n = x mod F and gcd(h_(n/q) - x, F) = 1 for each prime q dividing n.
//! order_of_x: f(0) = 0 -> InvalidInput "f"; not irreducible -> InvalidInput "f";
//!     N = p^m - 1 above u64::MAX (checked_pow) -> Overflow; else e = N, and for each prime q of
//!     N: while q | e and x^(e/q) = 1 mod F: e = e / q. Return e.
//! is_primitive: f(0) = 0 or not irreducible -> false; p^m - 1 above u64::MAX -> Overflow;
//!     else order_of_x(f) = p^m - 1. (Degree 1: x + c is primitive when -c is a primitive root.)
//! first_irreducible / first_primitive: the first monic f = x^m + sum_{i<m} c_i x^i of degree m
//!     that passes the test, in this order: first by the height h = max_i c_i (h = 0, 1, ...,
//!     p - 1), then, within one height, by the integer N = sum c_i p^i (that is, count the
//!     digit vectors (c_0, ..., c_(m-1)) in base h + 1 with c_(m-1) most significant and keep
//!     those with max c_i = h). For p = 2 this is the plain order N = 0, 1, 2, ... A plain
//!     N order for a large p tests all p constants first (x^4 + c is never irreducible when
//!     p = 3 mod 4), so it does not end in time.
//!     first_primitive gives Overflow when p^m - 1 is above u64::MAX, before the search.
//! ```
