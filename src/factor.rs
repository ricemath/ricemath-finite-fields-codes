//! The complete factorization of a polynomial over GF(p) into monic irreducible factors, and
//! its last stage, the equal-degree factorization (Cantor-Zassenhaus).
//!
//! The specification is in `spec/factor.yaml` and the tests are in `tests/factor.rs`.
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
//! Validation compares every factor list and error with the oracle exactly; there is no
//! numerical tolerance. Fixture row counts measure coverage, not a factorization result.
//! Denser fixtures may add rows while preserving the minimum value/error coverage checked
//! by `tests/factor.rs`; they do not change the canonical output for any existing input.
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

use crate::error::{check_room, invalid};
use crate::poly::{
    Buf, add_buf, check_nonzero, div_rem_buf, gcd_buf, monic_buf, mul_mod_buf, pow_mod_buf, sub_buf,
};
use crate::sqfree::{distinct_degree_factorization, squarefree_factorization};
use crate::{Error, Factor, Fp, MAX_DEGREE};

// Distinct positive multiplicities or degrees need at least 1 + ... + r degrees.
// Eleven labels already require degree 66, beyond MAX_DEGREE = 64.
const PART_CAPACITY: usize = 11;

fn overflow() -> Error {
    Error::Overflow {
        reason: "factorization capacity exceeded",
    }
}

fn entry(f: &Buf, multiplicity: u32) -> Factor {
    let mut g = Factor {
        len: f.len(),
        multiplicity,
        ..Factor::EMPTY
    };
    for (i, c) in g.coeffs.iter_mut().enumerate() {
        *c = f.coeff(i);
    }
    g
}

fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn trial(field: Fp, u: &Buf, d: usize, state: &mut u64) -> Result<Buf, Error> {
    let mut a = Buf::ZERO;
    for i in 0..u.len() - 1 {
        a.set(i, field.reduce(next(state)));
    }
    let mut b = if field.modulus() == 2 {
        Buf::ZERO
    } else {
        Buf::constant(1)
    };
    for i in 0..d {
        b = if field.modulus() == 2 {
            add_buf(field, &b, &a)
        } else {
            mul_mod_buf(field, &b, &a, u)?
        };
        if i + 1 < d {
            a = pow_mod_buf(field, &a, u64::from(field.modulus()), u)?;
        }
    }
    if field.modulus() != 2 {
        b = sub_buf(
            field,
            &pow_mod_buf(field, &b, u64::from((field.modulus() - 1) / 2), u)?,
            &Buf::constant(1),
        );
    }
    Ok(gcd_buf(field, &b, u))
}

fn split(
    field: Fp,
    h: &Buf,
    d: usize,
    state: &mut u64,
    parts: &mut [Factor],
    multiplicity: u32,
) -> Result<(), Error> {
    let mut stack = core::array::from_fn::<_, MAX_DEGREE, _>(|_| Factor::EMPTY);
    let mut count = 1;
    *stack.first_mut().ok_or_else(overflow)? = entry(h, 1);
    while count > 0 {
        count -= 1;
        let u = Buf::from_slice(stack.get(count).ok_or_else(overflow)?.poly());
        if u.len() - 1 == d {
            *parts.iter_mut().find(|g| g.len == 0).ok_or_else(overflow)? = entry(&u, multiplicity);
            continue;
        }
        let g = trial(field, &u, d, state)?;
        if g.len() > 1 && g.len() < u.len() {
            let (q, _) = div_rem_buf(field, &u, &g).ok_or_else(overflow)?;
            *stack.get_mut(count).ok_or_else(overflow)? = entry(&g, 1);
            count += 1;
            *stack.get_mut(count).ok_or_else(overflow)? = entry(&q, 1);
        } else {
            *stack.get_mut(count).ok_or_else(overflow)? = entry(&u, 1);
        }
        count += 1;
    }
    Ok(())
}

fn write(parts: &mut [Factor], out: &mut [Factor]) -> Result<usize, Error> {
    let count = parts.iter().filter(|g| g.len > 1).count();
    check_room("out", out, count)?;
    parts.sort_unstable_by(|a, b| {
        a.len
            .cmp(&b.len)
            .then_with(|| a.poly().iter().rev().cmp(b.poly().iter().rev()))
    });
    out.fill(Factor::EMPTY);
    for (dst, src) in out.iter_mut().zip(parts.iter().filter(|g| g.len > 1)) {
        *dst = *src;
    }
    Ok(count)
}

