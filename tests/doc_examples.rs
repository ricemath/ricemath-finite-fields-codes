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
fn guide_links_and_task_coverage() -> Result<(), Box<dyn std::error::Error>> {
    // Given README task groups, when following guide links, then every page exists and is indexed.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    assert!(index.contains("Which function do I need?"));
    let readme = std::fs::read_to_string(root.join("README.md"))?;
    let mut pages = vec![(root.join("README.md"), readme)];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            if path.file_name().is_some_and(|name| name != "index.md") {
                let name = path.file_name().and_then(|name| name.to_str()).unwrap_or("");
                assert!(index.contains(name), "guide missing from index: {name}");
            }
            pages.push((path.clone(), std::fs::read_to_string(path)?));
        }
    }
    for (path, text) in pages {
        for tail in text.split("](").skip(1) {
            let target = tail.split(')').next().unwrap_or("");
            let file = target.split('#').next().unwrap_or("");
            assert!(!file.contains("://"), "external link in {}", path.display());
            let parent = path.parent().ok_or("page has no parent")?;
            assert!(parent.join(file).is_file(), "broken link in {}: {target}", path.display());
            if path.ends_with("README.md") && file.starts_with("docs/guide/") {
                let name = file.strip_prefix("docs/guide/").unwrap_or(file);
                assert!(index.contains(name), "README guide missing from index: {name}");
            }
        }
    }
    Ok(())
}

#[test]
fn new_guide_rust_blocks_match_running_tests() -> Result<(), Box<dyn std::error::Error>> {
    // Given new guide examples, when compared with this test file, then each full block is executed here.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let normalize = |s: &str| s.lines().map(str::trim).collect::<String>();
    let source = normalize(include_str!("doc_examples.rs"));
    for name in [
        "hamming-and-reed-muller-codes",
        "reed-solomon-encode-and-decode",
        "bch-encode-and-decode",
        "weight-distribution-and-macwilliams-identity",
        "code-size-bounds",
    ] {
        let page = std::fs::read_to_string(root.join(format!("docs/guide/{name}.md")))?;
        let mut count = 0;
        for tail in page.split("```rust\n").skip(1) {
            let block = tail.split("```").next().ok_or("unclosed Rust block")?;
            assert!(source.contains(&normalize(block)), "unmirrored example in {name}");
            count += 1;
        }
        assert!(count > 0, "missing example in {name}");
    }
    Ok(())
}
