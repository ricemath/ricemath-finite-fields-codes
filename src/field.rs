//! The prime field GF(p) for a prime `p < 2^32`, and the integer helpers of the crate.
//!
//! An element is a `u32`; every method reduces its element
//! arguments modulo `p` first, so any `u32` is a valid element argument, and every result is
//! in `0..p`. Products are formed in `u64`, so no step overflows (design point C3).
//!
//! The crate-internal helpers `mul_mod_u64`, `pow_mod_u64`, `is_prime_u64` and
//! `distinct_prime_factors` serve the rows that need integer arithmetic modulo a `u64` (the
//! multiplicative order of `x` modulo a polynomial needs the prime factors of `p^m - 1`).

use crate::error::{Error, invalid};

/// The prime field GF(p).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fp {
    p: u32,
}

impl Fp {
    /// Creates a number system whose arithmetic wraps at a prime. Use it before calculating
    /// with prime-field elements.
    ///
    /// The field GF(p).
    ///
    /// # Usage
    ///
    /// Build the field once, then call its methods; use [`is_prime`] if you only need the test.
    /// `p` is a prime in `2..2^32`. A prime power such as 9 is rejected: GF(p^m) is
    /// [`ExtField`](crate::ExtField).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `p` when `p` is not a prime.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::Fp;
    /// let f = Fp::new(65_537).unwrap();
    /// assert_eq!(f.modulus(), 65_537);
    /// assert!(Fp::new(9).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// - [`is_prime`]: the same test, without building a field.
    /// - [`ExtField`](crate::ExtField): the extension field GF(p^m).
    ///
    /// Reading aid: [Modular arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/field.md#fpnew`.
    pub fn new(p: u32) -> Result<Self, Error> {
        if is_prime(p) {
            Ok(Self { p })
        } else {
            Err(invalid("p", "must be a prime"))
        }
    }

    /// Returns the prime where this field wraps around. Use it to find the range of values
    /// stored as field elements.
    ///
    /// The prime `p`.
    ///
    /// # Usage
    ///
    /// Read back the modulus of a field, for example to loop over `0..p`. To bring a number
    /// into the field, use [`Fp::reduce`]. The nonzero elements number `p - 1`, not `p`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::Fp;
    /// assert_eq!(Fp::new(7).unwrap().modulus(), 7);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Fp::new`]: sets the modulus.
    /// - [`Fp::reduce`]: a value modulo `p`.
    ///
    /// Reading aid: [Modular arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/field.md#fpmodulus`.
    #[must_use]
    pub const fn modulus(self) -> u32 {
        self.p
    }

    /// Wraps a wide whole number into this field. Use it to convert an integer sum or product
    /// into a field element.
    ///
    /// `a mod p`.
    ///
    /// # Usage
    ///
    /// Map any `u64` (such as a wide sum or product) to an element in `0..p`. The `u32`
    /// arguments of [`Fp::add`], [`Fp::mul`] and the others are reduced for you. There is no
    /// signed input: for a negative value, reduce its absolute value, then call [`Fp::neg`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::Fp;
    /// assert_eq!(Fp::new(7).unwrap().reduce(23), 2);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Fp::modulus`]: the divisor used.
    /// - [`Fp::neg`]: the additive inverse of an element.
    ///
    /// Reading aid: [Modular arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/field.md#fpreduce`.
    #[must_use]
    pub fn reduce(self, a: u64) -> u32 {
        narrow(a % u64::from(self.p))
    }

    /// Adds two numbers and wraps the answer into this field. Use it when combining field
    /// elements by addition.
    ///
    /// `a + b mod p`.
    ///
    /// # Usage
    ///
    /// Add two elements of GF(p); to subtract use [`Fp::sub`]. `a` and `b` are any `u32`,
    /// reduced modulo `p`; the sum cannot overflow. Do not use it for an integer sum: the
    /// result wraps at `p`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::Fp;
    /// assert_eq!(Fp::new(7).unwrap().add(5, 4), 2);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Fp::sub`]: the inverse operation.
    /// - [`Fp::mul`]: the field product.
    ///
    /// Reading aid: [Modular arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/field.md#fpadd`.
    #[must_use]
    pub fn add(self, a: u32, b: u32) -> u32 {
        self.reduce(u64::from(a) + u64::from(b))
    }

