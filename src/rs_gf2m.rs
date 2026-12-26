//! Reed-Solomon codes over the fields with `2^m` elements (`m` in 2..=16), for example the
//! 256-element field of bytes.
//!
//! The specification is in `docs/expansion/rs_gf2m.spec.yaml` and the tests are in `tests/rs_gf2m.rs`.
//!
//! An element is the integer `b` below `2^m`: bit `i` is the coefficient of `x^i` in the
//! residue class modulo the reduction polynomial. Addition is XOR. The element `alpha` is the
//! class of `x` and has multiplicative order `N = 2^m - 1` ([`Gf2m::new`] checks this).
//!
//! Symbol order (as in `reed_solomon` and `rs_decode`): a word of `n` symbols is
//! `c_0..c_(n-1)`, the coefficients of `c(x)`; **the highest power is the last entry of the
//! slice**. A systematic word has the `n - k` parity symbols first (`c_0..c_(n-k-1)`) and the
//! `k` message symbols after them. The generator is
//! `g(x) = prod_{i=0..parity-1} (x - alpha^(first_root + i))`, lowest coefficient first, and the
//! syndromes are `S_i = c(alpha^(first_root + i))`. Lengths: `n` in `2..=N`, so shortened
//! codes (`n < N`) are allowed. No function allocates; the caller gives the scratch memory.
//!
//! Method (from the equations only): the parity is the remainder of `m(x) x^parity` modulo
//! `g(x)`. The decoder builds the erasure locator `Gamma(x) = prod (1 + X_j x)` with
//! `X_j = alpha^(position)`, runs Berlekamp-Massey seeded with it, searches the roots of the
//! locator `Lambda` at `alpha^(-i)` over the used places `0..n` (a root count that differs
//! from `deg Lambda` is a failure), takes the values from Forney's formula
//! `e_j = X_j^(1 - first_root) Omega(X_j^-1) / Lambda'(X_j^-1)` with
//! `Omega = S Lambda mod x^parity`, and checks that the corrected word has all syndromes 0.

use crate::error::{Error, check_room, invalid};

/// The field with `2^m` elements, defined by a reduction polynomial for which `x` is primitive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gf2m {
    m: u32,
    polynomial: u32,
}

/// Carry-less product of two elements, reduced by `polynomial` (degree `m`, top bit set).
fn mul_raw(m: u32, polynomial: u32, a: u32, b: u32) -> u32 {
    let (mut a, mut b, mut r) = (a, b, 0);
    while b != 0 {
        if b & 1 == 1 {
            r ^= a;
        }
        b >>= 1;
        a <<= 1;
        if (a >> m) & 1 == 1 {
            a ^= polynomial;
        }
    }
    r
}

/// `a^e` by square and multiply (no check of the inputs).
fn pow_raw(m: u32, polynomial: u32, a: u32, mut e: u64) -> u32 {
    let (mut base, mut r) = (a, 1);
    while e != 0 {
        if e & 1 == 1 {
            r = mul_raw(m, polynomial, r, base);
        }
        base = mul_raw(m, polynomial, base, base);
        e >>= 1;
    }
    r
}

/// Reads entry `i` of `s`, zero outside the slice.
fn at(s: &[u16], i: usize) -> u16 {
    s.get(i).copied().unwrap_or(0)
}

/// Writes entry `i` of `s`; a write outside the slice is ignored.
fn put(s: &mut [u16], i: usize, v: u16) {
    if let Some(x) = s.get_mut(i) {
        *x = v;
    }
}

impl Gf2m {
    /// Builds the field with `2^m` elements and checks that `x` is a primitive element.
    /// Use it with the other methods of the field `Gf2m` in this module.
    ///
    /// `m` is in `2..=16`. `polynomial` has bit `m` set, no higher bit, and constant term 1; for
    /// `m = 8` the usual choice is `0x11D` (`x^8 + x^4 + x^3 + x^2 + 1`). The order of `x` must
    /// be `2^m - 1`: `x^N = 1` and `x^(N/q) != 1` for each prime `q` dividing `N`.
    ///
    ///
    /// # Usage
    ///
    /// Call it once for each code and pass the value to every other function.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for `m`, or for `polynomial` (wrong shape or `x` not primitive).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::rs_gf2m::Gf2m;
    /// let f = Gf2m::new(8, 0x11D).unwrap();
    /// assert_eq!(f.mul(2, 0x80), Ok(0x1D));
    /// assert!(Gf2m::new(8, 0x11B).is_err()); // x has order 51 there
    /// ```
    ///
    /// # See also
    ///
    /// [`rs2m_generator`] and [`rs2m_encode`].
    /// Reading aid: [Finite field arithmetic](https://en.wikipedia.org/wiki/Finite_field_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/rs_gf2m.md#gf2mnew`.
    pub fn new(m: usize, polynomial: u32) -> Result<Self, Error> {
        if !(2..=16).contains(&m) {
            return Err(invalid("m", "must be in 2..=16"));
        }
        let m = u32::try_from(m).map_err(|_| invalid("m", "too large"))?;
        if polynomial >> m != 1 || polynomial & 1 == 0 {
            return Err(invalid(
                "polynomial",
                "must have bit m set, no higher bit, and constant term 1",
            ));
        }
        let order = (1_u64 << m) - 1;
        if pow_raw(m, polynomial, 2, order) != 1 {
            return Err(invalid("polynomial", "x is not primitive"));
        }
        let (mut rest, mut q) = (order, 2_u64);
        while rest > 1 {
            if rest % q == 0 {
                while rest % q == 0 {
                    rest /= q;
                }
                if pow_raw(m, polynomial, 2, order / q) == 1 {
                    return Err(invalid("polynomial", "x is not primitive"));
                }
            }
            q += 1;
        }
        Ok(Self { m, polynomial })
    }

