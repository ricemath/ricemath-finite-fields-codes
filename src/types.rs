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

    /// The polynomial `coeffs[..len]` (empty when `len` is above `MAX_LEN`).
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