    /// Subtracts one number from another and wraps the answer into this field. Use it to undo
    /// field addition.
    ///
    /// `a - b mod p`.
    ///
    /// # Usage
    ///
    /// Subtract in GF(p); for `-b` alone use [`Fp::neg`]. `a` and `b` are any `u32`, reduced
    /// modulo `p`. The result is in `0..p` and is never negative; the argument order matters.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::Fp;
    /// assert_eq!(Fp::new(7).unwrap().sub(2, 5), 4);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Fp::add`]: the inverse operation.
    /// - [`Fp::neg`]: subtraction from 0.
    ///
    /// Reading aid: [Modular arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/field.md#fpsub`.
    #[must_use]
    pub fn sub(self, a: u32, b: u32) -> u32 {
        let p = u64::from(self.p);
        self.reduce(u64::from(a) % p + p - u64::from(b) % p)
    }

    /// Finds the number that adds to the input to give zero in this field. Use it to change a
    /// field element’s sign.
    ///
    /// `-a mod p`.
    ///
    /// # Usage
    ///
    /// The additive inverse of `a` (any `u32`, reduced modulo `p`). For the multiplicative
    /// inverse use [`Fp::inv`]. `neg(0)` is 0, and for `p = 2` every element is its own negative.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::Fp;
    /// assert_eq!(Fp::new(7).unwrap().neg(3), 4);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Fp::sub`]: difference of two elements.
    /// - [`Fp::inv`]: the multiplicative inverse.
    ///
    /// Reading aid: [Modular arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/field.md#fpneg`.
    #[must_use]
    pub fn neg(self, a: u32) -> u32 {
        self.sub(0, a)
    }

    /// Multiplies two numbers and wraps the answer into this field. Use it for a product of
    /// field elements.
    ///
    /// `a b mod p`.
    ///
    /// # Usage
    ///
    /// Multiply in GF(p); for repeated multiplication use [`Fp::pow`]. `a` and `b` are any
    /// `u32`, reduced modulo `p`; the product is formed in `u64` and cannot overflow.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::Fp;
    /// assert_eq!(Fp::new(7).unwrap().mul(3, 5), 1);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Fp::div`]: the inverse operation.
    /// - [`Fp::pow`]: a power of one element.
    ///
    /// Reading aid: [Modular arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/field.md#fpmul`.
    #[must_use]
    pub fn mul(self, a: u32, b: u32) -> u32 {
        self.reduce(u64::from(a) * u64::from(b))
    }

    /// Multiplies a field element by itself the requested number of times. Use it to calculate
    /// a power without repeating individual calls.
    ///
    /// `a^e mod p`, with `a^0 = 1` (also for `a = 0`).
    ///
    /// # Usage
    ///
    /// Raise an element to a power; for a single product use [`Fp::mul`]. `a` is any `u32`
    /// (reduced modulo `p`), `e` any `u64`. Do not reduce `e` modulo `p`: the powers of a
    /// nonzero `a` repeat with a period that divides `p - 1`. For `a^-1` use [`Fp::inv`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::Fp;
    /// assert_eq!(Fp::new(7).unwrap().pow(3, 6), 1);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Fp::order`]: the least exponent that gives 1.
    /// - [`Fp::inv`]: the power `a^(p-2)`.
    ///
    /// Reading aid: [Exponentiation by squaring](https://en.wikipedia.org/wiki/Exponentiation_by_squaring).
    ///
    /// # References
    /// - Method: `docs/methods/field.md#fppow`.
    /// - algorithm: `Montgomery 1985`, locator missing, not read.
    #[must_use]
    pub fn pow(self, a: u32, e: u64) -> u32 {
        if self.p & 1 == 1 {
            let mont = Montgomery::new(u64::from(self.p));
            narrow(mont.pow(u64::from(a), e))
        } else {
            narrow(pow_mod_u64(u64::from(a), e, u64::from(self.p)))
        }
    }

