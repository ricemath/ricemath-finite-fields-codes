//! The Rust code blocks of the documentation pages, one test per block (page and block name).

#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::Error;

#[test]
fn readme_reed_solomon_quick_start() -> Result<(), Error> {
    use ricemath_finite_fields_codes::{Fp, rs_decode, rs_encode};

    let gf7 = Fp::new(7)?;
    let (mut sent, mut fixed) = ([0; 6], [0; 6]);
    rs_encode(gf7, 6, 2, 3, &[4, 5], &mut sent)?; // n = 6, k = 2, alpha = 3
    let mut received = sent;
    received[0] = gf7.add(received[0], 1);
    received[3] = gf7.add(received[3], 2);
    let errors = rs_decode(gf7, 6, 2, 3, &received, &mut fixed)?;
    assert_eq!((errors, fixed), (2, sent));
    assert_eq!(fixed[4..], [4, 5]); // the message is in the high positions
    Ok(())
}

#[test]
fn readme_errors_and_input_rules() -> Result<(), Error> {
    use ricemath_finite_fields_codes::{Error, Fp, plotkin_bound};

    assert_eq!(Fp::new(13)?.inv(0), Err(Error::NoInverse));
    assert!(matches!(Fp::new(12), Err(Error::InvalidInput { .. })));
    assert!(matches!(plotkin_bound(10, 2), Err(Error::NoValue { .. })));
    Ok(())
}

#[test]
fn guide_prime_field_inverse_and_order() -> Result<(), Error> {
    use ricemath_finite_fields_codes::Fp;

    let gf7 = Fp::new(7)?;
    let inverse = gf7.inv(3)?;
    assert_eq!(gf7.mul(3, inverse), 1); // 3 * 5 = 15 = 1 mod 7
    assert_eq!(gf7.order(3)?, 6);
    assert_eq!(gf7.primitive_root(), 3);
    assert_eq!(gf7.pow(3, 6), 1);
    Ok(())
}

#[test]
fn guide_prime_field_prime_test_and_errors() -> Result<(), Error> {
    use ricemath_finite_fields_codes::{Error, Fp, is_prime};

    assert!(is_prime(4_294_967_291)); // the largest prime below 2^32
    assert!(!is_prime(4_294_967_295));
    assert!(matches!(Fp::new(15), Err(Error::InvalidInput { .. })));
    let gf7 = Fp::new(7)?;
    assert_eq!(gf7.div(1, 0), Err(Error::NoInverse));
    assert_eq!(gf7.add(9, 5), 0); // 9 is reduced mod 7 first
    assert!(matches!(gf7.order(0), Err(Error::InvalidInput { .. })));
    Ok(())
}

#[test]
fn guide_extension_field_multiply_and_invert() -> Result<(), Error> {
    use ricemath_finite_fields_codes::{ExtField, Fp};

    // GF(2^3) = GF(2)[x] / (x^3 + x + 1); coefficients lowest degree first.
    let gf8 = ExtField::new(Fp::new(2)?, &[1, 1, 0, 1])?;
    let (mut product, mut inverse, mut check) = ([0; 3], [0; 3], [0; 3]);
    gf8.mul(&[0, 1, 0], &[0, 0, 1], &mut product)?; // x * x^2 = x^3 = x + 1
    assert_eq!(product, [1, 1, 0]);
    gf8.inv(&[0, 1, 0], &mut inverse)?;
    gf8.mul(&[0, 1, 0], &inverse, &mut check)?;
    assert_eq!(check, [1, 0, 0]);
    assert_eq!(gf8.degree(), 3);
    Ok(())
}

#[test]
fn guide_irreducible_test_and_first_polynomial() -> Result<(), Error> {
    use ricemath_finite_fields_codes::{
        Fp, first_irreducible, first_primitive, is_irreducible, is_primitive, order_of_x,
    };

    let gf2 = Fp::new(2)?;
    assert!(is_irreducible(gf2, &[1, 1, 0, 1])?); // x^3 + x + 1
    assert!(!is_irreducible(gf2, &[1, 0, 1])?); // x^2 + 1 = (x + 1)^2
    assert_eq!(order_of_x(gf2, &[1, 1, 0, 1])?, 7);
    assert!(is_primitive(gf2, &[1, 1, 0, 1])?);
    let mut out = [0; 4];
    assert_eq!(first_irreducible(gf2, 3, &mut out)?, 4);
    assert_eq!(out, [1, 1, 0, 1]);
    let mut prim = [0; 5];
    let len = first_primitive(gf2, 4, &mut prim)?;
    assert!(is_primitive(gf2, prim.get(..len).unwrap_or(&[]))?);
    Ok(())
}

#[test]
fn guide_irreducible_errors() -> Result<(), Error> {
    use ricemath_finite_fields_codes::{Error, Fp, first_irreducible, order_of_x};

    let gf2 = Fp::new(2)?;
    assert!(matches!(
        order_of_x(gf2, &[1, 0, 1]),
        Err(Error::InvalidInput { .. })
    ));
    let mut small = [0; 2];
    assert!(matches!(
        first_irreducible(gf2, 3, &mut small),
        Err(Error::BufferTooSmall { .. })
    ));
    Ok(())
}

#[test]
fn guide_factor_polynomial_over_gf_p() -> Result<(), Error> {
    use ricemath_finite_fields_codes::{Factor, Fp, factor};

    let gf7 = Fp::new(7)?;
    let mut out = [Factor::EMPTY; 4];
    // x^2 + 6 = x^2 - 1 = (x + 1)(x + 6) over GF(7)
    let count = factor(gf7, &[6, 0, 1], &mut out)?;
    assert_eq!(count, 2);
    assert_eq!(out[0].poly(), &[1, 1]);
    assert_eq!(out[1].poly(), &[6, 1]);
    assert_eq!((out[0].multiplicity, out[1].multiplicity), (1, 1));
    // (x + 1)^2 has one factor with multiplicity 2
    let count = factor(gf7, &[1, 2, 1], &mut out)?;
    assert_eq!((count, out[0].multiplicity), (1, 2));
    Ok(())
}

#[test]
fn guide_factor_equal_degree_and_errors() -> Result<(), Error> {
    use ricemath_finite_fields_codes::{Error, Factor, Fp, equal_degree_factorization, factor};

    let gf7 = Fp::new(7)?;
    let mut out = [Factor::EMPTY; 4];
    let count = equal_degree_factorization(gf7, &[6, 0, 1], 1, &mut out)?;
    assert_eq!(count, 2);
    assert!(matches!(
        factor(gf7, &[0], &mut out),
        Err(Error::InvalidInput { .. })
    ));
    Ok(())
}