/// Splits a polynomial into irreducible pieces of one known degree. Use it after separating
/// repeated factors and grouping the factors by degree.
///
/// Splits a square-free polynomial into its monic irreducible factors of degree `d`.
/// Factors have multiplicity one and canonical degree/coefficient order; unused output is empty.
/// `f` must be nonzero, nonconstant, of degree at most `MAX_DEGREE`, with coefficients below `p`.
/// `d` must divide its degree, and every irreducible factor must have degree `d`.
///
/// # Usage
///
/// Supply a checked prime field, polynomial coefficients in ascending degree order,
/// and an output slice with room for every factor. The return value is the number
/// of populated entries; read their coefficients with [`Factor::poly`].
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `f` or `d`, [`Error::BufferTooSmall`]
/// for short `out`, or [`Error::Overflow`] if internal capacity is exceeded.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Factor, Fp, factor::equal_degree_factorization};
/// let mut out = [Factor::EMPTY; 2];
/// assert_eq!(equal_degree_factorization(Fp::new(2)?, &[0, 1, 1], 1, &mut out)?, 2);
/// assert_eq!(out[0].poly(), &[0, 1]);
/// assert_eq!(out[1].poly(), &[1, 1]);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// [`factor`] handles mixed degrees and repeated factors;
/// [`crate::sqfree::distinct_degree_factorization`] groups factors by degree.
///
/// Reading aid: [Finite-field polynomial factorization](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields).
///
/// # References
/// - Method: `docs/methods/factor.md#equal_degree_factorization`.
/// - algorithm: `Cantor and Zassenhaus 1981`, locator missing, not read.
/// - see-also: `von zur Gathen and Gerhard 2013`, locator missing, not read.
pub fn equal_degree_factorization(
    field: Fp,
    f: &[u32],
    d: usize,
    out: &mut [Factor],
) -> Result<usize, Error> {
    let f = check_nonzero("f", field, f)?;
    let degree = f.len() - 1;
    if degree == 0 {
        return Err(invalid("f", "must be nonconstant"));
    }
    if d == 0 || d > degree || degree % d != 0 {
        return Err(invalid("d", "must divide the degree of f"));
    }
    let mut groups = [Factor::EMPTY; PART_CAPACITY];
    let count = distinct_degree_factorization(field, f.as_slice(), &mut groups)?;
    if count != 1 || groups.first().map(|g| g.multiplicity) != u32::try_from(d).ok() {
        return Err(invalid("f", "all irreducible factors must have degree d"));
    }
    check_room("out", out, degree / d)?;
    let mut parts = core::array::from_fn::<_, MAX_DEGREE, _>(|_| Factor::EMPTY);
    split(field, &monic_buf(field, &f), d, &mut 0, &mut parts, 1)?;
    write(&mut parts, out)
}

/// Splits a polynomial into irreducible factors and counts each factor’s repetitions. Use it
/// when you need the complete factorization in a fixed order.
///
/// Factors nonzero `f` into monic irreducibles with multiplicities, in canonical order.
/// Their powered product times the leading coefficient rebuilds `f`; constants have no factors.
/// Coefficients must be below `p` and degree at most `MAX_DEGREE`. Unused output is empty.
///
/// # Usage
///
/// Supply a checked prime field, polynomial coefficients in ascending degree order,
/// and an output slice with room for every factor. The return value is the number
/// of populated entries; read their coefficients with [`Factor::poly`].
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `f`, [`Error::BufferTooSmall`] for
/// short `out`, or [`Error::Overflow`] if internal capacity is exceeded.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Factor, Fp, factor::factor};
/// let mut out = [Factor::EMPTY; 2];
/// assert_eq!(factor(Fp::new(2)?, &[1, 0, 1], &mut out)?, 1);
/// assert_eq!(out[0].poly(), &[1, 1]);
/// assert_eq!(out[0].multiplicity, 2);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// [`equal_degree_factorization`] splits factors of a known degree;
/// [`crate::sqfree::squarefree_factorization`] separates multiplicities.
///
/// Reading aid: [Finite-field polynomial factorization](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields).
///
/// # References
/// - Method: `docs/methods/factor.md#factor`.
/// - algorithm: `von zur Gathen and Gerhard 2013`, locator missing, not read.
/// - algorithm: `Cantor and Zassenhaus 1981`, locator missing, not read.
pub fn factor(field: Fp, f: &[u32], out: &mut [Factor]) -> Result<usize, Error> {
    let f = check_nonzero("f", field, f)?;
    let mut squarefree = [Factor::EMPTY; PART_CAPACITY];
    let count = squarefree_factorization(field, f.as_slice(), &mut squarefree)?;
    let mut parts = core::array::from_fn::<_, MAX_DEGREE, _>(|_| Factor::EMPTY);
    let mut state = 0;
    for g in squarefree.iter().take(count) {
        let mut groups = [Factor::EMPTY; PART_CAPACITY];
        let count = distinct_degree_factorization(field, g.poly(), &mut groups)?;
        for h in groups.iter().take(count) {
            let d = usize::try_from(h.multiplicity).map_err(|_| overflow())?;
            split(
                field,
                &Buf::from_slice(h.poly()),
                d,
                &mut state,
                &mut parts,
                g.multiplicity,
            )?;
        }
    }
    write(&mut parts, out)
}

#[cfg(test)]
mod mutation_tests {
    use super::{next, trial};
    use crate::{Fp, poly::Buf};

    #[test]
    fn prescribed_trial_sequence() {
        // Exact u64 arithmetic in design point C9, evaluated independently.
        let mut state = 0;
        assert_eq!(next(&mut state), 0xe220_a839_7b1d_cdaf);
        assert_eq!(next(&mut state), 0x6e78_9e6a_a1b9_65f4);
        assert_eq!(next(&mut state), 0x06c4_5d18_8009_454f);
    }

    #[test]
    fn trial_draws_only_coefficients_below_the_degree() {
        let field = Fp::new(5).unwrap();
        let u = Buf::from_slice(&[0, 4, 1]); // x(x - 1).
        let mut state = 0;
        let g = trial(field, &u, 1, &mut state).unwrap();
        assert_eq!(state, 0x3c6e_f372_fe94_f82a);
        // The first two draws are 0 and 0 modulo 5, so gcd(-1, u) = 1.
        assert_eq!(g.as_slice(), &[1]);
    }
}