    /// Finds the field element that multiplies the input to give one. Use it to prepare
    /// division by a nonzero element.
    ///
    /// The inverse `a^(p-2) mod p` of a nonzero `a`.
    ///
    /// # Usage
    ///
    /// The multiplicative inverse of `a` (any `u32`, reduced modulo `p`); to divide use
    /// [`Fp::div`]. A nonzero multiple of `p` is zero in the field and has no inverse.
    ///
    /// # Errors
    ///
    /// [`Error::NoInverse`] when `a mod p = 0`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::Fp;
    /// assert_eq!(Fp::new(7).unwrap().inv(3), Ok(5));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Fp::div`]: multiply by an inverse in one call.
    /// - [`Fp::neg`]: the additive inverse.
    ///
    /// Reading aid: [Fermat’s little theorem](https://en.wikipedia.org/wiki/Fermat%27s_little_theorem).
    ///
    /// # References
    /// - Method: `docs/methods/field.md#fpinv`.
    /// - formula: `Lidl and Niederreiter 1997`, locator missing, not read.
    pub fn inv(self, a: u32) -> Result<u32, Error> {
        let a = self.reduce(u64::from(a));
        if a == 0 {
            Err(Error::NoInverse)
        } else {
            Ok(self.pow(a, u64::from(self.p) - 2))
        }
    }

    /// Divides one field element by another. Use it to undo multiplication when the divisor is
    /// nonzero in this field.
    ///
    /// `a / b mod p`.
    ///
    /// # Usage
    ///
    /// Divide in GF(p); to divide many values by one `b`, call [`Fp::inv`] once and then
    /// [`Fp::mul`]. `a` and `b` are any `u32`, reduced modulo `p`. This is not integer
    /// division: there is no quotient with remainder.
    ///
    /// # Errors
    ///
    /// [`Error::NoInverse`] when `b mod p = 0`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::Fp;
    /// assert_eq!(Fp::new(7).unwrap().div(1, 3), Ok(5));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Fp::mul`]: the inverse operation.
    /// - [`Fp::inv`]: the inverse of the divisor alone.
    ///
    /// Reading aid: [Modular arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic).
    ///
    /// # References
    /// - Method: `docs/methods/field.md#fpdiv`.
    pub fn div(self, a: u32, b: u32) -> Result<u32, Error> {
        Ok(self.mul(a, self.inv(b)?))
    }

    /// Counts how many multiplications by an element are needed to return to one. Use it to
    /// measure the repeating cycle of its powers.
    ///
    /// The multiplicative order of a nonzero `a`: the least `e >= 1` with `a^e = 1`. It divides
    /// `p - 1`; the method removes each prime factor of `p - 1` while the power stays 1.
    ///
    /// # Usage
    ///
    /// Find the period of the powers of `a` (any `u32`, reduced modulo `p`). To find an
    /// element of full order use [`Fp::primitive_root`]; for the order of `x` modulo a
    /// polynomial use [`order_of_x`](crate::order_of_x). This is not the additive order.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `a` when `a mod p = 0`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::Fp;
    /// assert_eq!(Fp::new(7).unwrap().order(2), Ok(3));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Fp::primitive_root`]: the least element of order `p - 1`.
    /// - [`order_of_x`](crate::order_of_x): the polynomial counterpart.
    ///
    /// Reading aid: [Multiplicative order](https://en.wikipedia.org/wiki/Multiplicative_order).
    ///
    /// # References
    /// - Method: `docs/methods/field.md#fporder`.
    /// - algorithm: `Lidl and Niederreiter 1997`, locator missing, not read.
    pub fn order(self, a: u32) -> Result<u64, Error> {
        let a = self.reduce(u64::from(a));
        if a == 0 {
            return Err(invalid("a", "zero has no multiplicative order"));
        }
        let mut e = u64::from(self.p) - 1;
        let mont = (self.p & 1 == 1).then(|| Montgomery::new(u64::from(self.p)));
        let mut primes = [0_u64; MAX_PRIME_FACTORS];
        let count = distinct_prime_factors(e, &mut primes);
        for &q in primes.iter().take(count) {
            while e % q == 0
                && mont.map_or_else(
                    || u64::from(self.pow(a, e / q)),
                    |m| m.pow(u64::from(a), e / q),
                ) == 1
            {
                e /= q;
            }
        }
        Ok(e)
    }