    /// The number `m` of bits of an element.
    /// Use it with the other methods of the field `Gf2m` in this module.
    ///
    /// # Usage
    ///
    /// Use it to size tables and symbols.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::rs_gf2m::Gf2m;
    /// let f = Gf2m::new(8, 0x11D).unwrap();
    /// assert_eq!(f.m(), 8);
    /// ```
    ///
    /// # See also
    ///
    /// [`Gf2m::new`].
    /// Reading aid: [Finite field arithmetic](https://en.wikipedia.org/wiki/Finite_field_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/rs_gf2m.md#gf2mm`.
    #[must_use]
    pub const fn m(self) -> usize {
        self.m as usize
    }

    /// The reduction polynomial with its top bit.
    /// Use it with the other methods of the field `Gf2m` in this module.
    ///
    /// # Usage
    ///
    /// Use it to store or print the field definition.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::rs_gf2m::Gf2m;
    /// let f = Gf2m::new(8, 0x11D).unwrap();
    /// assert_eq!(f.polynomial(), 0x11D);
    /// ```
    ///
    /// # See also
    ///
    /// [`Gf2m::new`].
    /// Reading aid: [Finite field arithmetic](https://en.wikipedia.org/wiki/Finite_field_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/rs_gf2m.md#gf2mpolynomial`.
    #[must_use]
    pub const fn polynomial(self) -> u32 {
        self.polynomial
    }

    /// The order `2^m - 1` of the multiplicative group, the longest code length.
    /// Use it with the other methods of the field `Gf2m` in this module.
    ///
    /// # Usage
    ///
    /// Use it as the longest code length `n`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::rs_gf2m::Gf2m;
    /// let f = Gf2m::new(8, 0x11D).unwrap();
    /// assert_eq!(f.order(), 255);
    /// ```
    ///
    /// # See also
    ///
    /// [`Gf2m::new`].
    /// Reading aid: [Finite field arithmetic](https://en.wikipedia.org/wiki/Finite_field_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/rs_gf2m.md#gf2morder`.
    #[must_use]
    pub const fn order(self) -> usize {
        (1_usize << self.m) - 1
    }

    fn check(self, name: &'static str, a: u16) -> Result<u32, Error> {
        if u32::from(a) >> self.m == 0 {
            Ok(u32::from(a))
        } else {
            Err(invalid(name, "must be below 2^m"))
        }
    }

    /// Sum of two elements (XOR).
    /// Use it with the other methods of the field `Gf2m` in this module.
    ///
    ///
    /// # Usage
    ///
    /// Use it for sums of symbols; the sum is XOR.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for `a` or `b` not below `2^m`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::rs_gf2m::Gf2m;
    /// let f = Gf2m::new(4, 0x13).unwrap();
    /// assert_eq!(f.add(0b1010, 0b0110), Ok(0b1100));
    /// ```
    ///
    /// # See also
    ///
    /// [`Gf2m::new`].
    /// Reading aid: [Finite field arithmetic](https://en.wikipedia.org/wiki/Finite_field_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/rs_gf2m.md#gf2madd`.
    pub fn add(self, a: u16, b: u16) -> Result<u16, Error> {
        self.check("a", a)?;
        self.check("b", b)?;
        Ok(a ^ b)
    }

    /// Product of two elements, without tables.
    /// Use it with the other methods of the field `Gf2m` in this module.
    ///
    ///
    /// # Usage
    ///
    /// Use it for single products; use `fill_tables` and `mul_tables` in loops.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for `a` or `b` not below `2^m`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::rs_gf2m::Gf2m;
    /// let f = Gf2m::new(8, 0x11D).unwrap();
    /// assert_eq!(f.mul(3, 7), Ok(9));
    /// ```
    ///
    /// # See also
    ///
    /// [`Gf2m::new`].
    /// Reading aid: [Finite field arithmetic](https://en.wikipedia.org/wiki/Finite_field_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/rs_gf2m.md#gf2mmul`.
    pub fn mul(self, a: u16, b: u16) -> Result<u16, Error> {
        let (a, b) = (self.check("a", a)?, self.check("b", b)?);
        Ok(self.mulu(a, b))
    }

    /// Product of two checked elements.
    fn mulu(self, a: u32, b: u32) -> u16 {
        u16::try_from(mul_raw(self.m, self.polynomial, a, b)).unwrap_or(0)
    }

    /// `a^e`, with `0^0 = 1`.
    /// Use it with the other methods of the field `Gf2m` in this module.
    ///
    ///
    /// # Usage
    ///
    /// Use it for powers of `alpha = 2`, the class of `x`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for `a` not below `2^m`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::rs_gf2m::Gf2m;
    /// let f = Gf2m::new(8, 0x11D).unwrap();
    /// assert_eq!(f.pow(2, 8), Ok(0x1D));
    /// assert_eq!(f.pow(2, 255), Ok(1));
    /// ```
    ///
    /// # See also
    ///
    /// [`Gf2m::new`].
    /// Reading aid: [Finite field arithmetic](https://en.wikipedia.org/wiki/Finite_field_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/rs_gf2m.md#gf2mpow`.
    pub fn pow(self, a: u16, e: u64) -> Result<u16, Error> {
        let a = self.check("a", a)?;
        Ok(u16::try_from(pow_raw(self.m, self.polynomial, a, e)).unwrap_or(0))
    }