#[test]
fn guide_links_and_task_coverage() -> Result<(), Box<dyn core::error::Error>> {
    // Given README task groups, when following guide links, then every page exists and is indexed.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    assert!(index.contains("Which function do I need?"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            let name = path.file_name().ok_or("missing filename")?;
            let name = name.to_string_lossy();
            assert!(index.contains(name.as_ref()) || name == "index.md");
            pages.push(path);
        }
    }
    for path in pages {
        let text = std::fs::read_to_string(&path)?;
        for tail in text.split("](").skip(1) {
            let target = tail.split(')').next().unwrap_or("");
            let base = "https://github.com/ricemath/ricemath-finite-fields-codes/";
            let file = target.split('#').next().unwrap_or("");
            // A README link is absolute: a file of this repository, an issues page or a home page.
            let file = file
                .strip_prefix(&format!("{base}blob/main/"))
                .unwrap_or(file);
            if file.is_empty()
                || file.starts_with(base)
                || file.starts_with("https://justanyone.com")
            {
                continue;
            }
            assert!(!file.contains("://"), "external link in {}", path.display());
            let parent = path.parent().ok_or("page has no parent")?;
            assert!(parent.join(file).is_file(), "{path:?}: {target}");
        }
    }
    Ok(())
}

#[test]
fn guide_hamming_and_reed_muller_correct_errors() -> Result<(), Error> {
    use ricemath_finite_fields_codes::{
        Error, extended_hamming_decode, extended_hamming_encode, hamming_decode, hamming_encode,
        rm_decode, rm_encode,
    };
    let word = hamming_encode(3, 5)?;
    assert_eq!(hamming_decode(3, word ^ 1)?.message, 5);
    let extended = extended_hamming_encode(3, 5)?;
    assert_eq!(extended_hamming_decode(3, extended ^ 1)?.codeword, extended);
    assert_eq!(
        extended_hamming_decode(3, extended ^ 3),
        Err(Error::DecodingFailure)
    );
    let word = rm_encode(1, 3, 5)?;
    assert_eq!(rm_decode(1, 3, word ^ 1)?.message, 5);
    Ok::<(), Error>(())
}

#[test]
fn guide_reed_solomon_encode_and_decode() -> Result<(), Error> {
    use ricemath_finite_fields_codes::{Error, Fp, rs_decode, rs_encode, rs_syndromes};
    let field = Fp::new(7)?;
    let (mut sent, mut fixed, mut syndromes) = ([0; 6], [0; 6], [0; 4]);
    rs_encode(field, 6, 2, 3, &[4, 5], &mut sent)?;
    rs_syndromes(field, 6, 2, 3, &sent, &mut syndromes)?;
    assert_eq!(syndromes, [0; 4]);
    let mut received = sent;
    received[0] = field.add(received[0], 1);
    received[3] = field.add(received[3], 2);
    assert_eq!(rs_decode(field, 6, 2, 3, &received, &mut fixed)?, 2);
    assert_eq!(fixed, sent);
    assert_eq!(fixed[4..], [4, 5]);
    Ok::<(), Error>(())
}

#[test]
fn guide_bch_encode_and_decode() -> Result<(), Error> {
    use ricemath_finite_fields_codes::{
        Error, bch_decode, bch_dimension, bch_encode, bch_syndromes,
    };
    let (m, prim, t) = (3, 0b1011, 1); // x^3 + x + 1
    let k = bch_dimension(m, prim, t)?;
    let sent = bch_encode(m, prim, t, 5)?;
    let mut syndromes = [0; 2];
    bch_syndromes(m, prim, t, sent, &mut syndromes)?;
    assert_eq!(syndromes, [0; 2]);
    let fixed = bch_decode(m, prim, t, sent ^ 1)?;
    assert_eq!((fixed.message, fixed.codeword, fixed.errors), (5, sent, 1));
    assert_eq!(sent >> (7 - k), 5);
    Ok::<(), Error>(())
}

#[test]
fn guide_weight_distribution_and_macwilliams_identity() -> Result<(), Error> {
    use ricemath_finite_fields_codes::{Error, Fp, krawtchouk, macwilliams, weight_distribution};
    let (mut weights, mut dual, mut recovered) = ([0; 4], [0; 4], [0; 4]);
    weight_distribution(Fp::new(2)?, 3, 2, &[1, 1, 0, 0, 1, 1], &mut weights)?;
    assert_eq!(weights, [1, 0, 3, 0]);
    macwilliams(2, 3, 2, &weights, &mut dual)?;
    assert_eq!(dual, [1, 0, 0, 1]);
    macwilliams(2, 3, 1, &dual, &mut recovered)?;
    assert_eq!(recovered, weights);
    assert_eq!(krawtchouk(2, 3, 0, 0)?, 1);
    Ok::<(), Error>(())
}

#[test]
fn guide_code_size_bounds() -> Result<(), Error> {
    use ricemath_finite_fields_codes::{
        Error, gilbert_varshamov_bound, griesmer_length, hamming_bound, plotkin_bound,
        singleton_bound, sphere_volume,
    };
    assert_eq!(sphere_volume(2, 7, 1)?, 8);
    assert_eq!(hamming_bound(2, 7, 3)?, 16);
    assert!(gilbert_varshamov_bound(2, 7, 3)? <= 16);
    assert!(singleton_bound(2, 7, 3)? >= 16);
    assert_eq!(griesmer_length(2, 4, 3)?, 7);
    assert_eq!(sphere_volume(2, 0, 0)?, 1);
    assert!(matches!(plotkin_bound(10, 2), Err(Error::NoValue { .. })));
    let overflow = hamming_bound(2, 128, 3);
    assert!(matches!(overflow, Err(Error::Overflow { .. })));
    Ok::<(), Error>(())
}

// BEGIN GENERATED README EXAMPLES
const README_TEXT: &str = include_str!("../README.md");

fn squeeze(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn example_0() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, rs_decode, rs_encode};
    let gf7 = Fp::new(7)?;
    let (mut sent, mut fixed) = ([0; 6], [0; 6]);
    rs_encode(gf7, 6, 2, 3, &[4, 5], &mut sent)?; // n = 6, k = 2, alpha = 3
    let mut received = sent;
    received[0] = gf7.add(received[0], 1); // damage two symbols
    received[3] = gf7.add(received[3], 2);
    let errors = rs_decode(gf7, 6, 2, 3, &received, &mut fixed)?;
    Ok(format!(
        "{errors} symbols repaired, message {:?}",
        &fixed[4..]
    ))
}

fn example_1() -> Result<String, Error> {
    use ricemath_finite_fields_codes::Fp;
    let gf13 = Fp::new(13)?;
    Ok(format!("{:?} {:?}", gf13.inv(0), Fp::new(12)))
}

fn example_2() -> String {
    use ricemath_finite_fields_codes::Fp;

    format!("{:?} {:?}", Fp::new(7).map(Fp::modulus), Fp::new(12))
}

fn example_3() -> Result<String, Error> {
    use ricemath_finite_fields_codes::Fp;
    let gf7 = Fp::new(7)?;
    Ok(format!("{:?}", gf7.modulus()))
}

fn example_4() -> Result<String, Error> {
    use ricemath_finite_fields_codes::Fp;
    let gf7 = Fp::new(7)?;
    Ok(format!("{:?}", gf7.reduce(100)))
}

fn example_5() -> Result<String, Error> {
    use ricemath_finite_fields_codes::Fp;
    let gf7 = Fp::new(7)?;
    Ok(format!("{:?}", gf7.add(5, 4)))
}

fn example_6() -> Result<String, Error> {
    use ricemath_finite_fields_codes::Fp;
    let gf7 = Fp::new(7)?;
    Ok(format!("{:?}", gf7.sub(2, 5)))
}

fn example_7() -> Result<String, Error> {
    use ricemath_finite_fields_codes::Fp;
    let gf7 = Fp::new(7)?;
    Ok(format!("{:?}", gf7.neg(3)))
}

