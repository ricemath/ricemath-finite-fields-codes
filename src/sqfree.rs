//! The square-free factorization and the distinct-degree factorization of a polynomial over
//! GF(p): the first two stages of factoring.
//!
//! Status: implemented. Row `SQUARE-FREE-AND-DISTINCT-DEGREE` writes this module and its test
//! file `tests/sqfree.rs`, and sets `status: implemented` in `spec/sqfree.yaml`.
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

use crate::error::{check_room, invalid};
use crate::poly::{
    Buf, check_nonzero, derivative_buf, div_rem_buf, gcd_buf, monic_buf, mul_buf, pow_mod_buf,
    sub_buf,
};
use crate::{Error, Factor, Fp, MAX_LEN};

fn overflow() -> Error {
    Error::Overflow {
        reason: "factor degree or multiplicity does not fit",
    }
}

fn quotient(field: Fp, a: &Buf, b: &Buf) -> Result<Buf, Error> {
    div_rem_buf(field, a, b)
        .map(|(q, _)| q)
        .ok_or_else(|| invalid("f", "zero divisor in factorization"))
}

fn root(field: Fp, f: &Buf) -> Result<Buf, Error> {
    let p = usize::try_from(field.modulus()).map_err(|_| overflow())?;
    let mut g = Buf::ZERO;
    for i in (0..f.len()).step_by(p) {
        g.set(i / p, f.coeff(i));
    }
    Ok(g)
}

fn write_parts(parts: &[Buf; MAX_LEN], out: &mut [Factor]) -> Result<usize, Error> {
    let count = parts.iter().filter(|g| g.len() > 1).count();
    check_room("out", out, count)?;
    out.fill(Factor::EMPTY);
    let mut slots = out.iter_mut();
    for (i, g) in parts.iter().enumerate().filter(|(_, g)| g.len() > 1) {
        if let Some(slot) = slots.next() {
            slot.multiplicity = u32::try_from(i).map_err(|_| overflow())?;
            slot.len = g.len();
            for (dst, src) in slot.coeffs.iter_mut().zip(g.as_slice()) {
                *dst = *src;
            }
        }
    }
    Ok(count)
}

/// Factors `f` into monic, pairwise coprime square-free parts, sorted by multiplicity.
/// The leading coefficient times the product of the powered parts equals `f`.
/// Coefficients must be below `p`, the degree at most `MAX_DEGREE`, and `f` nonzero.
/// Constants give no parts. Unused output entries are set to `Factor::EMPTY`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `f`, [`Error::BufferTooSmall`] for a short
/// `out`, or [`Error::Overflow`] if a degree or multiplicity cannot be represented.
///
/// # Example
///
/// ```
/// use ricemath_finite_fields_codes::{Factor, Fp, sqfree::squarefree_factorization};
/// let mut out = [Factor::EMPTY; 2];
/// assert_eq!(squarefree_factorization(Fp::new(2)?, &[1, 0, 1], &mut out)?, 1);
/// assert_eq!(out[0].poly(), &[1, 1]);
/// assert_eq!(out[0].multiplicity, 2);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
pub fn squarefree_factorization(field: Fp, f: &[u32], out: &mut [Factor]) -> Result<usize, Error> {
    let mut f = monic_buf(field, &check_nonzero("f", field, f)?);
    let mut parts = [Buf::ZERO; MAX_LEN];
    let mut k = 1_usize;
    while f.len() > 1 {
        let derivative = derivative_buf(field, &f);
        let mut c = gcd_buf(field, &f, &derivative);
        let mut w = quotient(field, &f, &c)?;
        let mut i = 1_usize;
        while w.len() > 1 {
            let y = gcd_buf(field, &w, &c);
            let z = quotient(field, &w, &y)?;
            if z.len() > 1 {
                let index = i.checked_mul(k).ok_or_else(overflow)?;
                let part = parts.get_mut(index).ok_or_else(overflow)?;
                *part = if part.is_zero() {
                    z
                } else {
                    mul_buf(field, part, &z)?
                };
            }
            i = i.checked_add(1).ok_or_else(overflow)?;
            w = y;
            c = quotient(field, &c, &y)?;
        }
        if c.len() < 2 {
            break;
        }
        f = root(field, &c)?;
        k = k
            .checked_mul(usize::try_from(field.modulus()).map_err(|_| overflow())?)
            .ok_or_else(overflow)?;
    }
    write_parts(&parts, out)
}

/// Groups a square-free `f` into monic products of irreducibles of equal degree.
/// Parts are sorted by irreducible degree, stored in `multiplicity`.
/// Coefficients must be below `p`, the degree at most `MAX_DEGREE`, and `f` nonzero.
/// Constants give no parts. Unused output entries are set to `Factor::EMPTY`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid or non-square-free `f`,
/// [`Error::BufferTooSmall`] for a short `out`, or [`Error::Overflow`] for an unrepresentable
/// degree.
///
/// # Example
///
/// ```
/// use ricemath_finite_fields_codes::{Factor, Fp, sqfree::distinct_degree_factorization};
/// let mut out = [Factor::EMPTY; 2];
/// assert_eq!(distinct_degree_factorization(Fp::new(2)?, &[1, 1, 1], &mut out)?, 1);
/// assert_eq!(out[0].poly(), &[1, 1, 1]);
/// assert_eq!(out[0].multiplicity, 2);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
pub fn distinct_degree_factorization(
    field: Fp,
    f: &[u32],
    out: &mut [Factor],
) -> Result<usize, Error> {
    let mut f = check_nonzero("f", field, f)?;
    if f.len() > 1 && gcd_buf(field, &f, &derivative_buf(field, &f)).len() > 1 {
        return Err(invalid("f", "must be square-free"));
    }
    f = monic_buf(field, &f);
    let mut parts = [Buf::ZERO; MAX_LEN];
    let x = Buf::from_slice(&[0, 1]);
    let mut h = div_rem_buf(field, &x, &f).map_or(Buf::ZERO, |(_, r)| r);
    let mut d = 0;
    while f.degree().unwrap_or(0) >= 2 * (d + 1) {
        d += 1;
        h = pow_mod_buf(field, &h, u64::from(field.modulus()), &f)?;
        let g = gcd_buf(field, &sub_buf(field, &h, &x), &f);
        if g.len() > 1 {
            *parts.get_mut(d).ok_or_else(overflow)? = g;
            f = quotient(field, &f, &g)?;
            h = div_rem_buf(field, &h, &f).map_or(Buf::ZERO, |(_, r)| r);
        }
    }
    if let Some(degree) = f.degree().filter(|&degree| degree > 0) {
        *parts.get_mut(degree).ok_or_else(overflow)? = f;
    }
    write_parts(&parts, out)
}