    /// The inverse `a^(2^m - 2)` of a nonzero element.
    /// Use it with the other methods of the field `Gf2m` in this module.
    ///
    ///
    /// # Usage
    ///
    /// Check for zero first if the input may be zero.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for `a` not below `2^m`; [`Error::NoInverse`] for `a = 0`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::rs_gf2m::Gf2m;
    /// let f = Gf2m::new(8, 0x11D).unwrap();
    /// let i = f.inv(0x53).unwrap();
    /// assert_eq!(f.mul(0x53, i), Ok(1));
    /// ```
    ///
    /// # See also
    ///
    /// [`Gf2m::new`].
    /// Reading aid: [Finite field arithmetic](https://en.wikipedia.org/wiki/Finite_field_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/rs_gf2m.md#gf2minv`.
    /// - formula: `Lidl and Niederreiter 1997`, locator missing, not read.
    pub fn inv(self, a: u16) -> Result<u16, Error> {
        if self.check("a", a)? == 0 {
            return Err(Error::NoInverse);
        }
        self.pow(a, (1_u64 << self.m) - 2)
    }

    /// `alpha^e` for the exponent `e` taken modulo `2^m - 1`.
    fn alpha(self, e: u64) -> u32 {
        pow_raw(self.m, self.polynomial, 2, e % ((1_u64 << self.m) - 1))
    }

    /// Fills the tables for speed: `exp[i] = alpha^i` for `i` in `0..2^m - 1` and
    /// `log[a]` with `exp[log[a]] = a` for nonzero `a` (`log[0]` is 0).
    /// Use it with the other methods of the field `Gf2m` in this module.
    ///
    ///
    /// # Usage
    ///
    /// Give `exp` of `2^m - 1` entries and `log` of `2^m` entries.
    ///
    /// # Errors
    ///
    /// [`Error::BufferTooSmall`] for `exp` (needs `2^m - 1` entries) or `log` (needs `2^m`).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::rs_gf2m::Gf2m;
    /// let f = Gf2m::new(4, 0x13).unwrap();
    /// let (mut exp, mut log) = ([0; 15], [0; 16]);
    /// f.fill_tables(&mut exp, &mut log).unwrap();
    /// assert_eq!((exp[4], log[3]), (3, 4));
    /// ```
    ///
    /// # See also
    ///
    /// [`Gf2m::new`].
    /// Reading aid: [Finite field arithmetic](https://en.wikipedia.org/wiki/Finite_field_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/rs_gf2m.md#gf2mfill_tables`.
    pub fn fill_tables(self, exp: &mut [u16], log: &mut [u16]) -> Result<(), Error> {
        let n = self.order();
        check_room("exp", exp, n)?;
        check_room("log", log, n + 1)?;
        let mut v = 1_u32;
        for i in 0..n {
            let e = u16::try_from(v).unwrap_or(0);
            put(exp, i, e);
            put(log, usize::from(e), u16::try_from(i).unwrap_or(0));
            v = mul_raw(self.m, self.polynomial, v, 2);
        }
        put(log, 0, 0);
        Ok(())
    }

    /// Product of two elements by the tables of [`Gf2m::fill_tables`].
    /// Use it with the other methods of the field `Gf2m` in this module.
    ///
    ///
    /// # Usage
    ///
    /// Fill the tables once with `fill_tables`, then multiply many pairs.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] for `a` or `b` not below `2^m`, or for a table that is too
    /// short.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::rs_gf2m::Gf2m;
    /// let f = Gf2m::new(8, 0x11D).unwrap();
    /// let (mut exp, mut log) = ([0; 255], [0; 256]);
    /// f.fill_tables(&mut exp, &mut log).unwrap();
    /// assert_eq!(f.mul_tables(&exp, &log, 3, 7), f.mul(3, 7));
    /// ```
    ///
    /// # See also
    ///
    /// [`Gf2m::new`].
    /// Reading aid: [Finite field arithmetic](https://en.wikipedia.org/wiki/Finite_field_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/rs_gf2m.md#gf2mmul_tables`.
    pub fn mul_tables(self, exp: &[u16], log: &[u16], a: u16, b: u16) -> Result<u16, Error> {
        self.check("a", a)?;
        self.check("b", b)?;
        let n = self.order();
        if exp.len() < n || log.len() <= n {
            return Err(invalid("exp", "tables are too short"));
        }
        if a == 0 || b == 0 {
            return Ok(0);
        }
        let s = (usize::from(at(log, usize::from(a))) + usize::from(at(log, usize::from(b)))) % n;
        Ok(at(exp, s))
    }
}

/// Checks `n`, `k` and `first_root` of a code; gives the number of parity symbols.
fn check_code(field: Gf2m, n: usize, k: usize, first_root: usize) -> Result<usize, Error> {
    if !(2..=field.order()).contains(&n) {
        return Err(invalid("n", "must be in 2..=2^m - 1"));
    }
    if !(1..n).contains(&k) {
        return Err(invalid("k", "must be in 1..n"));
    }
    if first_root >= field.order() {
        return Err(invalid("first_root", "must be below 2^m - 1"));
    }
    Ok(n - k)
}

