//! Exact finite-field and coding-theory math: the prime field GF(p) and the extension fields
//! GF(p^m), polynomials over GF(p) with irreducibility tests and factoring, Hamming,
//! Reed-Muller, Reed-Solomon and binary BCH codes, weight distributions, the dual weight
//! distribution (the `MacWilliams` identity) and bounds on the size of codes.
//!
//! Every value is an exact integer: there is no floating-point arithmetic and no tolerance.
//! Sizes are fixed and small (`p < 2^32`, polynomial degree at most [`MAX_DEGREE`], binary
//! codewords in a `u64`); results go to caller slices or are returned by value. A function
//! returns its value or an [`Error`].
//!
//! Field types, factoring functions and coding functions are available at the crate root.
//! Polynomial arithmetic stays under [`poly`], for example
//! `ricemath_finite_fields_codes::poly::gcd`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing and has no
//! dependency.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_finite_fields_codes::{Fp, poly};
//! let f = Fp::new(13).unwrap();
//! assert_eq!(f.inv(5), Ok(8));
//! assert_eq!(f.primitive_root(), 2);
//! // x^3 + 2x + 1 at x = 3: 27 + 6 + 1 = 34 = 8 mod 13.
//! assert_eq!(poly::eval(f, &[1, 2, 0, 1], 3), Ok(8));
//! ```
//! Root paths cover every function module (polynomial arithmetic stays under `poly`).
//!
//! ```
//! use ricemath_finite_fields_codes as ff;
//! let f = ff::Fp::new(2)?;
//! let _extension = ff::ExtField::new(f, &[1, 1, 1])?;
//! assert!(ff::MAX_EXT_DEGREE >= 2);
//! assert!(ff::is_prime(2));
//! assert_eq!(ff::poly::eval(f, &[1, 1], 1)?, 0);
//! assert!(ff::is_irreducible(f, &[1, 1, 1])?);
//! let mut factors = [ff::Factor::EMPTY; ff::MAX_LEN];
//! ff::squarefree_factorization(f, &[1, 1, 1], &mut factors)?;
//! ff::factor(f, &[1, 1, 1], &mut factors)?;
//! assert_eq!(ff::hamming_encode(3, 0)?, 0);
//! assert_eq!(ff::rm_dimension(1, 3)?, 4);
//! assert_eq!(ff::krawtchouk(2, 3, 0, 0)?, 1);
//! assert_eq!(ff::sphere_volume(2, 3, 0)?, 1);
//! let mut out = [0; ff::MAX_LEN];
//! let prime = ff::Fp::new(7)?;
//! ff::rs_generator(prime, 6, 2, 3, &mut out)?;
//! assert_eq!(ff::rs_decode(prime, 6, 2, 3, &[0; 6], &mut out)?, 0);
//! assert_eq!(ff::bch_encode(3, 11, 1, 0)?, 0);
//! assert_eq!(ff::bch_decode(3, 11, 1, 0)?.codeword, 0);
//! # Ok::<(), ff::Error>(())
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod number;
mod types;

pub mod field;
pub mod poly;

pub mod bch;
pub mod bch_decode;
pub mod bounds;
pub mod ext;
pub mod factor;
pub mod hamming;
pub mod irreducible;
pub mod ntt;
pub mod reed_muller;
pub mod reed_solomon;
pub mod rs_decode;
pub mod rs_gf2m;
pub mod sqfree;
pub mod weights;

pub use error::Error;
pub use number::{ExactNumber, Fraction};
pub use field::Fp;
pub use types::{BinaryDecoded, Factor, MAX_DEGREE, MAX_LEN};

pub use bch::{bch_dimension, bch_encode, bch_generator, bch_syndromes};
pub use bch_decode::bch_decode;
pub use bounds::{
    gilbert_varshamov_bound, griesmer_length, hamming_bound, plotkin_bound, singleton_bound,
    sphere_volume,
};
pub use ext::{ExtField, MAX_EXT_DEGREE};
pub use factor::{equal_degree_factorization, factor};
pub use field::is_prime;
pub use hamming::{
    extended_hamming_decode, extended_hamming_encode, hamming_decode, hamming_encode,
    hamming_syndrome,
};
pub use irreducible::{
    first_irreducible, first_primitive, is_irreducible, is_primitive, order_of_x,
};
pub use reed_muller::{rm_decode, rm_dimension, rm_encode, rm_generator};
pub use reed_solomon::{rs_encode, rs_generator, rs_syndromes};
pub use rs_decode::rs_decode;
pub use sqfree::{distinct_degree_factorization, squarefree_factorization};
pub use weights::{krawtchouk, macwilliams, weight_distribution};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        // Given release metadata, when inspected, then the versions agree.
        assert_eq!(super::VERSION, "0.1.2");
        assert!(include_str!("../Cargo.toml").contains("version = \"0.1.2\""));
        assert!(include_str!("../Cargo.lock").contains("version = \"0.1.2\""));
        assert!(include_str!("../CITATION.cff").contains("version: 0.1.2"));

        // Given the report, when reading the table, then all counts match.
        let readme = include_str!("../docs/readme-reference-tables.md");
        let report = include_str!("../docs/validation-report.json");
        let rows = || {
            readme
                .lines()
                .skip_while(|line| !line.starts_with("| Function | What it gives |"))
                .take_while(|line| line.starts_with('|'))
                .filter(|line| line.starts_with("| `"))
        };
        assert_eq!(rows().count(), 81);
        let mut functions = 0;
        for entry in report.trim().trim_start_matches('{').split("},\"") {
            let Some((name, data)) = entry.split_once("\": {") else {
                assert!(entry.is_empty(), "malformed report entry");
                continue;
            };
            let name = name.trim_start_matches('"');
            let row = rows().find(|line| line.split('`').nth(1) == Some(name));
            assert!(row.is_some(), "missing function {name}");
            let mut columns = row.into_iter().flat_map(|line| line.split(" | ")).skip(3);
            for key in ["\"value_rows\": ", "\"error_rows\": "] {
                let count = data
                    .split_once(key)
                    .and_then(|(_, tail)| tail.split(|c: char| !c.is_ascii_digit()).next());
                assert!(count.is_some(), "missing count for {name}");
                assert_eq!(columns.next(), count, "fixture count for {name}");
            }
            functions += 1;
        }
        assert_eq!(functions, 81);

        // Given the checklist, when inspected, then owner commands and evidence exist.
        let checklist = include_str!("../docs/release-checklist-0.1.md");
        for required in [
            "cat LICENSE-MIT LICENSE-APACHE NOTICE PROVENANCE.md",
            "cargo package --list --allow-dirty --offline",
            "remove `publish = false`",
            "cargo publish --dry-run",
            "git tag -a v0.1.0",
            "git push",
            "Package inventory: PASS",
            "GATE GREEN",
        ] {
            assert!(
                checklist.contains(required),
                "missing checklist item {required}"
            );
        }
    }
}