fn example_8() -> Result<String, Error> {
    use ricemath_finite_fields_codes::Fp;
    let gf7 = Fp::new(7)?;
    Ok(format!("{:?}", gf7.mul(3, 5)))
}

fn example_9() -> Result<String, Error> {
    use ricemath_finite_fields_codes::Fp;
    let gf7 = Fp::new(7)?;
    Ok(format!("{:?}", gf7.pow(3, 6)))
}

fn example_10() -> Result<String, Error> {
    use ricemath_finite_fields_codes::Fp;
    let gf7 = Fp::new(7)?;
    Ok(format!("{:?}", gf7.inv(3)))
}

fn example_11() -> Result<String, Error> {
    use ricemath_finite_fields_codes::Fp;
    let gf7 = Fp::new(7)?;
    Ok(format!("{:?}", gf7.div(1, 3)))
}

fn example_12() -> Result<String, Error> {
    use ricemath_finite_fields_codes::Fp;
    let gf7 = Fp::new(7)?;
    Ok(format!("{:?}", gf7.order(3)))
}

fn example_13() -> Result<String, Error> {
    use ricemath_finite_fields_codes::Fp;
    let gf7 = Fp::new(7)?;
    Ok(format!("{:?}", gf7.primitive_root()))
}

fn example_14() -> String {
    use ricemath_finite_fields_codes::is_prime;

    format!("{:?}", is_prime(4_294_967_291))
}

fn example_15() -> String {
    use ricemath_finite_fields_codes::poly;

    format!("{:?}", poly::degree(&[1, 2, 0, 3, 0]))
}

fn example_16() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, poly};
    let gf7 = Fp::new(7)?;
    let mut out = [0; 8];
    let len = poly::add(gf7, &[1, 2, 3], &[6, 6], &mut out)?;
    Ok(format!("{:?}", &out[..len]))
}

fn example_17() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, poly};
    let gf7 = Fp::new(7)?;
    let mut out = [0; 8];
    let len = poly::sub(gf7, &[1, 2, 3], &[6, 6], &mut out)?;
    Ok(format!("{:?}", &out[..len]))
}

fn example_18() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, poly};
    let gf7 = Fp::new(7)?;
    let mut out = [0; 8];
    let len = poly::scale(gf7, &[1, 2, 3], 3, &mut out)?;
    Ok(format!("{:?}", &out[..len]))
}

fn example_19() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, poly};
    let gf7 = Fp::new(7)?;
    let mut out = [0; 8];
    let len = poly::mul(gf7, &[1, 1], &[1, 1], &mut out)?;
    Ok(format!("{:?}", &out[..len]))
}

fn example_20() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, poly};
    let gf7 = Fp::new(7)?;
    let (mut q, mut r) = ([0; 8], [0; 8]);
    let (nq, nr) = poly::div_rem(gf7, &[2, 0, 0, 1], &[1, 1], &mut q, &mut r)?;
    Ok(format!("{:?} {:?}", &q[..nq], &r[..nr]))
}

fn example_21() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, poly};
    let gf7 = Fp::new(7)?;
    let mut out = [0; 8];
    let len = poly::rem(gf7, &[2, 0, 0, 1], &[1, 1], &mut out)?;
    Ok(format!("{:?}", &out[..len]))
}

fn example_22() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, poly};
    let gf7 = Fp::new(7)?;
    let mut out = [0; 8];
    let len = poly::monic(gf7, &[1, 2, 3], &mut out)?;
    Ok(format!("{:?}", &out[..len]))
}

fn example_23() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, poly};
    let gf7 = Fp::new(7)?;
    let mut out = [0; 8];
    // (x + 1)(x + 2) and (x + 1)(x + 3)
    let len = poly::gcd(gf7, &[2, 3, 1], &[3, 4, 1], &mut out)?;
    Ok(format!("{:?}", &out[..len]))
}

fn example_24() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, poly};
    let gf7 = Fp::new(7)?;
    Ok(format!("{:?}", poly::eval(gf7, &[1, 2, 3], 4)))
}

fn example_25() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, poly};
    let gf7 = Fp::new(7)?;
    let mut out = [0; 8];
    let len = poly::derivative(gf7, &[1, 2, 3], &mut out)?;
    Ok(format!("{:?}", &out[..len]))
}

fn example_26() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, poly};
    let gf7 = Fp::new(7)?;
    let mut out = [0; 8];
    let len = poly::mul_mod(gf7, &[1, 1], &[1, 1], &[1, 0, 1], &mut out)?;
    Ok(format!("{:?}", &out[..len]))
}

fn example_27() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, poly};
    let gf7 = Fp::new(7)?;
    let mut out = [0; 8];
    let len = poly::pow_mod(gf7, &[0, 1], 5, &[1, 0, 1], &mut out)?;
    Ok(format!("{:?}", &out[..len]))
}

fn example_28() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{ExtField, Fp};
    let gf2 = Fp::new(2)?;
    let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1
    Ok(format!(
        "{:?} {:?}",
        gf8.degree(),
        ExtField::new(gf2, &[1, 1, 0]).is_err()
    ))
}

fn example_29() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{ExtField, Fp};
    let gf2 = Fp::new(2)?;
    let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
    let mut out = [0; 3];
    gf8.add(&[1, 0, 1], &[1, 1, 0], &mut out)?;
    Ok(format!("{out:?}"))
}

fn example_30() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{ExtField, Fp};
    let gf2 = Fp::new(2)?;
    let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
    let mut out = [0; 3];
    gf8.sub(&[1, 0, 1], &[1, 1, 0], &mut out)?;
    Ok(format!("{out:?}"))
}

fn example_31() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{ExtField, Fp};
    let gf2 = Fp::new(2)?;
    let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
    let mut out = [0; 3];
    gf8.mul(&[1, 0, 1], &[1, 1, 0], &mut out)?;
    Ok(format!("{out:?}"))
}

fn example_32() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{ExtField, Fp};
    let gf2 = Fp::new(2)?;
    let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
    let mut out = [0; 3];
    gf8.inv(&[0, 1, 0], &mut out)?;
    Ok(format!("{out:?}"))
}

fn example_33() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{ExtField, Fp};
    let gf2 = Fp::new(2)?;
    let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
    let mut out = [0; 3];
    gf8.pow(&[0, 1, 0], 5, &mut out)?;
    Ok(format!("{out:?}"))
}

fn example_34() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{ExtField, Fp};
    let gf2 = Fp::new(2)?;
    let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
    let mut out = [0; 3];
    gf8.frobenius(&[0, 1, 0], &mut out)?;
    Ok(format!("{out:?}"))
}

fn example_35() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{ExtField, Fp};
    let gf2 = Fp::new(2)?;
    let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
    Ok(format!("{:?}", gf8.trace(&[1, 0, 1])))
}

fn example_36() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{ExtField, Fp};
    let gf2 = Fp::new(2)?;
    let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
    Ok(format!("{:?}", gf8.norm(&[1, 0, 1])))
}

fn example_37() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{ExtField, Fp};
    let gf2 = Fp::new(2)?;
    let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
    let mut out = [0; 4];
    let len = gf8.min_poly(&[0, 1, 0], &mut out)?;
    Ok(format!("{:?}", &out[..len]))
}