/// Checks that the symbols of `s` are below `2^m`.
fn check_symbols(field: Gf2m, name: &'static str, s: &[u16]) -> Result<(), Error> {
    if s.iter().all(|&x| u32::from(x) >> field.m == 0) {
        Ok(())
    } else {
        Err(invalid(name, "symbols must be below 2^m"))
    }
}

/// Checks that `field` is the field of bytes (m = 8).
fn check_bytes(field: Gf2m) -> Result<(), Error> {
    if field.m == 8 {
        Ok(())
    } else {
        Err(invalid("field", "the byte functions need m = 8"))
    }
}

/// Writes `g` (lowest coefficient first, monic) into `g[..=parity]` (entries after are zero).
fn generator_into(field: Gf2m, parity: usize, first_root: usize, g: &mut [u16]) {
    g.fill(0);
    put(g, 0, 1);
    for i in 0..parity {
        let root = field.alpha(u64::try_from(first_root + i).unwrap_or(0));
        for j in (0..=i + 1).rev() {
            let low = if j == 0 { 0 } else { at(g, j - 1) };
            put(g, j, low ^ field.mulu(root, u32::from(at(g, j))));
        }
    }
}

/// Builds the generator polynomial `g(x) = prod_{i=0..parity-1} (x - alpha^(first_root + i))`.
/// Use it for Reed-Solomon codes over the fields with `2^m` elements, for example bytes.
///
/// Writes the `parity + 1` coefficients, lowest first (the last is 1), sets the entries of `out`
/// after them to zero and returns `parity + 1`. `parity` is in `1..2^m - 1`; `first_root` is in
/// `0..2^m - 1` (the usual values are 0 and 1).
///
///
/// # Usage
///
/// Give the same `first_root` as for the encoder and decoder.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `parity` or `first_root`; [`Error::BufferTooSmall`] for `out`
/// (needs `parity + 1` entries).
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::rs_gf2m::{Gf2m, rs2m_generator};
/// let f = Gf2m::new(4, 0x13).unwrap();
/// let mut g = [0; 3];
/// // (x + 2)(x + 4) = x^2 + 6x + 8
/// assert_eq!(rs2m_generator(f, 2, 1, &mut g), Ok(3));
/// assert_eq!(g, [8, 6, 1]);
/// ```
///
/// # See also
///
/// [`rs2m_encode`].
/// Reading aid: [Reed-Solomon error correction](https://en.wikipedia.org/wiki/Reed%E2%80%93Solomon_error_correction).
///
/// # References
/// - Method: `docs/methods/rs_gf2m.md#rs2m_generator`.
pub fn rs2m_generator(
    field: Gf2m,
    parity: usize,
    first_root: usize,
    out: &mut [u16],
) -> Result<usize, Error> {
    if !(1..field.order()).contains(&parity) {
        return Err(invalid("parity", "must be in 1..2^m - 1"));
    }
    if first_root >= field.order() {
        return Err(invalid("first_root", "must be below 2^m - 1"));
    }
    check_room("out", out, parity + 1)?;
    generator_into(field, parity, first_root, out);
    Ok(parity + 1)
}

/// Parity of a message: the remainder of `m(x) x^parity` modulo `g`, left in `r[..parity]`.
fn parity_into(
    field: Gf2m,
    parity: usize,
    k: usize,
    message: impl Fn(usize) -> u16,
    g: &[u16],
    r: &mut [u16],
) {
    r.fill(0);
    for i in (0..k).rev() {
        let feedback = u32::from(message(i) ^ at(r, parity - 1));
        for j in (0..parity).rev() {
            let low = if j == 0 { 0 } else { at(r, j - 1) };
            put(r, j, low ^ field.mulu(feedback, u32::from(at(g, j))));
        }
    }
}

/// Work memory entries that [`rs2m_encode`] and [`rs2m_encode_bytes`] need: `2 * parity + 1`.
fn encode_work(
    field: Gf2m,
    n: usize,
    k: usize,
    first_root: usize,
    scratch: &mut [u16],
) -> Result<usize, Error> {
    let parity = check_code(field, n, k, first_root)?;
    check_room("scratch", scratch, 2 * parity + 1)?;
    Ok(parity)
}

