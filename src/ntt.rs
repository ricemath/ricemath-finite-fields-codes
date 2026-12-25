//! The number-theoretic transform: the discrete Fourier transform in the prime field GF(p), and
//! exact convolution through it.
//!
//! For a length `n` (a power of two that divides `p - 1`) and a primitive `n`-th root of unity
//! `w` in GF(p), the transform of `a` is `A[k] = sum over j of a[j] w^(j k) mod p`. Every value is an
//! exact integer. The functions work in place in caller buffers and allocate nothing.

use crate::error::{check_room, invalid};
use crate::{Error, Fp};

/// Checks the length `n` of `data` against the field: a power of two that divides `p - 1`.
fn check_length(field: Fp, n: usize) -> Result<u64, Error> {
    if n == 0 || !n.is_power_of_two() {
        return Err(invalid("data", "length must be a power of two"));
    }
    let n64 = u64::try_from(n).map_err(|_| invalid("data", "length is too large"))?;
    if (u64::from(field.modulus()) - 1) % n64 != 0 {
        return Err(invalid("data", "length does not divide p - 1"));
    }
    Ok(n64)
}

/// Checks that `root` is a primitive `n`-th root of unity: `root^n = 1` and `root^(n/2) = -1`
/// (for `n = 1`, `root = 1`).
fn check_root(field: Fp, n: u64, root: u32) -> Result<(), Error> {
    if root >= field.modulus() {
        return Err(invalid("root", "must be below the modulus"));
    }
    let ok = if n == 1 {
        root == 1
    } else {
        field.pow(root, n / 2) == field.neg(1)
    };
    if ok {
        Ok(())
    } else {
        Err(invalid(
            "root",
            "is not a primitive root of unity of the length",
        ))
    }
}

fn check_values(field: Fp, name: &'static str, data: &[u32]) -> Result<(), Error> {
    if data.iter().all(|&x| x < field.modulus()) {
        Ok(())
    } else {
        Err(invalid(name, "every value must be below the modulus"))
    }
}

fn bit_reverse(data: &mut [u32]) {
    let n = data.len();
    let mut j = 0_usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            data.swap(i, j);
        }
    }
}

/// The transform with the root `root`, input already checked.
fn transform(field: Fp, data: &mut [u32], n: u64, root: u32) {
    bit_reverse(data);
    let mut len = 2_usize;
    let mut step = n / 2;
    while len <= data.len() {
        let w_len = field.pow(root, step);
        for chunk in data.chunks_exact_mut(len) {
            let (lo, hi) = chunk.split_at_mut(len / 2);
            let mut w = 1_u32;
            for (x, y) in lo.iter_mut().zip(hi.iter_mut()) {
                let u = *x;
                let v = field.mul(*y, w);
                *x = field.add(u, v);
                *y = field.sub(u, v);
                w = field.mul(w, w_len);
            }
        }
        len <<= 1;
        step /= 2;
    }
}

/// Finds a primitive `n`-th root of unity in GF(p), for a power of two `n` that divides `p - 1`. Use it before [`ntt`].
///
/// The root is `g^((p - 1) / n)` for the least primitive root `g` of the field
/// ([`Fp::primitive_root`]). It is a valid `root` argument for [`ntt`] and [`intt`].
///
/// # Usage
///
/// Call it once for a field and a length, then pass the result to every transform of that
/// length. `n = 1` gives 1.
///
/// # Errors
///
/// `InvalidInput` named `"n"` when `n` is zero, not a power of two, or does not divide `p - 1`.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, ntt::ntt_root};
/// let f = Fp::new(17)?;
/// // 3 is a primitive root of 17, and 3^4 = 81 = 13 mod 17.
/// assert_eq!(ntt_root(f, 4)?, 13);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// - [`ntt`]: the transform that uses the root.
/// - [`Fp::primitive_root`]: the generator this function starts from.
///
/// Reading aid: [Discrete Fourier transform over a finite field](https://en.wikipedia.org/wiki/Discrete_Fourier_transform_over_a_ring).
///
/// # References
/// - Method: `docs/methods/ntt.md#ntt_root`.
pub fn ntt_root(field: Fp, n: usize) -> Result<u32, Error> {
    let n64 = check_length(field, n)
        .map_err(|_| invalid("n", "must be a power of two that divides p - 1"))?;
    let exponent = (u64::from(field.modulus()) - 1) / n64;
    Ok(field.pow(field.primitive_root(), exponent))
}