fn example_38() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{ExtField, Fp};
    let gf2 = Fp::new(2)?;
    let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
    Ok(format!("{:?}", gf8.order(&[0, 1, 0])))
}

fn example_39() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, is_irreducible};
    let gf2 = Fp::new(2)?;
    Ok(format!("{:?}", is_irreducible(gf2, &[1, 1, 0, 1])))
}

fn example_40() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, order_of_x};
    let gf2 = Fp::new(2)?;
    Ok(format!("{:?}", order_of_x(gf2, &[1, 1, 0, 1])))
}

fn example_41() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, is_primitive};
    let gf2 = Fp::new(2)?;
    Ok(format!("{:?}", is_primitive(gf2, &[1, 1, 0, 1])))
}

fn example_42() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, first_irreducible};
    let gf2 = Fp::new(2)?;
    let mut out = [0; 8];
    let len = first_irreducible(gf2, 3, &mut out)?;
    Ok(format!("{:?}", &out[..len]))
}

fn example_43() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, first_primitive};
    let gf2 = Fp::new(2)?;
    let mut out = [0; 8];
    let len = first_primitive(gf2, 4, &mut out)?;
    Ok(format!("{:?}", &out[..len]))
}

fn example_44() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Factor, Fp, squarefree_factorization};
    let gf7 = Fp::new(7)?;
    let mut out = [Factor::EMPTY; 4];
    // (x + 1)^2 (x + 2)
    let count = squarefree_factorization(gf7, &[2, 5, 4, 1], &mut out)?;
    let parts: Vec<_> = out[..count]
        .iter()
        .map(|g| (g.multiplicity, g.poly()))
        .collect();
    Ok(format!("{parts:?}"))
}

fn example_45() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Factor, Fp, distinct_degree_factorization};
    let gf7 = Fp::new(7)?;
    let mut out = [Factor::EMPTY; 4];
    // (x + 1)(x^2 + 1)
    let count = distinct_degree_factorization(gf7, &[1, 1, 1, 1], &mut out)?;
    let parts: Vec<_> = out[..count]
        .iter()
        .map(|g| (g.multiplicity, g.poly()))
        .collect();
    Ok(format!("{parts:?}"))
}

fn example_46() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Factor, Fp, equal_degree_factorization};
    let gf7 = Fp::new(7)?;
    let mut out = [Factor::EMPTY; 4];
    // (x + 1)(x + 2): two factors of degree 1
    let count = equal_degree_factorization(gf7, &[2, 3, 1], 1, &mut out)?;
    let parts: Vec<_> = out[..count].iter().map(Factor::poly).collect();
    Ok(format!("{parts:?}"))
}

fn example_47() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Factor, Fp, factor};
    let gf7 = Fp::new(7)?;
    let mut out = [Factor::EMPTY; 4];
    // (x + 1)^2 (x + 2)
    let count = factor(gf7, &[2, 5, 4, 1], &mut out)?;
    let parts: Vec<_> = out[..count]
        .iter()
        .map(|g| (g.multiplicity, g.poly()))
        .collect();
    Ok(format!("{parts:?}"))
}

fn example_48() -> String {
    use ricemath_finite_fields_codes::hamming_encode;

    format!("{:?}", hamming_encode(3, 0b1011))
}

fn example_49() -> String {
    use ricemath_finite_fields_codes::hamming_syndrome;

    format!("{:?}", hamming_syndrome(3, 0b001_0011))
}

fn example_50() -> String {
    use ricemath_finite_fields_codes::hamming_decode;

    format!("{:?}", hamming_decode(3, 0b001_0011))
}

fn example_51() -> String {
    use ricemath_finite_fields_codes::extended_hamming_encode;

    format!("{:?}", extended_hamming_encode(3, 0b1011))
}

fn example_52() -> String {
    use ricemath_finite_fields_codes::extended_hamming_decode;

    format!("{:?}", extended_hamming_decode(3, 0b001_0011))
}

fn example_53() -> String {
    use ricemath_finite_fields_codes::bch_generator;
    // m = 4, prim = x^4 + x + 1, t = 2
    format!("{:?}", bch_generator(4, 0b10011, 2))
}

fn example_54() -> String {
    use ricemath_finite_fields_codes::bch_dimension;
    // m = 4, prim = x^4 + x + 1, t = 2
    format!("{:?}", bch_dimension(4, 0b10011, 2))
}

fn example_55() -> String {
    use ricemath_finite_fields_codes::bch_encode;
    // m = 4, prim = x^4 + x + 1, t = 2
    format!("{:?}", bch_encode(4, 0b10011, 2, 0b10110))
}

fn example_56() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{bch_encode, bch_syndromes};
    let word = bch_encode(4, 0b10011, 2, 0b10110)? ^ 0b100; // one bit is wrong
    let mut out = [0; 4];
    bch_syndromes(4, 0b10011, 2, word, &mut out)?;
    Ok(format!("{out:?}"))
}

fn example_57() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{bch_decode, bch_encode};
    let word = bch_encode(4, 0b10011, 2, 0b10110)? ^ 0b1001; // two bits are wrong
    Ok(format!("{:?}", bch_decode(4, 0b10011, 2, word)))
}

fn example_58() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, rs_generator};
    let gf7 = Fp::new(7)?;
    let mut out = [0; 5];
    let len = rs_generator(gf7, 6, 2, 3, &mut out)?; // n = 6, k = 2, alpha = 3
    Ok(format!("{:?}", &out[..len]))
}

fn example_59() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, rs_encode};
    let gf7 = Fp::new(7)?;
    let mut out = [0; 6];
    rs_encode(gf7, 6, 2, 3, &[4, 5], &mut out)?;
    Ok(format!("{out:?}"))
}

fn example_60() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, rs_encode, rs_syndromes};
    let gf7 = Fp::new(7)?;
    let mut word = [0; 6];
    rs_encode(gf7, 6, 2, 3, &[4, 5], &mut word)?;
    word[1] = gf7.add(word[1], 1); // one symbol is wrong
    let mut out = [0; 4];
    rs_syndromes(gf7, 6, 2, 3, &word, &mut out)?;
    Ok(format!("{out:?}"))
}

fn example_61() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, rs_decode, rs_encode};
    let gf7 = Fp::new(7)?;
    let mut word = [0; 6];
    rs_encode(gf7, 6, 2, 3, &[4, 5], &mut word)?;
    word[1] = gf7.add(word[1], 1); // two symbols are wrong
    word[4] = gf7.add(word[4], 2);
    let mut out = [0; 6];
    let count = rs_decode(gf7, 6, 2, 3, &word, &mut out)?;
    Ok(format!("{count:?} {out:?}"))
}

fn example_62() -> String {
    use ricemath_finite_fields_codes::rm_dimension;

    format!("{:?}", rm_dimension(1, 3))
}

fn example_63() -> Result<String, Error> {
    use ricemath_finite_fields_codes::rm_generator;
    let mut rows = [0; 8];
    let count = rm_generator(1, 3, &mut rows)?;
    Ok(format!("{:?}", &rows[..count]))
}

fn example_64() -> String {
    use ricemath_finite_fields_codes::rm_encode;

    format!("{:?}", rm_encode(1, 3, 0b1010))
}