/// Systematic Reed-Solomon encoder over `GF(2^m)`.
/// Use it for Reed-Solomon codes over the fields with `2^m` elements, for example bytes.
///
/// Writes the `n` symbols of `c(x) = m(x) x^(n-k) + (m(x) x^(n-k) mod g(x))` to `out`: the
/// `n - k` parity symbols first, then the `k` message symbols (`message[0]` is the lowest
/// power). Entries of `out` after `n` are set to zero. `n` is in `2..=2^m - 1`, `k` in `1..n`,
/// `first_root` in `0..2^m - 1`, `message` has exactly `k` symbols below `2^m`, `out` at
/// least `n` entries, `scratch` at least `2 * (n - k) + 1` entries.
///
///
/// # Usage
///
/// Give the message with the lowest power first; the check symbols come first in `out`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `n`, `k`, `first_root` or `message`; [`Error::BufferTooSmall`]
/// for `out` or `scratch`.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::rs_gf2m::{Gf2m, rs2m_encode, rs2m_syndromes};
/// let f = Gf2m::new(4, 0x13).unwrap();
/// let (mut c, mut scratch, mut s) = ([0; 15], [0; 9], [9; 4]);
/// rs2m_encode(f, 15, 11, 1, &[1; 11], &mut c, &mut scratch).unwrap();
/// rs2m_syndromes(f, 15, 11, 1, &c, &mut s).unwrap();
/// assert_eq!(s, [0; 4]);
/// ```
///
/// # See also
///
/// [`rs2m_syndromes`] and [`rs2m_decode`].
/// Reading aid: [Reed-Solomon error correction](https://en.wikipedia.org/wiki/Reed%E2%80%93Solomon_error_correction).
///
/// # References
/// - Method: `docs/methods/rs_gf2m.md#rs2m_encode`.
pub fn rs2m_encode(
    field: Gf2m,
    n: usize,
    k: usize,
    first_root: usize,
    message: &[u16],
    out: &mut [u16],
    scratch: &mut [u16],
) -> Result<(), Error> {
    let parity = check_code(field, n, k, first_root)?;
    if message.len() != k {
        return Err(invalid("message", "must have exactly k symbols"));
    }
    check_symbols(field, "message", message)?;
    check_room("out", out, n)?;
    encode_work(field, n, k, first_root, scratch)?;
    let (g, r) = scratch.split_at_mut(parity + 1);
    generator_into(field, parity, first_root, g);
    parity_into(field, parity, k, |i| at(message, i), g, r);
    out.fill(0);
    for (o, &v) in out.iter_mut().zip(r.iter().take(parity).chain(message)) {
        *o = v;
    }
    Ok(())
}

/// Byte version of [`rs2m_encode`] for the field with `m = 8`.
/// Use it for Reed-Solomon codes over the fields with `2^m` elements, for example bytes.
///
/// Same layout, with `u8` symbols; `scratch` is still `u16` and needs `2 * (n - k) + 1` entries.
///
///
/// # Usage
///
/// Use it for bytes; the field needs `m = 8`.
///
/// # Errors
///
/// As [`rs2m_encode`]; [`Error::InvalidInput`] for `field` when `m` is not 8.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::rs_gf2m::{Gf2m, rs2m_encode_bytes};
/// let f = Gf2m::new(8, 0x11D).unwrap();
/// let (mut c, mut scratch) = ([0_u8; 255], [0_u16; 33]);
/// rs2m_encode_bytes(f, 255, 239, 0, &[7; 239], &mut c, &mut scratch).unwrap();
/// assert_eq!(&c[16..20], &[7; 4]);
/// ```
///
/// # See also
///
/// [`rs2m_decode_bytes`].
/// Reading aid: [Reed-Solomon error correction](https://en.wikipedia.org/wiki/Reed%E2%80%93Solomon_error_correction).
///
/// # References
/// - Same as `rs2m_encode`.
pub fn rs2m_encode_bytes(
    field: Gf2m,
    n: usize,
    k: usize,
    first_root: usize,
    message: &[u8],
    out: &mut [u8],
    scratch: &mut [u16],
) -> Result<(), Error> {
    check_bytes(field)?;
    let parity = check_code(field, n, k, first_root)?;
    if message.len() != k {
        return Err(invalid("message", "must have exactly k symbols"));
    }
    check_room("out", out, n)?;
    encode_work(field, n, k, first_root, scratch)?;
    let (g, r) = scratch.split_at_mut(parity + 1);
    generator_into(field, parity, first_root, g);
    parity_into(
        field,
        parity,
        k,
        |i| message.get(i).map_or(0, |&b| u16::from(b)),
        g,
        r,
    );
    out.fill(0);
    let parity_bytes = r.iter().take(parity).map(|&v| u8::try_from(v).unwrap_or(0));
    for (o, v) in out
        .iter_mut()
        .zip(parity_bytes.chain(message.iter().copied()))
    {
        *o = v;
    }
    Ok(())
}

/// Syndromes `S_i = word(alpha^(first_root + i))` of `parity` terms into `out`.
fn syndromes_into(
    field: Gf2m,
    n: usize,
    first_root: usize,
    word: impl Fn(usize) -> u16,
    out: &mut [u16],
) {
    for (i, slot) in out.iter_mut().enumerate() {
        let x = field.alpha(u64::try_from(first_root + i).unwrap_or(0));
        let mut acc = 0_u16;
        for j in (0..n).rev() {
            acc = field.mulu(u32::from(acc), x) ^ word(j);
        }
        *slot = acc;
    }
}

/// Syndromes `S_i = c(alpha^(first_root + i))` for `i` in `0..n - k`.
/// Use it for Reed-Solomon codes over the fields with `2^m` elements, for example bytes.
///
/// `word` has exactly `n` symbols below `2^m` (`word[0]` is the lowest power). Writes `n - k`
/// values to `out` and sets the rest to zero. A code word has all syndromes 0.
///
///
/// # Usage
///
/// A word is a code word when all values are 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `n`, `k`, `first_root` or `word`; [`Error::BufferTooSmall`] for
/// `out` (needs `n - k` entries).
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::rs_gf2m::{Gf2m, rs2m_syndromes};
/// let f = Gf2m::new(4, 0x13).unwrap();
/// let mut s = [0; 4];
/// let mut w = [0; 15];
/// w[0] = 1; // a constant error 1: every syndrome is 1
/// rs2m_syndromes(f, 15, 11, 0, &w, &mut s).unwrap();
/// assert_eq!(s, [1; 4]);
/// ```
///
/// # See also
///
/// [`rs2m_encode`].
/// Reading aid: [Reed-Solomon error correction](https://en.wikipedia.org/wiki/Reed%E2%80%93Solomon_error_correction).
///
/// # References
/// - Method: `docs/methods/rs_gf2m.md#rs2m_syndromes`.
pub fn rs2m_syndromes(
    field: Gf2m,
    n: usize,
    k: usize,
    first_root: usize,
    word: &[u16],
    out: &mut [u16],
) -> Result<(), Error> {
    let parity = check_code(field, n, k, first_root)?;
    if word.len() != n {
        return Err(invalid("word", "must have exactly n symbols"));
    }
    check_symbols(field, "word", word)?;
    check_room("out", out, parity)?;
    out.fill(0);
    syndromes_into(field, n, first_root, |j| at(word, j), out);
    Ok(())
}