    /// Finds the smallest element whose powers visit every nonzero field element. Use it when
    /// you need a generator for multiplication.
    ///
    /// The least primitive root: the smallest `g` in `1..p` of order `p - 1` (1 for `p = 2`).
    ///
    /// # Usage
    ///
    /// Get a generator of the nonzero elements of GF(p); to test one element, compare
    /// [`Fp::order`] with `p - 1`. Each call searches again, so keep the result. It is the
    /// least generator, not the only one.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::Fp;
    /// assert_eq!(Fp::new(7).unwrap().primitive_root(), 3);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Fp::order`]: the order of any nonzero element.
    /// - [`first_primitive`](crate::first_primitive): a primitive polynomial over GF(p).
    ///
    /// Reading aid: [Primitive roots](https://en.wikipedia.org/wiki/Primitive_root_modulo_n).
    ///
    /// # References
    /// - Method: `docs/methods/field.md#fpprimitive_root`.
    #[must_use]
    pub fn primitive_root(self) -> u32 {
        let target = u64::from(self.p) - 1;
        (1..self.p)
            .find(|&g| self.order(g) == Ok(target))
            .unwrap_or(1)
    }
}

/// The largest number of distinct prime factors of a `u64` (the product of the first 16 primes
/// is above `2^64`).
pub(crate) const MAX_PRIME_FACTORS: usize = 15;

/// Checks whether a whole number has exactly two positive divisors. Use it to check a modulus
/// before creating a prime field.
///
/// Whether `n` is a prime. Deterministic: trial division by the primes below 64, then the
/// strong probable-prime test to the bases 2, 7 and 61, which has no pseudoprime below `2^32`.
///
/// # Usage
///
/// Test a `u32` (all of `0..2^32`) for primality; to also work in the field, call [`Fp::new`],
/// which runs this test. 0 and 1 are not primes. A larger number cannot be passed: do not
/// truncate a `u64` with `as`.
///
/// # Examples
///
/// ```
/// use ricemath_finite_fields_codes::is_prime;
/// assert!(is_prime(4_294_967_291));
/// assert!(!is_prime(3_215_031_751));
/// ```
///
/// # See also
///
/// - [`Fp::new`]: the field of a prime, with an error for other values.
/// - [`is_irreducible`](crate::is_irreducible): the polynomial counterpart.
///
/// Reading aid: [Miller-Rabin primality test](https://en.wikipedia.org/wiki/Miller%E2%80%93Rabin_primality_test).
///
/// # References
/// - Method: `docs/methods/field.md#is_prime`.
/// - see-also: `Lidl and Niederreiter 1997`, locator missing, not read.
#[must_use]
pub fn is_prime(n: u32) -> bool {
    is_prime_u64(u64::from(n))
}

/// `a b mod n` for `n >= 1`, through `u128`.
pub(crate) fn mul_mod_u64(a: u64, b: u64, n: u64) -> u64 {
    let r = u128::from(a) * u128::from(b) % u128::from(n.max(1));
    u64::try_from(r).unwrap_or(0)
}

/// Montgomery arithmetic for odd moduli below 2^32, used when one modulus serves many products.
#[derive(Clone, Copy)]
struct Montgomery {
    n: u64,
    neg_inverse: u64,
    r2: u64,
}

impl Montgomery {
    fn new(n: u64) -> Self {
        let mut inverse = 1_u64;
        for _ in 0..6 {
            inverse = inverse.wrapping_mul(2_u64.wrapping_sub(n.wrapping_mul(inverse)));
        }
        let r = (1_u128 << 64) % u128::from(n);
        let r2 = u64::try_from(r * r % u128::from(n)).unwrap_or(0);
        Self {
            n,
            neg_inverse: inverse.wrapping_neg(),
            r2,
        }
    }

    fn reduce(self, t: u128) -> u64 {
        let m = u64::try_from(t).unwrap_or(0).wrapping_mul(self.neg_inverse);
        let u = (t + u128::from(m) * u128::from(self.n)) >> 64;
        let value = u as u64;
        if value >= self.n {
            value - self.n
        } else {
            value
        }
    }

    fn mul(self, a: u64, b: u64) -> u64 {
        self.reduce(u128::from(a) * u128::from(b))
    }

    fn encode(self, a: u64) -> u64 {
        self.mul(a % self.n, self.r2)
    }

    fn pow(self, a: u64, mut e: u64) -> u64 {
        let mut base = self.encode(a);
        let mut acc = self.encode(1);
        while e != 0 {
            if e & 1 == 1 {
                acc = self.mul(acc, base);
            }
            base = self.mul(base, base);
            e >>= 1;
        }
        self.reduce(u128::from(acc))
    }
}