fn example_65() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{rm_decode, rm_encode};
    let word = rm_encode(1, 3, 0b1010)? ^ 0b0001_0000; // one bit is wrong
    Ok(format!("{:?}", rm_decode(1, 3, word)))
}

fn example_66() -> String {
    use ricemath_finite_fields_codes::sphere_volume;

    format!("{:?}", sphere_volume(2, 7, 1))
}

fn example_67() -> String {
    use ricemath_finite_fields_codes::singleton_bound;

    format!("{:?}", singleton_bound(2, 7, 3))
}

fn example_68() -> String {
    use ricemath_finite_fields_codes::hamming_bound;

    format!("{:?}", hamming_bound(2, 7, 3))
}

fn example_69() -> String {
    use ricemath_finite_fields_codes::gilbert_varshamov_bound;

    format!("{:?}", gilbert_varshamov_bound(2, 7, 3))
}

fn example_70() -> String {
    use ricemath_finite_fields_codes::plotkin_bound;

    format!("{:?}", plotkin_bound(8, 5))
}

fn example_71() -> String {
    use ricemath_finite_fields_codes::griesmer_length;

    format!("{:?}", griesmer_length(2, 4, 3))
}

fn example_72() -> Result<String, Error> {
    use ricemath_finite_fields_codes::{Fp, weight_distribution};
    let gf2 = Fp::new(2)?;
    // the generator matrix of a [7, 4] Hamming code, one row after the other
    let generator = [
        1, 0, 0, 0, 1, 1, 0, 0, 1, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 1, 1, 0, 0, 0, 1, 1, 1, 1,
    ];
    let mut out = [0; 8];
    weight_distribution(gf2, 7, 4, &generator, &mut out)?;
    Ok(format!("{out:?}"))
}

fn example_73() -> String {
    use ricemath_finite_fields_codes::krawtchouk;

    format!("{:?}", krawtchouk(2, 7, 2, 3))
}

fn example_74() -> Result<String, Error> {
    use ricemath_finite_fields_codes::macwilliams;
    // the weight counts of the [7, 4] Hamming code: 1, 0, 0, 7, 7, 0, 0, 1
    let mut out = [0; 8];
    macwilliams(2, 7, 4, &[1, 0, 0, 7, 7, 0, 0, 1], &mut out)?;
    Ok(format!("{out:?}"))
}

type Runner = fn() -> Result<String, Error>;