/// Byte version of [`rs2m_syndromes`] for the field with `m = 8`.
/// Use it for Reed-Solomon codes over the fields with `2^m` elements, for example bytes.
///
///
/// # Usage
///
/// Use it for bytes; the field needs `m = 8`.
///
/// # Errors
///
/// As [`rs2m_syndromes`]; [`Error::InvalidInput`] for `field` when `m` is not 8.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::rs_gf2m::{Gf2m, rs2m_syndromes_bytes};
/// let f = Gf2m::new(8, 0x11D).unwrap();
/// let mut s = [9; 16];
/// rs2m_syndromes_bytes(f, 255, 239, 1, &[0; 255], &mut s).unwrap();
/// assert_eq!(s, [0; 16]);
/// ```
///
/// # See also
///
/// [`rs2m_encode_bytes`].
/// Reading aid: [Reed-Solomon error correction](https://en.wikipedia.org/wiki/Reed%E2%80%93Solomon_error_correction).
///
/// # References
/// - Same as `rs2m_syndromes`.
pub fn rs2m_syndromes_bytes(
    field: Gf2m,
    n: usize,
    k: usize,
    first_root: usize,
    word: &[u8],
    out: &mut [u16],
) -> Result<(), Error> {
    check_bytes(field)?;
    let parity = check_code(field, n, k, first_root)?;
    if word.len() != n {
        return Err(invalid("word", "must have exactly n symbols"));
    }
    check_room("out", out, parity)?;
    out.fill(0);
    syndromes_into(
        field,
        n,
        first_root,
        |j| word.get(j).map_or(0, |&b| u16::from(b)),
        out,
    );
    Ok(())
}

/// Evaluates the polynomial `p` (lowest first) at `x`.
fn eval(field: Gf2m, p: &[u16], x: u32) -> u16 {
    p.iter()
        .rev()
        .fold(0, |acc, &c| field.mulu(u32::from(acc), x) ^ c)
}

/// Checks that the syndromes `s` of the word minus the corrections are all 0.
fn verify(
    field: Gf2m,
    first_root: usize,
    s: &[u16],
    pos: &[u16],
    val: &[u16],
    term: &mut [u16],
    count: usize,
) -> Result<(), Error> {
    for j in 0..count {
        let x = field.alpha(u64::from(at(pos, j)));
        let start = pow_raw(
            field.m,
            field.polynomial,
            x,
            u64::try_from(first_root).unwrap_or(0),
        );
        put(term, j, field.mulu(start, u32::from(at(val, j))));
    }
    for &expected in s.iter().take(s.len().saturating_sub(1)) {
        let mut acc = expected;
        for j in 0..count {
            acc ^= at(term, j);
            let x = field.alpha(u64::from(at(pos, j)));
            put(term, j, field.mulu(x, u32::from(at(term, j))));
        }
        if acc != 0 {
            return Err(Error::DecodingFailure);
        }
    }
    Ok(())
}

/// Berlekamp-Massey seeded with the erasure locator; leaves `Lambda` in `work[0]` and gives
/// its degree `L` (errors plus erasures).
fn locate(
    field: Gf2m,
    parity: usize,
    s: &[u16],
    work: [&mut [u16]; 3],
    erasures: &[usize],
) -> Result<usize, Error> {
    let [lam, prev, tmp] = work;
    let size = parity + 1;
    // Erasure locator, then Berlekamp-Massey seeded with it.
    lam.fill(0);
    put(lam, 0, 1);
    for (f, &e) in erasures.iter().enumerate() {
        let x = field.alpha(u64::try_from(e).unwrap_or(0));
        for j in (1..=f + 1).rev() {
            put(
                lam,
                j,
                at(lam, j) ^ field.mulu(x, u32::from(at(lam, j - 1))),
            );
        }
    }
    prev.copy_from_slice(lam);
    let erased = erasures.len();
    let (mut length, mut shift, mut last) = (erased, 1_usize, 1_u16);
    for i in erased..parity {
        let mut d = at(s, i);
        for j in 1..=length {
            d ^= field.mulu(u32::from(at(lam, j)), u32::from(at(s, i - j)));
        }
        if d == 0 {
            shift += 1;
            continue;
        }
        tmp.copy_from_slice(lam);
        let scale = u32::from(field.mulu(u32::from(d), u32::from(field.inv(last)?)));
        for j in 0..size {
            let degree = j + shift;
            if degree < size {
                put(
                    lam,
                    degree,
                    at(lam, degree) ^ field.mulu(scale, u32::from(at(prev, j))),
                );
            }
        }
        if 2 * length <= i + erased {
            length = i + 1 + erased - length;
            prev.copy_from_slice(tmp);
            last = d;
            shift = 1;
        } else {
            shift += 1;
        }
    }
    if 2 * length > parity + erased || at(lam, length) == 0 || length >= size {
        return Err(Error::DecodingFailure);
    }
    if lam.iter().skip(length + 1).any(|&c| c != 0) {
        return Err(Error::DecodingFailure);
    }
    Ok(length)
}