/// Replaces `data` by its number-theoretic transform: `A[k] = sum of data[j] * root^(j k) mod p`. Use it for exact transforms.
///
/// # Usage
///
/// `data` holds `n` values below `p`, with `n` a power of two that divides `p - 1`. `root` is a
/// primitive `n`-th root of unity: call [`ntt_root`] to find one. The result replaces `data`,
/// with no allocation.
///
/// # Errors
///
/// `InvalidInput` named `"data"` for a length that is zero, not a power of two or does not
/// divide `p - 1`, or a value not below `p`; named `"root"` for a root that is not a primitive
/// root of unity of that length.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, ntt::ntt};
/// let f = Fp::new(17)?;
/// let mut data = [1, 2, 3, 4];
/// ntt(f, &mut data, 4)?; // 4 has order 4 mod 17
/// assert_eq!(data, [10, 7, 15, 6]);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// - [`intt`]: the inverse.
/// - [`ntt_root`]: finds the root.
///
/// Reading aid: [Discrete Fourier transform over a finite field](https://en.wikipedia.org/wiki/Discrete_Fourier_transform_over_a_ring).
///
/// # References
/// - Method: `docs/methods/ntt.md#ntt`.
/// - algorithm: `Cooley and Tukey 1965`, locator missing, not read.
pub fn ntt(field: Fp, data: &mut [u32], root: u32) -> Result<(), Error> {
    let n = check_length(field, data.len())?;
    check_values(field, "data", data)?;
    check_root(field, n, root)?;
    transform(field, data, n, root);
    Ok(())
}

/// Replaces `data` by its inverse number-theoretic transform, so `intt` undoes [`ntt`] with the
/// same `root`. Use it to get values back.
///
/// # Usage
///
/// Pass the same root that you gave to [`ntt`] (not its inverse). The function uses the inverse
/// root and divides by `n` itself.
///
/// # Errors
///
/// The same as [`ntt`].
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, ntt::intt};
/// let f = Fp::new(17)?;
/// let mut data = [10, 7, 15, 6];
/// intt(f, &mut data, 4)?;
/// assert_eq!(data, [1, 2, 3, 4]);
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// - [`ntt`]: the forward transform.
///
/// Reading aid: [Discrete Fourier transform over a finite field](https://en.wikipedia.org/wiki/Discrete_Fourier_transform_over_a_ring).
///
/// # References
/// - Method: `docs/methods/ntt.md#intt`.
/// - see-also: `Cooley and Tukey 1965`, locator missing, not read.
/// - formula: `Lidl and Niederreiter 1997`, locator missing, not read.
pub fn intt(field: Fp, data: &mut [u32], root: u32) -> Result<(), Error> {
    let n = check_length(field, data.len())?;
    check_values(field, "data", data)?;
    check_root(field, n, root)?;
    let inverse = field.inv(root)?;
    transform(field, data, n, inverse);
    let n32 = u32::try_from(n).map_err(|_| invalid("data", "length is too large"))?;
    let scale = field.inv(n32)?;
    for x in data.iter_mut() {
        *x = field.mul(*x, scale);
    }
    Ok(())
}

/// Loads `a` and `b` into the two buffers (zero padded), transforms, multiplies pointwise and
/// transforms back. Both buffers have the length `n`.
fn convolve_into(
    field: Fp,
    a: &[u32],
    b: &[u32],
    out: &mut [u32],
    scratch: &mut [u32],
    root: u32,
) -> Result<(), Error> {
    for (slot, v) in out
        .iter_mut()
        .zip(a.iter().copied().chain(core::iter::repeat(0)))
    {
        *slot = v;
    }
    for (slot, v) in scratch
        .iter_mut()
        .zip(b.iter().copied().chain(core::iter::repeat(0)))
    {
        *slot = v;
    }
    ntt(field, out, root)?;
    ntt(field, scratch, root)?;
    for (x, y) in out.iter_mut().zip(scratch.iter()) {
        *x = field.mul(*x, *y);
    }
    intt(field, out, root)
}