const README_EXAMPLES: &[(&str, &str, Runner)] = &[
    (
        "quick1",
        r#"use ricemath_finite_fields_codes::{Error, Fp, rs_decode, rs_encode};

fn main() -> Result<(), Error> {
    let gf7 = Fp::new(7)?;
    let (mut sent, mut fixed) = ([0; 6], [0; 6]);
    // n = 6, k = 2, alpha = 3
    rs_encode(gf7, 6, 2, 3, &[4, 5], &mut sent)?;
    let mut received = sent;
    received[0] = gf7.add(received[0], 1); // damage two symbols
    received[3] = gf7.add(received[3], 2);
    let errors = rs_decode(gf7, 6, 2, 3, &received, &mut fixed)?;
    println!("{errors} symbols repaired, message {:?}", &fixed[4..]);
    Ok(())
}"#,
        example_0,
    ),
    (
        "quick2",
        r#"use ricemath_finite_fields_codes::{Error, Fp};

fn main() -> Result<(), Error> {
    let gf13 = Fp::new(13)?;
    println!("{:?} {:?}", gf13.inv(0), Fp::new(12));
    Ok(())
}"#,
        example_1,
    ),
    (
        "Fp::new",
        r#"use ricemath_finite_fields_codes::Fp;

println!("{:?} {:?}", Fp::new(7).map(Fp::modulus), Fp::new(12));"#,
        || Ok(example_2()),
    ),
    (
        "Fp::modulus",
        r#"use ricemath_finite_fields_codes::Fp;

let gf7 = Fp::new(7)?;
println!("{:?}", gf7.modulus());"#,
        example_3,
    ),
    (
        "Fp::reduce",
        r#"use ricemath_finite_fields_codes::Fp;

let gf7 = Fp::new(7)?;
println!("{:?}", gf7.reduce(100));"#,
        example_4,
    ),
    (
        "Fp::add",
        r#"use ricemath_finite_fields_codes::Fp;

let gf7 = Fp::new(7)?;
println!("{:?}", gf7.add(5, 4));"#,
        example_5,
    ),
    (
        "Fp::sub",
        r#"use ricemath_finite_fields_codes::Fp;

let gf7 = Fp::new(7)?;
println!("{:?}", gf7.sub(2, 5));"#,
        example_6,
    ),
    (
        "Fp::neg",
        r#"use ricemath_finite_fields_codes::Fp;

let gf7 = Fp::new(7)?;
println!("{:?}", gf7.neg(3));"#,
        example_7,
    ),
    (
        "Fp::mul",
        r#"use ricemath_finite_fields_codes::Fp;

let gf7 = Fp::new(7)?;
println!("{:?}", gf7.mul(3, 5));"#,
        example_8,
    ),
    (
        "Fp::pow",
        r#"use ricemath_finite_fields_codes::Fp;

let gf7 = Fp::new(7)?;
println!("{:?}", gf7.pow(3, 6));"#,
        example_9,
    ),
    (
        "Fp::inv",
        r#"use ricemath_finite_fields_codes::Fp;

let gf7 = Fp::new(7)?;
println!("{:?}", gf7.inv(3));"#,
        example_10,
    ),
    (
        "Fp::div",
        r#"use ricemath_finite_fields_codes::Fp;

let gf7 = Fp::new(7)?;
println!("{:?}", gf7.div(1, 3));"#,
        example_11,
    ),
    (
        "Fp::order",
        r#"use ricemath_finite_fields_codes::Fp;

let gf7 = Fp::new(7)?;
println!("{:?}", gf7.order(3));"#,
        example_12,
    ),
    (
        "Fp::primitive_root",
        r#"use ricemath_finite_fields_codes::Fp;

let gf7 = Fp::new(7)?;
println!("{:?}", gf7.primitive_root());"#,
        example_13,
    ),
    (
        "is_prime",
        r#"use ricemath_finite_fields_codes::is_prime;

println!("{:?}", is_prime(4_294_967_291));"#,
        || Ok(example_14()),
    ),
    (
        "poly::degree",
        r#"use ricemath_finite_fields_codes::poly;

println!("{:?}", poly::degree(&[1, 2, 0, 3, 0]));"#,
        || Ok(example_15()),
    ),
    (
        "poly::add",
        r#"use ricemath_finite_fields_codes::{Fp, poly};

let gf7 = Fp::new(7)?;
let mut out = [0; 8];
let len = poly::add(gf7, &[1, 2, 3], &[6, 6], &mut out)?;
println!("{:?}", &out[..len]);"#,
        example_16,
    ),
    (
        "poly::sub",
        r#"use ricemath_finite_fields_codes::{Fp, poly};

let gf7 = Fp::new(7)?;
let mut out = [0; 8];
let len = poly::sub(gf7, &[1, 2, 3], &[6, 6], &mut out)?;
println!("{:?}", &out[..len]);"#,
        example_17,
    ),
    (
        "poly::scale",
        r#"use ricemath_finite_fields_codes::{Fp, poly};

let gf7 = Fp::new(7)?;
let mut out = [0; 8];
let len = poly::scale(gf7, &[1, 2, 3], 3, &mut out)?;
println!("{:?}", &out[..len]);"#,
        example_18,
    ),
    (
        "poly::mul",
        r#"use ricemath_finite_fields_codes::{Fp, poly};

let gf7 = Fp::new(7)?;
let mut out = [0; 8];
let len = poly::mul(gf7, &[1, 1], &[1, 1], &mut out)?;
println!("{:?}", &out[..len]);"#,
        example_19,
    ),
    (
        "poly::div_rem",
        r#"use ricemath_finite_fields_codes::{Fp, poly};

let gf7 = Fp::new(7)?;
let (mut q, mut r) = ([0; 8], [0; 8]);
let (nq, nr) =
    poly::div_rem(gf7, &[2, 0, 0, 1], &[1, 1], &mut q, &mut r)?;
println!("{:?} {:?}", &q[..nq], &r[..nr]);"#,
        example_20,
    ),
    (
        "poly::rem",
        r#"use ricemath_finite_fields_codes::{Fp, poly};

let gf7 = Fp::new(7)?;
let mut out = [0; 8];
let len = poly::rem(gf7, &[2, 0, 0, 1], &[1, 1], &mut out)?;
println!("{:?}", &out[..len]);"#,
        example_21,
    ),
    (
        "poly::monic",
        r#"use ricemath_finite_fields_codes::{Fp, poly};

let gf7 = Fp::new(7)?;
let mut out = [0; 8];
let len = poly::monic(gf7, &[1, 2, 3], &mut out)?;
println!("{:?}", &out[..len]);"#,
        example_22,
    ),
    (
        "poly::gcd",
        r#"use ricemath_finite_fields_codes::{Fp, poly};

let gf7 = Fp::new(7)?;
let mut out = [0; 8];
// (x + 1)(x + 2) and (x + 1)(x + 3)
let len = poly::gcd(gf7, &[2, 3, 1], &[3, 4, 1], &mut out)?;
println!("{:?}", &out[..len]);"#,
        example_23,
    ),
    (
        "poly::eval",
        r#"use ricemath_finite_fields_codes::{Fp, poly};

let gf7 = Fp::new(7)?;
println!("{:?}", poly::eval(gf7, &[1, 2, 3], 4));"#,
        example_24,
    ),
    (
        "poly::derivative",
        r#"use ricemath_finite_fields_codes::{Fp, poly};

let gf7 = Fp::new(7)?;
let mut out = [0; 8];
let len = poly::derivative(gf7, &[1, 2, 3], &mut out)?;
println!("{:?}", &out[..len]);"#,
        example_25,
    ),
    (
        "poly::mul_mod",
        r#"use ricemath_finite_fields_codes::{Fp, poly};

let gf7 = Fp::new(7)?;
let mut out = [0; 8];
let len = poly::mul_mod(gf7, &[1, 1], &[1, 1], &[1, 0, 1], &mut out)?;
println!("{:?}", &out[..len]);"#,
        example_26,
    ),
    (
        "poly::pow_mod",
        r#"use ricemath_finite_fields_codes::{Fp, poly};

let gf7 = Fp::new(7)?;
let mut out = [0; 8];
let len = poly::pow_mod(gf7, &[0, 1], 5, &[1, 0, 1], &mut out)?;
println!("{:?}", &out[..len]);"#,
        example_27,
    ),
    (
        "ExtField::new",
        r#"use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1
println!(
    "{:?} {:?}",
    gf8.degree(),
    ExtField::new(gf2, &[1, 1, 0]).is_err()
);"#,
        example_28,
    ),
    (
        "ExtField::add",
        r#"use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
let mut out = [0; 3];
gf8.add(&[1, 0, 1], &[1, 1, 0], &mut out)?;
println!("{out:?}");"#,
        example_29,
    ),
    (
        "ExtField::sub",
        r#"use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
let mut out = [0; 3];
gf8.sub(&[1, 0, 1], &[1, 1, 0], &mut out)?;
println!("{out:?}");"#,
        example_30,
    ),
    (
        "ExtField::mul",
        r#"use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
let mut out = [0; 3];
gf8.mul(&[1, 0, 1], &[1, 1, 0], &mut out)?;
println!("{out:?}");"#,
        example_31,
    ),
    (
        "ExtField::inv",
        r#"use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
let mut out = [0; 3];
gf8.inv(&[0, 1, 0], &mut out)?;
println!("{out:?}");"#,
        example_32,
    ),
    (
        "ExtField::pow",
        r#"use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
let mut out = [0; 3];
gf8.pow(&[0, 1, 0], 5, &mut out)?;
println!("{out:?}");"#,
        example_33,
    ),
    (
        "ExtField::frobenius",
        r#"use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
let mut out = [0; 3];
gf8.frobenius(&[0, 1, 0], &mut out)?;
println!("{out:?}");"#,
        example_34,
    ),
    (
        "ExtField::trace",
        r#"use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
// x^3 + x + 1 over GF(2)
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?;
println!("{:?}", gf8.trace(&[1, 0, 1]));"#,
        example_35,
    ),
    (
        "ExtField::norm",
        r#"use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
// x^3 + x + 1 over GF(2)
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?;
println!("{:?}", gf8.norm(&[1, 0, 1]));"#,
        example_36,
    ),
    (
        "ExtField::min_poly",
        r#"use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
// x^3 + x + 1 over GF(2)
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?;
let mut out = [0; 4];
let len = gf8.min_poly(&[0, 1, 0], &mut out)?;
println!("{:?}", &out[..len]);"#,
        example_37,
    ),
    (
        "ExtField::order",
        r#"use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
// x^3 + x + 1 over GF(2)
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?;
println!("{:?}", gf8.order(&[0, 1, 0]));"#,
        example_38,
    ),
    (
        "is_irreducible",
        r#"use ricemath_finite_fields_codes::{Fp, is_irreducible};

let gf2 = Fp::new(2)?;
println!("{:?}", is_irreducible(gf2, &[1, 1, 0, 1]));"#,
        example_39,
    ),
    (
        "order_of_x",
        r#"use ricemath_finite_fields_codes::{Fp, order_of_x};

let gf2 = Fp::new(2)?;
println!("{:?}", order_of_x(gf2, &[1, 1, 0, 1]));"#,
        example_40,
    ),
    (
        "is_primitive",
        r#"use ricemath_finite_fields_codes::{Fp, is_primitive};

let gf2 = Fp::new(2)?;
println!("{:?}", is_primitive(gf2, &[1, 1, 0, 1]));"#,
        example_41,
    ),
    (
        "first_irreducible",
        r#"use ricemath_finite_fields_codes::{first_irreducible, Fp};

let gf2 = Fp::new(2)?;
let mut out = [0; 8];
let len = first_irreducible(gf2, 3, &mut out)?;
println!("{:?}", &out[..len]);"#,
        example_42,
    ),
    (
        "first_primitive",
        r#"use ricemath_finite_fields_codes::{first_primitive, Fp};

let gf2 = Fp::new(2)?;
let mut out = [0; 8];
let len = first_primitive(gf2, 4, &mut out)?;
println!("{:?}", &out[..len]);"#,
        example_43,
    ),
    (
        "squarefree_factorization",
        r#"use ricemath_finite_fields_codes::{
    Factor, Fp, squarefree_factorization,
};

let gf7 = Fp::new(7)?;
let mut out = [Factor::EMPTY; 4];
// (x + 1)^2 (x + 2)
let count = squarefree_factorization(gf7, &[2, 5, 4, 1], &mut out)?;
let parts: Vec<_> = out[..count]
    .iter()
    .map(|g| (g.multiplicity, g.poly()))
    .collect();
println!("{parts:?}");"#,
        example_44,
    ),
    (
        "distinct_degree_factorization",
        r#"use ricemath_finite_fields_codes::{
    distinct_degree_factorization, Factor, Fp,
};