/// Decoder core: finds the corrections `(position, value)` and leaves them in the scratch memory
/// (chunks 5 and 6 of `parity + 1` entries). Returns their number.
fn decode_core(
    field: Gf2m,
    n: usize,
    parity: usize,
    first_root: usize,
    word: impl Fn(usize) -> u16,
    erasures: &[usize],
    scratch: &mut [u16],
) -> Result<usize, Error> {
    let size = parity + 1;
    let mut chunks = scratch.chunks_exact_mut(size);
    let (Some(s), Some(lam), Some(prev), Some(tmp), Some(omega), Some(pos), Some(val), Some(term)) = (
        chunks.next(),
        chunks.next(),
        chunks.next(),
        chunks.next(),
        chunks.next(),
        chunks.next(),
        chunks.next(),
        chunks.next(),
    ) else {
        return Err(Error::BufferTooSmall {
            name: "scratch",
            needed: 8 * size,
        });
    };
    s.fill(0);
    syndromes_into(
        field,
        n,
        first_root,
        word,
        s.get_mut(..parity).unwrap_or(&mut []),
    );
    if s.iter().all(|&x| x == 0) {
        return Ok(0);
    }
    let length = locate(
        field,
        parity,
        s,
        [&mut *lam, &mut *prev, &mut *tmp],
        erasures,
    )?;
    // Omega = S Lambda mod x^parity.
    for i in 0..parity {
        let mut acc = 0;
        for j in 0..=i.min(length) {
            acc ^= field.mulu(u32::from(at(lam, j)), u32::from(at(s, i - j)));
        }
        put(omega, i, acc);
    }
    // Derivative in characteristic 2: only odd powers stay.
    for (j, slot) in tmp.iter_mut().enumerate() {
        *slot = if j % 2 == 0 { at(lam, j + 1) } else { 0 };
    }
    // Root search over the used places, then Forney.
    let order = field.order();
    let exponent = u64::try_from((order + 1 - first_root % order) % order).unwrap_or(0);
    let mut count = 0;
    for i in 0..n {
        let inverse_x = field.alpha(u64::try_from((order - i % order) % order).unwrap_or(0));
        if eval(field, lam, inverse_x) != 0 {
            continue;
        }
        if count >= length {
            return Err(Error::DecodingFailure);
        }
        let denominator = eval(field, tmp, inverse_x);
        if denominator == 0 {
            return Err(Error::DecodingFailure);
        }
        let numerator = u32::from(eval(field, omega, inverse_x));
        let x = field.alpha(u64::try_from(i).unwrap_or(0));
        let scale = pow_raw(field.m, field.polynomial, x, exponent);
        let ratio = field.mulu(numerator, u32::from(field.inv(denominator)?));
        put(pos, count, u16::try_from(i).unwrap_or(0));
        put(val, count, field.mulu(scale, u32::from(ratio)));
        count += 1;
    }
    if count != length {
        return Err(Error::DecodingFailure);
    }
    verify(field, first_root, s, pos, val, term, count)?;
    Ok(count)
}

/// Checks the erasure list: distinct places below `n`, at most `parity` of them.
fn check_erasures(n: usize, parity: usize, erasures: &[usize]) -> Result<(), Error> {
    if erasures.len() > parity || erasures.iter().any(|&e| e >= n) {
        return Err(invalid("erasures", "at most n - k places, each below n"));
    }
    for (i, e) in erasures.iter().enumerate() {
        if erasures.iter().skip(i + 1).any(|x| x == e) {
            return Err(invalid("erasures", "places must be distinct"));
        }
    }
    Ok(())
}