/// The cyclic convolution of `a` and `b` mod p: `out[k] = sum of a[i] * b[j]` over `i + j = k mod n`. Use it for wrapped products.
///
/// # Usage
///
/// `a` and `b` both have the length `n`, a power of two that divides `p - 1`. `out` and
/// `scratch` are caller buffers of at least `n` values each; the result is in `out[..n]`.
/// `scratch` is overwritten. The function finds the root itself.
///
/// # Errors
///
/// `InvalidInput` named `"a"` or `"b"` for a length that is not `n`, not a power of two or does
/// not divide `p - 1`, or a value not below `p`. `BufferTooSmall` named `"out"` or `"scratch"`
/// with `n`.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, ntt::convolve_cyclic_mod};
/// let f = Fp::new(17)?;
/// let (mut out, mut scratch) = ([0; 2], [0; 2]);
/// convolve_cyclic_mod(f, &[1, 2], &[3, 4], &mut out, &mut scratch)?;
/// assert_eq!(out, [11, 10]); // 1*3 + 2*4 and 1*4 + 2*3
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// - [`convolve_mod`]: the linear convolution.
///
/// Reading aid: [Discrete Fourier transform over a finite field](https://en.wikipedia.org/wiki/Discrete_Fourier_transform_over_a_ring).
///
/// # References
/// - Method: `docs/methods/ntt.md#convolve_cyclic_mod`.
/// - formula: `von zur Gathen and Gerhard 2013`, locator missing, not read.
pub fn convolve_cyclic_mod(
    field: Fp,
    a: &[u32],
    b: &[u32],
    out: &mut [u32],
    scratch: &mut [u32],
) -> Result<(), Error> {
    let n = a.len();
    check_length(field, n)
        .map_err(|_| invalid("a", "length must be a power of two that divides p - 1"))?;
    if b.len() != n {
        return Err(invalid("b", "length must equal the length of a"));
    }
    check_values(field, "a", a)?;
    check_values(field, "b", b)?;
    check_room("out", out, n)?;
    check_room("scratch", scratch, n)?;
    let root = ntt_root(field, n)?;
    let (out, scratch) = (out.split_at_mut(n).0, scratch.split_at_mut(n).0);
    convolve_into(field, a, b, out, scratch, root)
}

/// The linear convolution of `a` and `b` mod p: the coefficients of the product polynomial. Use it for exact products.
///
/// # Usage
///
/// `a` and `b` are not empty, and `m = a.len() + b.len() - 1`. Let `n` be the least power of two
/// that is at least `m`; `n` must divide `p - 1`. `out` and `scratch` are caller buffers of at
/// least `n` values each. The product is in `out[..m]`; the values of `out[m..n]` are 0.
/// `scratch` is overwritten. The function returns `m`.
///
/// # Errors
///
/// `InvalidInput` named `"a"` or `"b"` for an empty input or a value not below `p`; named
/// `"n"` when the transform length does not divide `p - 1`. `BufferTooSmall` named `"out"` or
/// `"scratch"` with `n`. `Overflow` when the length does not fit.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::{Fp, ntt::convolve_mod};
/// let f = Fp::new(17)?;
/// let (mut out, mut scratch) = ([0; 4], [0; 4]);
/// let m = convolve_mod(f, &[1, 2], &[3, 4, 5], &mut out, &mut scratch)?;
/// assert_eq!(&out[..m], &[3, 10, 13, 10]); // (1 + 2x)(3 + 4x + 5x^2)
/// # Ok::<(), ricemath_finite_fields_codes::Error>(())
/// ```
///
/// # See also
///
/// - [`convolve_cyclic_mod`]: the cyclic convolution.
/// - [`poly::mul`](crate::poly::mul): the product of polynomials by the direct method.
///
/// Reading aid: [Discrete Fourier transform over a finite field](https://en.wikipedia.org/wiki/Discrete_Fourier_transform_over_a_ring).
///
/// # References
/// - Method: `docs/methods/ntt.md#convolve_mod`.
/// - formula: `von zur Gathen and Gerhard 2013`, locator missing, not read.
pub fn convolve_mod(
    field: Fp,
    a: &[u32],
    b: &[u32],
    out: &mut [u32],
    scratch: &mut [u32],
) -> Result<usize, Error> {
    if a.is_empty() {
        return Err(invalid("a", "must not be empty"));
    }
    if b.is_empty() {
        return Err(invalid("b", "must not be empty"));
    }
    check_values(field, "a", a)?;
    check_values(field, "b", b)?;
    let m = a
        .len()
        .checked_add(b.len())
        .and_then(|s| s.checked_sub(1))
        .ok_or(Error::Overflow {
            reason: "product length does not fit",
        })?;
    let n = m.checked_next_power_of_two().ok_or(Error::Overflow {
        reason: "transform length does not fit",
    })?;
    check_length(field, n).map_err(|_| invalid("n", "transform length must divide p - 1"))?;
    check_room("out", out, n)?;
    check_room("scratch", scratch, n)?;
    let root = ntt_root(field, n)?;
    let (out, scratch) = (out.split_at_mut(n).0, scratch.split_at_mut(n).0);
    convolve_into(field, a, b, out, scratch, root)?;
    Ok(m)
}