let gf7 = Fp::new(7)?;
let mut out = [Factor::EMPTY; 4];
// (x + 1)(x^2 + 1)
let count =
    distinct_degree_factorization(gf7, &[1, 1, 1, 1], &mut out)?;
let parts: Vec<_> = out[..count]
    .iter()
    .map(|g| (g.multiplicity, g.poly()))
    .collect();
println!("{parts:?}");"#,
        example_45,
    ),
    (
        "equal_degree_factorization",
        r#"use ricemath_finite_fields_codes::{
    equal_degree_factorization, Factor, Fp,
};

let gf7 = Fp::new(7)?;
let mut out = [Factor::EMPTY; 4];
// (x + 1)(x + 2): two factors of degree 1
let count = equal_degree_factorization(gf7, &[2, 3, 1], 1, &mut out)?;
let parts: Vec<_> = out[..count].iter().map(Factor::poly).collect();
println!("{parts:?}");"#,
        example_46,
    ),
    (
        "factor",
        r#"use ricemath_finite_fields_codes::{factor, Factor, Fp};

let gf7 = Fp::new(7)?;
let mut out = [Factor::EMPTY; 4];
// (x + 1)^2 (x + 2)
let count = factor(gf7, &[2, 5, 4, 1], &mut out)?;
let parts: Vec<_> = out[..count]
    .iter()
    .map(|g| (g.multiplicity, g.poly()))
    .collect();
println!("{parts:?}");"#,
        example_47,
    ),
    (
        "hamming_encode",
        r#"use ricemath_finite_fields_codes::hamming_encode;

println!("{:?}", hamming_encode(3, 0b1011));"#,
        || Ok(example_48()),
    ),
    (
        "hamming_syndrome",
        r#"use ricemath_finite_fields_codes::hamming_syndrome;

println!("{:?}", hamming_syndrome(3, 0b001_0011));"#,
        || Ok(example_49()),
    ),
    (
        "hamming_decode",
        r#"use ricemath_finite_fields_codes::hamming_decode;

println!("{:?}", hamming_decode(3, 0b001_0011));"#,
        || Ok(example_50()),
    ),
    (
        "extended_hamming_encode",
        r#"use ricemath_finite_fields_codes::extended_hamming_encode;

println!("{:?}", extended_hamming_encode(3, 0b1011));"#,
        || Ok(example_51()),
    ),
    (
        "extended_hamming_decode",
        r#"use ricemath_finite_fields_codes::extended_hamming_decode;

println!("{:?}", extended_hamming_decode(3, 0b001_0011));"#,
        || Ok(example_52()),
    ),
    (
        "bch_generator",
        r#"use ricemath_finite_fields_codes::bch_generator;

// m = 4, prim = x^4 + x + 1, t = 2
println!("{:?}", bch_generator(4, 0b10011, 2));"#,
        || Ok(example_53()),
    ),
    (
        "bch_dimension",
        r#"use ricemath_finite_fields_codes::bch_dimension;

// m = 4, prim = x^4 + x + 1, t = 2
println!("{:?}", bch_dimension(4, 0b10011, 2));"#,
        || Ok(example_54()),
    ),
    (
        "bch_encode",
        r#"use ricemath_finite_fields_codes::bch_encode;

// m = 4, prim = x^4 + x + 1, t = 2
println!("{:?}", bch_encode(4, 0b10011, 2, 0b10110));"#,
        || Ok(example_55()),
    ),
    (
        "bch_syndromes",
        r#"use ricemath_finite_fields_codes::{bch_encode, bch_syndromes};

// one bit is wrong
let word = bch_encode(4, 0b10011, 2, 0b10110)? ^ 0b100;
let mut out = [0; 4];
bch_syndromes(4, 0b10011, 2, word, &mut out)?;
println!("{out:?}");"#,
        example_56,
    ),
    (
        "bch_decode",
        r#"use ricemath_finite_fields_codes::{bch_decode, bch_encode};

// two bits are wrong
let word = bch_encode(4, 0b10011, 2, 0b10110)? ^ 0b1001;
println!("{:?}", bch_decode(4, 0b10011, 2, word));"#,
        example_57,
    ),
    (
        "rs_generator",
        r#"use ricemath_finite_fields_codes::{Fp, rs_generator};

let gf7 = Fp::new(7)?;
let mut out = [0; 5];
// n = 6, k = 2, alpha = 3
let len = rs_generator(gf7, 6, 2, 3, &mut out)?;
println!("{:?}", &out[..len]);"#,
        example_58,
    ),
    (
        "rs_encode",
        r#"use ricemath_finite_fields_codes::{Fp, rs_encode};

let gf7 = Fp::new(7)?;
let mut out = [0; 6];
rs_encode(gf7, 6, 2, 3, &[4, 5], &mut out)?;
println!("{out:?}");"#,
        example_59,
    ),
    (
        "rs_syndromes",
        r#"use ricemath_finite_fields_codes::{Fp, rs_encode, rs_syndromes};

let gf7 = Fp::new(7)?;
let mut word = [0; 6];
rs_encode(gf7, 6, 2, 3, &[4, 5], &mut word)?;
word[1] = gf7.add(word[1], 1); // one symbol is wrong
let mut out = [0; 4];
rs_syndromes(gf7, 6, 2, 3, &word, &mut out)?;
println!("{out:?}");"#,
        example_60,
    ),
    (
        "rs_decode",
        r#"use ricemath_finite_fields_codes::{Fp, rs_decode, rs_encode};

let gf7 = Fp::new(7)?;
let mut word = [0; 6];
rs_encode(gf7, 6, 2, 3, &[4, 5], &mut word)?;
word[1] = gf7.add(word[1], 1); // two symbols are wrong
word[4] = gf7.add(word[4], 2);
let mut out = [0; 6];
let count = rs_decode(gf7, 6, 2, 3, &word, &mut out)?;
println!("{count:?} {out:?}");"#,
        example_61,
    ),
    (
        "rm_dimension",
        r#"use ricemath_finite_fields_codes::rm_dimension;

println!("{:?}", rm_dimension(1, 3));"#,
        || Ok(example_62()),
    ),
    (
        "rm_generator",
        r#"use ricemath_finite_fields_codes::rm_generator;

let mut rows = [0; 8];
let count = rm_generator(1, 3, &mut rows)?;
println!("{:?}", &rows[..count]);"#,
        example_63,
    ),
    (
        "rm_encode",
        r#"use ricemath_finite_fields_codes::rm_encode;

println!("{:?}", rm_encode(1, 3, 0b1010));"#,
        || Ok(example_64()),
    ),
    (
        "rm_decode",
        r#"use ricemath_finite_fields_codes::{rm_decode, rm_encode};

let word = rm_encode(1, 3, 0b1010)? ^ 0b0001_0000; // one bit is wrong
println!("{:?}", rm_decode(1, 3, word));"#,
        example_65,
    ),
    (
        "sphere_volume",
        r#"use ricemath_finite_fields_codes::sphere_volume;

println!("{:?}", sphere_volume(2, 7, 1));"#,
        || Ok(example_66()),
    ),
    (
        "singleton_bound",
        r#"use ricemath_finite_fields_codes::singleton_bound;

println!("{:?}", singleton_bound(2, 7, 3));"#,
        || Ok(example_67()),
    ),
    (
        "hamming_bound",
        r#"use ricemath_finite_fields_codes::hamming_bound;

println!("{:?}", hamming_bound(2, 7, 3));"#,
        || Ok(example_68()),
    ),
    (
        "gilbert_varshamov_bound",
        r#"use ricemath_finite_fields_codes::gilbert_varshamov_bound;

println!("{:?}", gilbert_varshamov_bound(2, 7, 3));"#,
        || Ok(example_69()),
    ),
    (
        "plotkin_bound",
        r#"use ricemath_finite_fields_codes::plotkin_bound;

println!("{:?}", plotkin_bound(8, 5));"#,
        || Ok(example_70()),
    ),
    (
        "griesmer_length",
        r#"use ricemath_finite_fields_codes::griesmer_length;

println!("{:?}", griesmer_length(2, 4, 3));"#,
        || Ok(example_71()),
    ),
    (
        "weight_distribution",
        r#"use ricemath_finite_fields_codes::{Fp, weight_distribution};

let gf2 = Fp::new(2)?;
// the generator matrix of a [7, 4] Hamming code,
// one row after the other
let generator = [
    1, 0, 0, 0, 1, 1, 0,
    0, 1, 0, 0, 1, 0, 1,
    0, 0, 1, 0, 0, 1, 1,
    0, 0, 0, 1, 1, 1, 1,
];
let mut out = [0; 8];
weight_distribution(gf2, 7, 4, &generator, &mut out)?;
println!("{out:?}");"#,
        example_72,
    ),
    (
        "krawtchouk",
        r#"use ricemath_finite_fields_codes::krawtchouk;

println!("{:?}", krawtchouk(2, 7, 2, 3));"#,
        || Ok(example_73()),
    ),
    (
        "macwilliams",
        r#"use ricemath_finite_fields_codes::macwilliams;

// the weight counts of the [7, 4] Hamming code: 1, 0, 0, 7, 7, 0, 0, 1
let mut out = [0; 8];
macwilliams(2, 7, 4, &[1, 0, 0, 7, 7, 0, 0, 1], &mut out)?;
println!("{out:?}");"#,
        example_74,
    ),
];