/// Decodes a word with errors and erasures over `GF(2^m)`.
/// Use it for Reed-Solomon codes over the fields with `2^m` elements, for example bytes.
///
/// Corrects `v` errors at unknown places and `e` erasures (known places, any symbol value) when
/// `2 v + e <= n - k`. Writes the corrected code word (`n` symbols, same order as
/// [`rs2m_encode`]) to `out`, zeros the entries after `n`, and returns the number of symbols
/// that changed. When no code word is in reach (the locator has the wrong number of roots in
/// `0..n`, a derivative is zero, or the syndromes of the result are not all 0) it returns
/// [`Error::DecodingFailure`] ("not decodable"). The input `word` is never modified, and `out`
/// is written only on success.
///
/// Arguments: `n` in `2..=2^m - 1`; `k` in `1..n`; `first_root` in `0..2^m - 1`; `word` exactly
/// `n` symbols below `2^m`; `erasures` distinct places below `n`, at most `n - k`; `out` at
/// least `n` entries; `scratch` at least `8 * (n - k + 1)` entries.
///
///
/// # Usage
///
/// Give the same `n`, `k` and `first_root` as the encoder, and the known bad places as `erasures`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `n`, `k`, `first_root`, `word` or `erasures`;
/// [`Error::BufferTooSmall`] for `out` or `scratch`; [`Error::DecodingFailure`] as above.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::rs_gf2m::{Gf2m, rs2m_decode, rs2m_encode};
/// let f = Gf2m::new(4, 0x13).unwrap();
/// let (mut c, mut scratch) = ([0; 15], [0; 40]);
/// rs2m_encode(f, 15, 11, 1, &[3; 11], &mut c, &mut scratch).unwrap();
/// let mut word = c;
/// word[2] ^= 5; // an error
/// word[9] = 0; // an erasure at place 9
/// let mut out = [0; 15];
/// assert_eq!(rs2m_decode(f, 15, 11, 1, &word, &[9], &mut out, &mut scratch), Ok(2));
/// assert_eq!(out, c);
/// ```
///
/// # See also
///
/// [`rs2m_encode`].
/// Reading aid: [Reed-Solomon error correction](https://en.wikipedia.org/wiki/Reed%E2%80%93Solomon_error_correction).
///
/// # References
/// - Method: `docs/methods/rs_gf2m.md#rs2m_decode`.
/// - algorithm: `Massey 1969`, locator missing, not read.
pub fn rs2m_decode(
    field: Gf2m,
    n: usize,
    k: usize,
    first_root: usize,
    word: &[u16],
    erasures: &[usize],
    out: &mut [u16],
    scratch: &mut [u16],
) -> Result<usize, Error> {
    let parity = check_code(field, n, k, first_root)?;
    if word.len() != n {
        return Err(invalid("word", "must have exactly n symbols"));
    }
    check_symbols(field, "word", word)?;
    check_erasures(n, parity, erasures)?;
    check_room("out", out, n)?;
    check_room("scratch", scratch, 8 * (parity + 1))?;
    let count = decode_core(
        field,
        n,
        parity,
        first_root,
        |j| at(word, j),
        erasures,
        scratch,
    )?;
    out.fill(0);
    for (o, &w) in out.iter_mut().zip(word) {
        *o = w;
    }
    let (pos, val) = corrections(scratch, parity + 1);
    let mut changed = 0;
    for (&p, &v) in pos.iter().zip(val).take(count) {
        if v != 0 {
            changed += 1;
        }
        put(out, usize::from(p), at(word, usize::from(p)) ^ v);
    }
    Ok(changed)
}

/// The correction places and values left by `decode_core`.
fn corrections(scratch: &[u16], size: usize) -> (&[u16], &[u16]) {
    let tail = scratch.get(5 * size..).unwrap_or(&[]);
    let (pos, rest) = tail.split_at_checked(size).unwrap_or((&[], &[]));
    (pos, rest.get(..size).unwrap_or(&[]))
}

/// Byte version of [`rs2m_decode`] for the field with `m = 8`.
/// Use it for Reed-Solomon codes over the fields with `2^m` elements, for example bytes.
///
/// Same rules, with `u8` symbols in `word` and `out`; `scratch` is `u16` and needs
/// `8 * (n - k + 1)` entries.
///
///
/// # Usage
///
/// Use it for bytes; the field needs `m = 8`.
///
/// # Errors
///
/// As [`rs2m_decode`]; [`Error::InvalidInput`] for `field` when `m` is not 8.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::rs_gf2m::{Gf2m, rs2m_decode_bytes, rs2m_encode_bytes};
/// let f = Gf2m::new(8, 0x11D).unwrap();
/// let (mut c, mut scratch) = ([0_u8; 255], [0_u16; 136]);
/// rs2m_encode_bytes(f, 255, 239, 0, &[7; 239], &mut c, &mut scratch).unwrap();
/// let mut word = c;
/// word[100] ^= 0x55;
/// let mut out = [0_u8; 255];
/// assert_eq!(rs2m_decode_bytes(f, 255, 239, 0, &word, &[], &mut out, &mut scratch), Ok(1));
/// assert_eq!(out, c);
/// ```
///
/// # See also
///
/// [`rs2m_encode_bytes`].
/// Reading aid: [Reed-Solomon error correction](https://en.wikipedia.org/wiki/Reed%E2%80%93Solomon_error_correction).
///
/// # References
/// - Same as `rs2m_decode`.
pub fn rs2m_decode_bytes(
    field: Gf2m,
    n: usize,
    k: usize,
    first_root: usize,
    word: &[u8],
    erasures: &[usize],
    out: &mut [u8],
    scratch: &mut [u16],
) -> Result<usize, Error> {
    check_bytes(field)?;
    let parity = check_code(field, n, k, first_root)?;
    if word.len() != n {
        return Err(invalid("word", "must have exactly n symbols"));
    }
    check_erasures(n, parity, erasures)?;
    check_room("out", out, n)?;
    check_room("scratch", scratch, 8 * (parity + 1))?;
    let byte = |j: usize| word.get(j).map_or(0, |&b| u16::from(b));
    let count = decode_core(field, n, parity, first_root, byte, erasures, scratch)?;
    out.fill(0);
    for (o, &w) in out.iter_mut().zip(word) {
        *o = w;
    }
    let (pos, val) = corrections(scratch, parity + 1);
    let mut changed = 0;
    for (&p, &v) in pos.iter().zip(val).take(count) {
        if v != 0 {
            changed += 1;
        }
        let new = byte(usize::from(p)) ^ v;
        if let Some(o) = out.get_mut(usize::from(p)) {
            *o = u8::try_from(new).unwrap_or(0);
        }
    }
    Ok(changed)
}
