//! The fixed sizes and the small result types that several modules share (design point C2).

/// The largest degree of an input polynomial over GF(p). A product of two such polynomials
/// (degree up to `2 MAX_DEGREE`) is a valid output of [`poly::mul`](crate::poly::mul).
pub const MAX_DEGREE: usize = 64;

/// The largest length (`MAX_DEGREE + 1` coefficients) of an input polynomial, and the length
/// of [`Factor::coeffs`].
pub const MAX_LEN: usize = MAX_DEGREE + 1;

/// One entry of a factor list: a monic polynomial over GF(p) and a count.
///
/// The polynomial is `coeffs[..len]`, lowest degree first; `coeffs[len..]` is zero. The count
/// `multiplicity` is the exponent of the factor in a factorization; in the result of
/// `sqfree::distinct_degree_factorization` it is the degree of each irreducible factor of the
/// part (the module doc of each function says which).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Factor {
    /// The exponent of the factor, or the degree of its irreducible factors (see above).
    pub multiplicity: u32,
    /// The number of coefficients (the degree plus 1).
    pub len: usize,
    /// The coefficients, lowest degree first, zero from `len` on.
    pub coeffs: [u32; MAX_LEN],
}

impl Factor {
    /// The empty entry: multiplicity 0, no coefficients. Use it to fill an output slice.
    pub const EMPTY: Self = Self {
        multiplicity: 0,
        len: 0,
        coeffs: [0; MAX_LEN],
    };

    /// Returns the coefficients belonging to one stored polynomial factor. Use it to read the
    /// factor without the unused padding in its fixed-size buffer.
    ///
    /// The polynomial `coeffs[..len]` (empty when `len` is above `MAX_LEN`).
    ///
    /// # Usage
    ///
    /// Reads the polynomial of an entry as a slice, lowest degree first; use it rather than
    /// `coeffs`, which is padded with zeros to [`MAX_LEN`] entries. `len` counts coefficients
    /// (degree plus 1). Common mistakes: taking `len` for the degree. [`Factor::EMPTY`], and an entry
    /// with `len` above [`MAX_LEN`], give an empty slice. This method cannot fail.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_finite_fields_codes::{squarefree_factorization, Factor, Fp};
    /// let mut out = [Factor::EMPTY; 2];
    /// squarefree_factorization(Fp::new(2).unwrap(), &[1, 0, 1], &mut out).unwrap();
    /// assert_eq!(out[0].poly(), &[1, 1]);
    /// assert!(out[1].poly().is_empty());
    /// ```
    ///
    /// # See also
    ///
    /// - [`squarefree_factorization`](crate::squarefree_factorization): fills entries by exponent.
    /// - [`distinct_degree_factorization`](crate::distinct_degree_factorization): entries by degree.
    /// - [`factor`](crate::factor()): entries for the irreducible factors.
    ///
    /// Reading aid: [Polynomial factors](https://en.wikipedia.org/wiki/Factorization_of_polynomials_over_finite_fields).
    ///
    /// # References
    /// - Method: `docs/methods/types.md#factorpoly`.
    #[must_use]
    pub fn poly(&self) -> &[u32] {
        self.coeffs.get(..self.len).unwrap_or(&[])
    }
}

/// The result of a decoder of a binary code whose words fit a `u64` (bit `i` is coordinate
/// `i`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BinaryDecoded {
    /// The codeword the decoder chose.
    pub codeword: u64,
    /// The message of that codeword (the encoder of the code maps it to `codeword`).
    pub message: u64,
    /// The number of coordinates in which the received word and `codeword` differ.
    pub errors: u32,
}

#[cfg(test)]
mod tests {
    use super::{Factor, MAX_LEN};

    #[test]
    fn empty_factor() {
        let mut f = Factor::EMPTY;
        assert_eq!(f.poly(), []);
        f.len = MAX_LEN + 1;
        assert_eq!(f.poly(), []);
        f.len = 2;
        assert_eq!(f.poly(), &[0, 0]);
    }
}
