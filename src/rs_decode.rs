//! The bounded-distance decoder of the Reed-Solomon codes over GF(p) of the module
//! `reed_solomon`: Berlekamp-Massey, Chien search and Forney's formula.
//!
//! Status: implemented. Row `REED-SOLOMON-DECODE` writes this module and its test file
//! `tests/rs_decode.rs`, and sets `status: implemented` in `spec/rs_decode.yaml`. It needs the
//! module `reed_solomon` (its row is a dependency).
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

use crate::error::{Error, check_room, invalid};
use crate::field::Fp;
use crate::poly::{Buf, derivative_buf, eval_buf, mul_buf};
use crate::reed_solomon::{check_code, rs_syndromes};
use crate::types::MAX_DEGREE;

/// Finds the locator polynomial and its recurrence length by Berlekamp-Massey.
fn locator(field: Fp, syndromes: &Buf, count: usize) -> Result<(Buf, usize), Error> {
    seeded_locator(field, syndromes, count, Buf::constant(1), 0)
}

/// Starts the syndrome recurrence at the known erasure locator.
fn seeded_locator(
    field: Fp,
    syndromes: &Buf,
    count: usize,
    mut lambda: Buf,
    erased: usize,
) -> Result<(Buf, usize), Error> {
    let mut previous = lambda;
    let (mut length, mut shift, mut last) = (erased, 1, 1);
    for i in erased..count {
        let mut discrepancy = syndromes.coeff(i);
        for j in 1..=length {
            discrepancy = field.add(
                discrepancy,
                field.mul(lambda.coeff(j), syndromes.coeff(i - j)),
            );
        }
        if discrepancy == 0 {
            shift += 1;
            continue;
        }
        let saved = lambda;
        let scale = field.div(discrepancy, last)?;
        for j in 0..previous.len() {
            let degree = j + shift;
            lambda.set(
                degree,
                field.sub(lambda.coeff(degree), field.mul(scale, previous.coeff(j))),
            );
        }
        if 2 * length <= i + erased {
            length = i + 1 + erased - length;
            previous = saved;
            last = discrepancy;
            shift = 1;
        } else {
            shift += 1;
        }
    }
    Ok((lambda, length))
}

/// Decodes a Reed-Solomon word to the unique codeword within distance
/// `floor((n - k) / 2)`. Writes its `n` symbols to `out`, zeros the remaining
/// entries, and returns the number of corrected symbols.
///
/// Inputs are checked in order: `n` in `2..=64`, `k` in `1..n`, `alpha`
/// nonzero modulo `p` with order exactly `n`, `word` of exactly `n` symbols
/// below `p`, then `out` of at least `n` entries.
///
/// # Usage
///
/// Use the same field, length, dimension and evaluation element as the encoder.
/// Supply the received symbols in ascending coefficient order and an output
/// slice of at least `n` entries. On success it contains the corrected codeword;
/// the return value counts the corrected symbols.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `n`, `k`, `alpha`, or `word`;
/// [`Error::BufferTooSmall`] for `out`; [`Error::DecodingFailure`] when no
/// codeword lies within the correction radius. Checked polynomial arithmetic
/// can return [`Error::Overflow`].
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::Fp;
/// let mut out = [9; 6];
/// let errors = ricemath_finite_fields_codes::rs_decode::rs_decode(
///     Fp::new(7).unwrap(), 6, 2, 3, &[1, 0, 0, 0, 0, 0], &mut out,
/// ).unwrap();
/// assert_eq!((errors, out), (1, [0; 6]));
/// ```
///
/// # See also
///
/// [`crate::reed_solomon::rs_encode`] creates systematic codewords;
/// [`crate::reed_solomon::rs_syndromes`] computes their syndrome values.
pub fn rs_decode(
    field: Fp,
    n: usize,
    k: usize,
    alpha: u32,
    word: &[u32],
    out: &mut [u32],
) -> Result<usize, Error> {
    check_code(field, n, k, alpha)?;
    if word.len() != n {
        return Err(invalid("word", "wrong number of symbols"));
    }
    if word.iter().any(|&c| c >= field.modulus()) {
        return Err(invalid("word", "symbol not below p"));
    }
    check_room("out", out, n)?;
    let count = n - k;
    let mut syndrome_values = [0; MAX_DEGREE];
    rs_syndromes(field, n, k, alpha, word, &mut syndrome_values)?;
    let syndromes = Buf::from_slice(&syndrome_values);
    let mut corrected = Buf::from_slice(word);
    if syndromes.is_zero() {
        corrected.write_to("out", out)?;
        return Ok(0);
    }
    let (lambda, length) = locator(field, &syndromes, count)?;
    if length > count / 2 || lambda.degree() != Some(length) {
        return Err(Error::DecodingFailure);
    }
    let mut omega = mul_buf(field, &syndromes, &lambda)?;
    for i in (count..omega.len()).rev() {
        omega.set(i, 0);
    }
    let derivative = derivative_buf(field, &lambda);
    let inverse_alpha = field.inv(alpha)?;
    let mut root = 1;
    let mut roots = 0;
    for i in 0..n {
        if eval_buf(field, &lambda, root) == 0 {
            roots += 1;
            let denominator = eval_buf(field, &derivative, root);
            if denominator == 0 {
                return Err(Error::DecodingFailure);
            }
            let error = field.div(field.neg(eval_buf(field, &omega, root)), denominator)?;
            corrected.set(i, field.sub(corrected.coeff(i), error));
        }
        root = field.mul(root, inverse_alpha);
    }
    if roots != length {
        return Err(Error::DecodingFailure);
    }
    corrected.write_to("out", out)?;
    rs_syndromes(
        field,
        n,
        k,
        alpha,
        out.get(..n).unwrap_or(&[]),
        &mut syndrome_values,
    )?;
    if syndrome_values.iter().any(|&s| s != 0) {
        return Err(Error::DecodingFailure);
    }
    Ok(roots)
}