/// `a^e mod n` for `n >= 1` (`a^0 = 1 mod n`).
pub(crate) fn pow_mod_u64(a: u64, e: u64, n: u64) -> u64 {
    let n = n.max(1);
    let mut base = a % n;
    let mut e = e;
    let mut acc = 1 % n;
    while e > 0 {
        if e & 1 == 1 {
            acc = mul_mod_u64(acc, base, n);
        }
        base = mul_mod_u64(base, base, n);
        e >>= 1;
    }
    acc
}

const SMALL_PRIMES: [u64; 18] = [
    2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61,
];

/// The bases of the deterministic strong probable-prime test of all `u64`.
const BASES_U64: [u64; 7] = [2, 325, 9375, 28178, 450_775, 9_780_504, 1_795_265_022];

/// Whether `n` is a prime: trial division by the primes below 64, then the strong
/// probable-prime test to the 7 bases of [`BASES_U64`] (deterministic for every `u64`).
pub(crate) fn is_prime_u64(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for &q in &SMALL_PRIMES {
        if n % q == 0 {
            return n == q;
        }
    }
    if n < 64 * 64 {
        return true;
    }
    let mut d = n - 1;
    let mut s = 0_u32;
    while d % 2 == 0 {
        d /= 2;
        s += 1;
    }
    BASES_U64.iter().all(|&b| strong_probable_prime(n, d, s, b))
}

/// The strong probable-prime test of the odd `n = d 2^s + 1` to the base `b`.
fn strong_probable_prime(n: u64, d: u64, s: u32, b: u64) -> bool {
    let b = b % n;
    if b == 0 {
        return true;
    }
    let mut x = pow_mod_u64(b, d, n);
    if x == 1 || x == n - 1 {
        return true;
    }
    for _ in 1..s {
        x = mul_mod_u64(x, x, n);
        if x == n - 1 {
            return true;
        }
    }
    false
}

/// The distinct prime factors of `n >= 1`, ascending, in `out`; returns their count (0 for
/// `n = 1`). Method: trial division by 2, 3 and the numbers `6 j +- 1` below `2^16`, then for
/// a rest that is not a prime, Pollard's rho method in Brent's form with the
/// polynomials `x^2 + c`, `c = 1, 2, ...`, and the deterministic prime test.
pub(crate) fn distinct_prime_factors(n: u64, out: &mut [u64; MAX_PRIME_FACTORS]) -> usize {
    let mut count = 0;
    let mut rest = n.max(1);
    let mut push = |q: u64, out: &mut [u64; MAX_PRIME_FACTORS]| {
        if let Some(slot) = out.get_mut(count) {
            *slot = q;
            count += 1;
        }
    };
    let mut q = 2_u64;
    while q < (1 << 16) && q * q <= rest {
        if rest % q == 0 {
            push(q, out);
            while rest % q == 0 {
                rest /= q;
            }
        }
        q = next_trial(q);
    }
    if rest > 1 {
        let mut stack = [0_u64; 64];
        let mut top = 0;
        push_stack(&mut stack, &mut top, rest);
        while let Some(m) = pop_stack(&stack, &mut top) {
            if is_prime_u64(m) {
                push(m, out);
            } else {
                let d = rho_divisor(m);
                push_stack(&mut stack, &mut top, d);
                push_stack(&mut stack, &mut top, m / d);
            }
        }
    }
    let found = out.get_mut(..count).unwrap_or(&mut []);
    found.sort_unstable();
    let mut unique = 0;
    for i in 0..found.len() {
        let v = found.get(i).copied().unwrap_or(0);
        if unique == 0 || found.get(unique - 1).copied() != Some(v) {
            if let Some(slot) = found.get_mut(unique) {
                *slot = v;
            }
            unique += 1;
        }
    }
    unique
}

/// 2, 3, 5, 7, 11, 13, ...: the next trial divisor (2, 3, then `6 j +- 1`).
fn next_trial(q: u64) -> u64 {
    match q {
        2 => 3,
        3 => 5,
        _ if q % 6 == 5 => q + 2,
        _ => q + 4,
    }
}

fn push_stack(stack: &mut [u64; 64], top: &mut usize, v: u64) {
    if let Some(slot) = stack.get_mut(*top) {
        *slot = v;
        *top += 1;
    }
}

fn pop_stack(stack: &[u64; 64], top: &mut usize) -> Option<u64> {
    if *top == 0 {
        return None;
    }
    *top -= 1;
    stack.get(*top).copied()
}

