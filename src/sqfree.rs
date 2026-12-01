//! The square-free factorization and the distinct-degree factorization of a polynomial over
//! GF(p): the first two stages of factoring.
//!
//! Status: planned. Row `SQUARE-FREE-AND-DISTINCT-DEGREE` writes this module and its test file
//! `tests/sqfree.rs`, and sets `status: implemented` in `spec/sqfree.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the routes):
//!
//! ```text
//! pub fn squarefree_factorization(field: Fp, f: &[u32], out: &mut [Factor]) -> Result<usize, Error>
//! pub fn distinct_degree_factorization(field: Fp, f: &[u32], out: &mut [Factor]) -> Result<usize, Error>
//! ```
//!
//! Results (type `crate::Factor`; each polynomial monic and of degree at least 1; the function
//! returns the count `c`, fills `out[..c]` and sets `out[c..]` to `Factor::EMPTY`):
//! `squarefree_factorization`: the parts `g_i` with `multiplicity = i`, for each `i` with
//! `deg g_i >= 1`, ascending in `i`, where `f = lead(f) prod g_i^i` and each `g_i` is
//! square-free and the parts are pairwise coprime. `distinct_degree_factorization`: for a
//! square-free `f`, the parts `h_d` = the product of all monic irreducible factors of degree
//! `d`, with `multiplicity = d` (the degree of each irreducible factor in that part, not an
//! exponent), ascending in `d`. A constant `f` gives no part (count 0).
//!
//! Inputs, checked first: `f` every coefficient below `p`, degree at most `MAX_DEGREE`, not
//! the zero polynomial (`crate::poly::check_nonzero`, name `"f"`); for the distinct-degree
//! factorization a non-constant `f` must be square-free: `gcd(f, f') = 1` (else `InvalidInput`
//! `"f"`); `out` long enough for the count (`BufferTooSmall` `"out"` with the count).
//!
//! Method (use `crate::poly::{Buf, gcd_buf, div_rem_buf, derivative_buf, mul_buf, monic_buf,
//! pow_mod_buf, sub_buf}`):
//!
//! ```text
//! square-free, run(F, k) with F monic: if deg F < 1 stop. D = F'. If D = 0: F = G(x^p);
//!     G = the coefficients of F at the indices 0, p, 2p, ... (in GF(p), c^(1/p) = c);
//!     run(G, k p). Else C = gcd(F, D), W = F / C, i = 1; while deg W >= 1: Y = gcd(W, C),
//!     Z = W / Y; if deg Z >= 1: part[i k] = part[i k] * Z; i = i + 1; W = Y; C = C / Y.
//!     Then if deg C >= 1: run(C^(1/p), k p) with C^(1/p) as above. Start: run(f / lead f, 1).
//! distinct-degree: F = f monic, h = x mod F, d = 0; while deg F >= 2 (d + 1): d = d + 1,
//!     h = h^p mod F, g = gcd(h - x, F); if deg g >= 1: part (g, d), F = F / g, h = h mod F.
//!     At the end, if deg F >= 1: part (F, deg F).
//! ```