/// Corrects errors and known erasures when `2e + f <= n - k`, where `e` counts
/// changed positions outside the `f` erasures. Returns all changed positions.
/// Writes the codeword to the first `n` entries of `out` and zeros the rest.
///
/// # Usage
///
/// Supply distinct erased positions, including positions whose received symbol
/// may already be correct. Symbols, including erased symbols, must be below `p`.
/// An empty erasure slice gives the same result as [`rs_decode`].
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, rs_decode::rs_decode_erasures};
/// let mut out = [9; 6];
/// let changed = rs_decode_erasures(Fp::new(7)?, 6, 2, 3,
///     &[1, 2, 3, 4, 0, 0], &[0, 1, 2, 3], &mut out)?;
/// assert_eq!((changed, out), (4, [0; 6]));
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # Errors
///
/// Checks code parameters, `word` and `out` as [`rs_decode`], then returns
/// [`Error::InvalidInput`] for `erasures` if duplicated, outside `0..n`, or
/// longer than `n - k`. Returns [`Error::DecodingFailure`] if no codeword
/// satisfies the bound. Polynomial arithmetic can return [`Error::Overflow`].
///
/// # See also
///
/// [`rs_decode`], [`crate::reed_solomon::rs_encode`],
/// [`crate::reed_solomon::rs_syndromes`].
pub fn rs_decode_erasures(
    field: Fp,
    n: usize,
    k: usize,
    alpha: u32,
    word: &[u32],
    erasures: &[usize],
    out: &mut [u32],
) -> Result<usize, Error> {
    check_code(field, n, k, alpha)?;
    if word.len() != n {
        return Err(invalid("word", "wrong number of symbols"));
    }
    if word.iter().any(|&c| c >= field.modulus()) {
        return Err(invalid("word", "symbol not below p"));
    }
    check_room("out", out, n)?;
    let count = n - k;
    if erasures.len() > count
        || erasures
            .iter()
            .enumerate()
            .any(|(i, &v)| v >= n || erasures.iter().take(i).any(|&earlier| earlier == v))
    {
        return Err(invalid(
            "erasures",
            "must be distinct positions, count <= n-k",
        ));
    }
    if erasures.is_empty() {
        return rs_decode(field, n, k, alpha, word, out);
    }
    let mut gamma = Buf::constant(1);
    for &position in erasures {
        let exponent =
            u64::try_from(position).map_err(|_| Error::Overflow { reason: "position" })?;
        let mut factor = Buf::constant(1);
        factor.set(1, field.neg(field.pow(alpha, exponent)));
        gamma = mul_buf(field, &gamma, &factor)?;
    }
    let mut values = [0; MAX_DEGREE];
    rs_syndromes(field, n, k, alpha, word, &mut values)?;
    let syndromes = Buf::from_slice(&values);
    // The first discrepancy is coefficient f of Gamma*S: the modified syndromes.
    let (lambda, length) = seeded_locator(field, &syndromes, count, gamma, erasures.len())?;
    if 2 * length > count + erasures.len() || lambda.degree() != Some(length) {
        return Err(Error::DecodingFailure);
    }
    let mut omega = mul_buf(field, &syndromes, &lambda)?;
    for i in (count..omega.len()).rev() {
        omega.set(i, 0);
    }
    let derivative = derivative_buf(field, &lambda);
    let mut corrected = Buf::from_slice(word);
    let inverse = field.inv(alpha)?;
    let (mut root, mut roots, mut changed, mut errors) = (1, 0, 0, 0);
    for i in 0..n {
        if eval_buf(field, &lambda, root) == 0 {
            roots += 1;
            let denominator = eval_buf(field, &derivative, root);
            if denominator == 0 {
                return Err(Error::DecodingFailure);
            }
            let magnitude = field.div(field.neg(eval_buf(field, &omega, root)), denominator)?;
            corrected.set(i, field.sub(corrected.coeff(i), magnitude));
            if magnitude != 0 {
                changed += 1;
                if !erasures.contains(&i) {
                    errors += 1;
                }
            }
        }
        root = field.mul(root, inverse);
    }
    if roots != length || 2 * errors + erasures.len() > count {
        return Err(Error::DecodingFailure);
    }
    corrected.write_to("out", out)?;
    rs_syndromes(field, n, k, alpha, out.get(..n).unwrap_or(&[]), &mut values)?;
    if values.iter().any(|&s| s != 0) {
        return Err(Error::DecodingFailure);
    }
    Ok(changed)
}