/// A proper divisor of the composite odd `n` (no factor below `2^16`) by Pollard's rho method
/// in Brent's form.
fn rho_divisor(n: u64) -> u64 {
    let mut c = 1_u64;
    loop {
        let f = |x: u64| (mul_mod_u64(x, x, n) + c) % n;
        let (mut x, mut y, mut g, mut r) = (2_u64, 2_u64, 1_u64, 1_u64);
        let mut q = 1_u64;
        let mut ys = y;
        while g == 1 {
            x = y;
            for _ in 0..r {
                y = f(y);
            }
            let mut k = 0;
            while k < r && g == 1 {
                ys = y;
                for _ in 0..(r - k).min(128) {
                    y = f(y);
                    q = mul_mod_u64(q, x.abs_diff(y), n);
                }
                g = gcd_u64(q, n);
                k += 128;
            }
            r *= 2;
        }
        if g == n {
            g = 1;
            while g == 1 {
                ys = f(ys);
                g = gcd_u64(x.abs_diff(ys), n);
            }
        }
        if g != n {
            return g;
        }
        c += 1;
    }
}

/// The greatest common divisor of two `u64` (`gcd(0, 0) = 0`).
pub(crate) fn gcd_u64(a: u64, b: u64) -> u64 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// A `u64` that is below `2^32` as `u32` (the callers reduce modulo a `u32` first).
pub(crate) fn narrow(a: u64) -> u32 {
    u32::try_from(a).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::{
        MAX_PRIME_FACTORS, distinct_prime_factors, is_prime_u64, next_trial, pow_mod_u64,
        rho_divisor,
    };

    fn factors(n: u64) -> ([u64; MAX_PRIME_FACTORS], usize) {
        let mut out = [0; MAX_PRIME_FACTORS];
        let c = distinct_prime_factors(n, &mut out);
        (out, c)
    }

    #[test]
    fn factors_of_known_numbers() {
        let (f, c) = factors(1);
        assert_eq!(c, 0);
        assert_eq!(f[0], 0);
        let (f, c) = factors(360);
        assert_eq!(&f[..c], &[2, 3, 5]);
        // 2^64 - 1 = 3 5 17 257 641 65537 6700417.
        let (f, c) = factors(u64::MAX);
        assert_eq!(&f[..c], &[3, 5, 17, 257, 641, 65_537, 6_700_417]);
        // Two primes above 2^16: (2^31 - 1)(2^31 - 19).
        let n = 2_147_483_647_u64 * 2_147_483_629;
        let (f, c) = factors(n);
        assert_eq!(&f[..c], &[2_147_483_629, 2_147_483_647]);
        // A square of a prime above 2^16 times a prime: 65537^2 * 1000003.
        let n = 65_537_u64 * 65_537 * 1_000_003;
        let (f, c) = factors(n);
        assert_eq!(&f[..c], &[65_537, 1_000_003]);
    }

    #[test]
    fn primes_u64() {
        assert!(is_prime_u64(18_446_744_073_709_551_557));
        assert!(!is_prime_u64(3_825_123_056_546_413_051));
        assert!(is_prime_u64(2_305_843_009_213_693_951));
        assert!(!is_prime_u64(1));
        assert_eq!(pow_mod_u64(5, 0, 1), 0);
    }

    /// The trial wheel must visit both residue classes and the two initial primes.
    #[test]
    fn mutant_trial_wheel_steps() {
        for (q, expected) in [(2, 3), (3, 5), (5, 7), (7, 11), (11, 13), (13, 17)] {
            assert_eq!(next_trial(q), expected);
        }
    }

    /// Prime squares exercise equality at the trial-division stopping boundary.
    #[test]
    fn mutant_factor_square_boundaries() {
        for p in [2_u64, 3, 5, 7, 61, 251, 65_521, 65_537] {
            let (out, count) = factors(p * p);
            assert_eq!(count, 1, "{p}");
            assert_eq!(out.first(), Some(&p));
        }
    }

    /// A proper divisor must split the input even when a rho batch collapses.
    #[test]
    fn mutant_rho_proper_divisors() {
        #[cfg(feature = "std")]
        check_rho_with_timeout(assert_rho_proper_divisors);
        #[cfg(not(feature = "std"))]
        assert_rho_proper_divisors();
    }

    #[cfg(feature = "std")]
    fn check_rho_with_timeout(check: fn()) {
        use core::time::Duration;
        use std::{sync::mpsc, thread};

        // A thread keeps the runner's environment when testing a foreign executable.
        // A stalled worker is detached on timeout; it cannot delay test-process exit.
        let (sender, receiver) = mpsc::sync_channel(1);
        let worker = thread::spawn(move || {
            check();
            let _ = sender.send(());
        });
        assert!(
            receiver.recv_timeout(Duration::from_secs(2)).is_ok(),
            "proper-divisor assertions failed or rho search stalled"
        );
        worker.join().unwrap();
    }

    /// Given a failed worker assertion, the watchdog must fail instead of reporting success.
    #[cfg(feature = "std")]
    #[test]
    #[should_panic(expected = "proper-divisor assertions failed")]
    fn rho_watchdog_propagates_assertion_failure() {
        check_rho_with_timeout(|| panic!("worker assertion failure"));
    }

    fn assert_rho_proper_divisors() {
        for (p, q) in [
            (65_537_u64, 65_537),
            (65_537, 65_539),
            (67_961, 67_961),
            (144_757, 868_537),
            (4_294_967_291, 4_294_967_291),
        ] {
            let n = p * q;
            let d = rho_divisor(n);
            assert!(d > 1 && d < n, "{n}: {d}");
            assert_eq!(n % d, 0);
        }
    }

    /// Repeated factors must not displace a different factor from the output buffer.
    #[test]
    fn mutant_factors_high_multiplicity() {
        for n in (16..=56).map(|e| 67_u64 << e).chain([3_u64.pow(30) * 67]) {
            let (out, count) = factors(n);
            let expected = if n % 2 == 0 { 2 } else { 3 };
            assert_eq!(count, 2);
            assert_eq!(out.first(), Some(&expected));
            assert_eq!(out.get(1), Some(&67));
        }
    }

    /// A large prime must survive trial division without changing the factor list.
    #[test]
    fn mutant_factors_large_prime() {
        let p = 18_446_744_073_709_551_557;
        let (out, count) = factors(p);
        assert_eq!(count, 1);
        assert_eq!(out.first(), Some(&p));
    }

    /// Trial division must remove repeated small factors before the bounded output fills.
    #[test]
    fn mutant_factors_repeated_fives() {
        let (out, count) = factors(5_u64.pow(18) * 79);
        assert_eq!(count, 2);
        assert_eq!(out.first(), Some(&5));
        assert_eq!(out.get(1), Some(&79));
    }

    #[test]
    fn modular_helpers_preserve_units_zero_and_large_residues() {
        // Given unit/zero residues, when powering or multiplying, then exact identities hold.
        assert_eq!(super::mul_mod_u64(u64::MAX - 1, u64::MAX - 1, u64::MAX), 1);
        assert_eq!(super::mul_mod_u64(0, 17, 19), 0);
        assert_eq!(pow_mod_u64(u64::MAX - 1, 1, u64::MAX), u64::MAX - 1);
        assert_eq!(pow_mod_u64(0, 0, 7), 1);
        assert_eq!(pow_mod_u64(0, 1, 7), 0);
        assert_eq!(pow_mod_u64(6, u64::MAX, 7), 6);
        assert_eq!(pow_mod_u64(6, u64::MAX - 1, 7), 1);
        assert_eq!(super::gcd_u64(0, 0), 0);
        assert_eq!(super::gcd_u64(0, 21), 21);
        assert_eq!(super::gcd_u64(21, 0), 21);
        assert_eq!(super::gcd_u64(21, 14), 7);
        assert_eq!(super::narrow(u64::from(u32::MAX)), u32::MAX);
    }

    #[test]
    fn strong_prime_test_covers_both_accepting_residues() {
        // 17 is prime; 9 is composite and fails the strong test to base two.
        assert!(super::strong_probable_prime(17, 1, 4, 17));
        assert!(super::strong_probable_prime(17, 1, 4, 1));
        assert!(super::strong_probable_prime(17, 1, 4, 16));
        assert!(super::strong_probable_prime(17, 1, 4, 2));
        assert!(!super::strong_probable_prime(9, 1, 3, 2));
        for n in [0, 1, 4095, 4096, 4097, 67 * 67] {
            assert!(!is_prime_u64(n));
        }
    }
}
