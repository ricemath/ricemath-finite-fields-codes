//! The square-free factorization and the distinct-degree factorization of a polynomial over
//! GF(p): the first two stages of factoring.
//!
//! The specification is in `spec/sqfree.yaml` and the tests are in `tests/sqfree.rs`.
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
use crate::{Error, Factor, Fp};

// Distinct positive labels require degree at least 1 + ... + r. Since 1 + ... + 11
// exceeds MAX_DEGREE = 64, eleven slots suffice for either kind of part list.
const PART_CAPACITY: usize = 11;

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

fn add_part(field: Fp, parts: &mut [Factor], g: &Buf, label: usize) -> Result<(), Error> {
    let multiplicity = u32::try_from(label).map_err(|_| overflow())?;
    let slot = parts
        .iter_mut()
        .find(|s| s.len == 0 || s.multiplicity == multiplicity)
        .ok_or_else(overflow)?;
    let product = if slot.len == 0 {
        *g
    } else {
        mul_buf(field, &Buf::from_slice(slot.poly()), g)?
    };
    slot.len = product.len();
    slot.multiplicity = multiplicity;
    for (i, dst) in slot.coeffs.iter_mut().enumerate() {
        *dst = product.coeff(i);
    }
    Ok(())
}

fn write_parts(parts: &mut [Factor], out: &mut [Factor]) -> Result<usize, Error> {
    let count = parts.iter().filter(|g| g.len > 1).count();
    check_room("out", out, count)?;
    parts.sort_unstable_by_key(|g| g.multiplicity);
    out.fill(Factor::EMPTY);
    for (dst, src) in out.iter_mut().zip(parts.iter().filter(|g| g.len > 1)) {
        *dst = *src;
    }
    Ok(count)
}

/// Separates polynomial factors according to how often they repeat. Use it as the first stage
/// when splitting a polynomial into irreducible pieces.
///
/// Factors `f` into monic, pairwise coprime square-free parts, sorted by multiplicity.
/// The leading coefficient times the product of the powered parts equals `f`.
/// Coefficients must be below `p`, the degree at most `MAX_DEGREE`, and `f` nonzero.
/// Constants give no parts. Unused output entries are set to `Factor::EMPTY`.
///
/// # Usage
///
/// Splits repeated factors apart; for the irreducible factors use [`factor`](crate::factor()).
/// `f`: coefficients below `p`, lowest degree first, degree at most `MAX_DEGREE` (64), not zero.
/// `out` holds one entry per part; `multiplicity` is the exponent of the part.
/// Common mistakes: coefficients highest degree first, or expecting each part to be irreducible
/// or the leading coefficient to be returned.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `f`: zero, degree above 64, or a coefficient not below `p`.
/// - [`Error::BufferTooSmall`] `out`: fewer entries than there are parts.
/// - [`Error::Overflow`]: a degree or multiplicity does not fit.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{squarefree_factorization, Factor, Fp};
/// // (x + 2) (x + 1)^2 over GF(5).
/// let mut out = [Factor::EMPTY; 2];
/// assert_eq!(squarefree_factorization(Fp::new(5)?, &[2, 0, 4, 1], &mut out)?, 2);
/// assert_eq!((out[0].poly(), out[0].multiplicity), (&[2, 1][..], 1));
/// assert_eq!((out[1].poly(), out[1].multiplicity), (&[1, 1][..], 2));
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// - [`distinct_degree_factorization`]: the next stage, on a square-free part.
/// - [`factor`](crate::factor()): the complete factorization into irreducibles.
/// - [`Factor::poly`]: the coefficients of one entry.
///
/// Reading aid: [Finite-field polynomial factorization](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields).
///
/// # References
/// - Method: `docs/methods/sqfree.md#squarefree_factorization`.
/// - algorithm: `von zur Gathen and Gerhard 2013`, locator missing, not read.
pub fn squarefree_factorization(field: Fp, f: &[u32], out: &mut [Factor]) -> Result<usize, Error> {
    let mut f = monic_buf(field, &check_nonzero("f", field, f)?);
    let mut parts = [Factor::EMPTY; PART_CAPACITY];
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
                add_part(field, &mut parts, &z, index)?;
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
    write_parts(&mut parts, out)
}

/// Groups a polynomial’s irreducible factors by their degree without splitting each group
/// completely. Use it after removing repeated factors.
///
/// Groups a square-free `f` into monic products of irreducibles of equal degree.
/// Parts are sorted by irreducible degree, stored in `multiplicity`.
/// Coefficients must be below `p`, the degree at most `MAX_DEGREE`, and `f` nonzero.
/// Constants give no parts. Unused output entries are set to `Factor::EMPTY`.
///
/// # Usage
///
/// Groups the irreducible factors of a square-free `f` by degree; first use
/// [`squarefree_factorization`] if `f` may have repeated factors. `f`: coefficients below `p`,
/// lowest degree first, degree at most `MAX_DEGREE` (64), not zero.
/// `multiplicity` is the irreducible degree `d` of a part, not an exponent.
/// Common mistake: passing an `f` with a repeated factor.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `f`: zero, degree above 64, a coefficient not below `p`, or not
///   square-free.
/// - [`Error::BufferTooSmall`] `out`: fewer entries than there are parts.
/// - [`Error::Overflow`]: a degree does not fit.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{distinct_degree_factorization, Factor, Fp};
/// // x^4 + x = (x^2 + x) (x^2 + x + 1) over GF(2).
/// let mut out = [Factor::EMPTY; 2];
/// assert_eq!(distinct_degree_factorization(Fp::new(2)?, &[0, 1, 0, 0, 1], &mut out)?, 2);
/// assert_eq!((out[0].poly(), out[0].multiplicity), (&[0, 1, 1][..], 1));
/// assert_eq!((out[1].poly(), out[1].multiplicity), (&[1, 1, 1][..], 2));
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// - [`squarefree_factorization`]: the stage before, by exponent.
/// - [`equal_degree_factorization`](crate::equal_degree_factorization): splits one part.
/// - [`factor`](crate::factor()): all stages at once.
///
/// Reading aid: [Finite-field polynomial factorization](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields).
///
/// # References
/// - Method: `docs/methods/sqfree.md#distinct_degree_factorization`.
/// - algorithm: `von zur Gathen and Gerhard 2013`, locator missing, not read.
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
    let mut parts = [Factor::EMPTY; PART_CAPACITY];
    let x = Buf::from_slice(&[0, 1]);
    let mut h = div_rem_buf(field, &x, &f).map_or(Buf::ZERO, |(_, r)| r);
    let mut d = 0;
    while f.degree().unwrap_or(0) >= 2 * (d + 1) {
        d += 1;
        h = pow_mod_buf(field, &h, u64::from(field.modulus()), &f)?;
        let g = gcd_buf(field, &sub_buf(field, &h, &x), &f);
        if g.len() > 1 {
            add_part(field, &mut parts, &g, d)?;
            f = quotient(field, &f, &g)?;
            h = div_rem_buf(field, &h, &f).map_or(Buf::ZERO, |(_, r)| r);
        }
    }
    if let Some(degree) = f.degree().filter(|&degree| degree > 0) {
        add_part(field, &mut parts, &f, degree)?;
    }
    write_parts(&mut parts, out)
}
