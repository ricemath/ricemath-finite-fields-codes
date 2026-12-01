//! The complete factorization of a polynomial over GF(p) into monic irreducible factors, and
//! its last stage, the equal-degree factorization (Cantor-Zassenhaus).
//!
//! Status: planned. Row `FACTOR-EQUAL-DEGREE-AND-FULL` writes this module and its test file
//! `tests/factor.rs`, and sets `status: implemented` in `spec/factor.yaml`. It needs the module
//! `sqfree` (its row is a dependency). Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the routes):
//!
//! ```text
//! pub fn equal_degree_factorization(field: Fp, f: &[u32], d: usize, out: &mut [Factor]) -> Result<usize, Error>
//! pub fn factor(field: Fp, f: &[u32], out: &mut [Factor]) -> Result<usize, Error>
//! ```
//!
//! Results (type `crate::Factor`; the function returns the count `c`, fills `out[..c]` and sets
//! `out[c..]` to `Factor::EMPTY`): the distinct monic irreducible factors with their
//! multiplicity (`multiplicity = 1` for the equal-degree factorization), so that
//! `f = lead(f) prod g^multiplicity`. Order: by degree, then by the integer `sum_{i<deg} c_i p^i`
//! of the lower coefficients (compare from the coefficient of `x^(deg-1)` down to `x^0`). The
//! order makes the result independent of the trial polynomials. A constant `f` has no factor.
//!
//! Inputs, checked first: `f` every coefficient below `p`, degree at most `MAX_DEGREE`, not
//! zero (`crate::poly::check_nonzero`, `"f"`); for the equal-degree factorization also
//! `deg f >= 1` (`"f"`), then `d` in `1..=deg f` with `d | deg f` (`"d"`), then `f` square-free
//! with all irreducible factors of degree `d`: `distinct_degree_factorization` of `f` is one
//! part with `multiplicity = d` (else `InvalidInput` `"f"`); `out` long enough
//! (`BufferTooSmall` `"out"` with the count).
//!
//! Method (use `crate::sqfree` and `crate::poly::{Buf, gcd_buf, div_rem_buf, mul_mod_buf,
//! pow_mod_buf, add_buf, sub_buf}`):
//!
//! ```text
//! factor: for each square-free part (g, i) of squarefree_factorization(f), for each part
//!     (h, d) of distinct_degree_factorization(g), split h by the equal-degree method; each
//!     factor gets multiplicity i. Sort as above.
//! equal-degree split of a monic square-free h whose irreducible factors all have degree d:
//!     keep a stack of unsplit parts (start: [h]). Pop a part u; if deg u = d it is a factor.
//!     Else take the trial polynomial a with the coefficients c_i = z_i mod p, i < deg u, where
//!     z_1, z_2, ... is one splitmix64 sequence for the whole call (state 0; each step:
//!     state += 0x9E3779B97F4A7C15, z = state, z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9,
//!     z = (z ^ (z >> 27)) * 0x94D049BB133111EB, z = z ^ (z >> 31), all wrapping in u64);
//!     a fixed sequence of small trial polynomials (x, x + 1, ...) can fail to split a
//!     structured part over GF(2) for a very long time. Compute s = T(a) with
//!     p odd: T(a) = a^((p^d - 1)/2) - 1 mod u, formed without p^d as
//!            b = prod_{i<d} a^(p^i) (each a^(p^i) from the last by pow_mod with e = p), then
//!            b^((p - 1)/2) - 1;
//!     p = 2: T(a) = a + a^2 + a^4 + ... + a^(2^(d-1)) mod u;
//!     g = gcd(s, u); if 1 <= deg g < deg u push g and u / g, else push u again. Stop when the
//!     stack is empty. (The sort makes the result independent of the trial polynomials.)
//! ```