/// The (language, text) blocks of README.md, in order.
fn readme_blocks() -> Vec<(String, String)> {
    let mut blocks = Vec::new();
    let mut current: Option<(String, String)> = None;
    for line in README_TEXT.lines() {
        let line = line.trim_start();
        if let Some(rest) = line.strip_prefix("```") {
            match current.take() {
                Some(done) => blocks.push(done),
                None => current = Some((rest.trim().to_string(), String::new())),
            }
        } else if let Some((_, text)) = current.as_mut() {
            text.push_str(line);
            text.push('\n');
        }
    }
    blocks
}

#[test]
fn readme_each_example_runs_and_prints_the_block_after_it() -> Result<(), Error> {
    // Given each Rust example of README.md, when it runs, then it prints the text block after it.
    let blocks = readme_blocks();
    let mut found = 0;
    for &(key, code, runner) in README_EXAMPLES {
        let at = blocks
            .iter()
            .position(|(lang, text)| lang == "rust" && squeeze(text) == squeeze(code));
        assert!(at.is_some(), "example {key} missing in README.md");
        let at = at.unwrap_or(0);
        let printed = blocks.get(at + 1).filter(|(lang, _)| lang == "text");
        let printed = printed.ok_or(Error::NoValue {
            reason: "no printed result after example",
        })?;
        assert_eq!(printed.1.trim_end(), runner()?, "example {key}");
        found += 1;
    }
    assert_eq!(found, README_EXAMPLES.len());
    let printing = blocks
        .iter()
        .filter(|(lang, text)| lang == "rust" && text.contains("println!"))
        .count();
    assert_eq!(
        printing, found,
        "every printing Rust block of README.md is tested"
    );
    Ok(())
}

// END GENERATED README EXAMPLES

#[test]
fn worked_examples_run_and_match_printed_results() -> Result<(), Box<dyn core::error::Error>> {
    // Given each worked task, when its Rust equivalent runs, then its printed result matches the page.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/pages");
    if !folder.is_dir() {
        eprintln!("docs/pages is absent from the unpacked crate; worked page check skipped");
        return Ok(());
    }
    let page = folder.join("examples.md");
    let text = std::fs::read_to_string(&page)?;
    let mut blocks = Vec::new();
    let mut active: Option<(String, String)> = None;
    for line in text.lines() {
        if let Some(lang) = line.strip_prefix("```") {
            if let Some(block) = active.take() {
                blocks.push(block);
            } else {
                active = Some((lang.to_string(), String::new()));
            }
        } else if let Some((_, code)) = active.as_mut() {
            code.push_str(line);
            code.push('\n');
        }
    }
    let rust_count = blocks.iter().filter(|(lang, _)| lang == "rust").count();
    let python_count = blocks.iter().filter(|(lang, _)| lang == "python").count();
    assert_eq!((rust_count, python_count), (3, 3));

    use ricemath_finite_fields_codes::{
        Factor, Fp, factor, hamming_bound, hamming_decode, hamming_encode, singleton_bound,
        sphere_volume,
    };
    let sent = hamming_encode(3, 5)?;
    let decoded = hamming_decode(3, sent ^ 4)?;
    let hamming_output = format!("{sent} {} {}", decoded.message, decoded.errors);
    let mut factors = [Factor::EMPTY; 2];
    let count = factor(Fp::new(5)?, &[4, 0, 1], &mut factors)?;
    let mut factor_output = String::new();
    for item in factors.iter().take(count) {
        if !factor_output.is_empty() {
            factor_output.push('\n');
        }
        use core::fmt::Write as _;
        write!(
            &mut factor_output,
            "{:?} {}",
            item.poly(),
            item.multiplicity
        )?;
    }
    let bounds_output = format!(
        "{} {} {}",
        sphere_volume(2, 7, 1)?,
        hamming_bound(2, 7, 3)?,
        singleton_bound(2, 7, 3)?
    );
    let results: Vec<_> = text
        .split("Printed result:")
        .skip(1)
        .filter_map(|part| part.split("```text\n").nth(1))
        .filter_map(|part| part.split("\n```").next())
        .collect();
    assert_eq!(results.len(), 3);
    assert_eq!(results[0], hamming_output);
    assert_eq!(results[1], factor_output);
    assert_eq!(results[2], bounds_output);
    Ok(())
}
