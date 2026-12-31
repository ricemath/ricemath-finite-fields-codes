//! Number-form inventories contain executable examples for the exact discrete APIs.

#[cfg(test)]
mod common;

use ricemath_finite_fields_codes as ff;

#[test]
fn bch_examples_succeed() {
    assert!(ff::bch::bch_generator(3, 11, 1).is_ok());
    assert!(ff::bch::bch_dimension(3, 11, 1).is_ok());
    assert!(ff::bch::bch_encode(3, 11, 1, 0).is_ok());
    assert!(ff::bch::bch_syndromes(3, 11, 1, 0, &mut [0; 2]).is_ok());
    assert!(ff::bch::qr_generators(7).is_ok());
    assert!(ff::bch::cyclic_encode(7, 11, 0).is_ok());
}

#[test]
fn bch_decode_examples_succeed() {
    assert!(ff::bch_decode::bch_decode(3, 11, 1, 0).is_ok());
}

#[test]
fn bounds_examples_succeed() {
    assert!(ff::bounds::sphere_volume(2, 7, 1).is_ok());
    assert!(ff::bounds::singleton_bound(2, 7, 3).is_ok());
    assert!(ff::bounds::hamming_bound(2, 7, 3).is_ok());
    assert!(ff::bounds::gilbert_varshamov_bound(2, 7, 3).is_ok());
    assert!(ff::bounds::plotkin_bound(7, 4).is_ok());
    assert!(ff::bounds::griesmer_length(2, 4, 3).is_ok());
}

#[test]
fn factor_examples_succeed() {
    assert!(
        ff::factor::equal_degree_factorization(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1, 1],
            2,
            &mut [ricemath_finite_fields_codes::Factor::EMPTY; 2]
        )
        .is_ok()
    );
    assert!(
        ff::factor::factor(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1, 1],
            &mut [ricemath_finite_fields_codes::Factor::EMPTY; 2]
        )
        .is_ok()
    );
}

#[test]
fn field_examples_succeed() {
    assert!(ff::field::is_prime(4_294_967_291));
}

#[test]
fn hamming_examples_succeed() {
    assert!(ff::hamming::hamming_encode(3, 0).is_ok());
    assert!(ff::hamming::hamming_syndrome(3, 0).is_ok());
    assert!(ff::hamming::hamming_decode(3, 0).is_ok());
    assert!(ff::hamming::extended_hamming_encode(3, 0).is_ok());
    assert!(ff::hamming::extended_hamming_decode(3, 0).is_ok());
}

#[test]
fn irreducible_examples_succeed() {
    assert!(
        ff::irreducible::is_irreducible(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1, 1]
        )
        .is_ok()
    );
    assert!(
        ff::irreducible::order_of_x(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1, 1]
        )
        .is_ok()
    );
    assert!(
        ff::irreducible::is_primitive(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1, 1]
        )
        .is_ok()
    );
    assert!(
        ff::irreducible::first_irreducible(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            2,
            &mut [0; 3]
        )
        .is_ok()
    );
    assert!(
        ff::irreducible::first_primitive(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            2,
            &mut [0; 3]
        )
        .is_ok()
    );
    assert!(
        ff::irreducible::count_irreducible(ricemath_finite_fields_codes::Fp::new(2).unwrap(), 2)
            .is_ok()
    );
    assert!(
        ff::irreducible::count_primitive(ricemath_finite_fields_codes::Fp::new(2).unwrap(), 2)
            .is_ok()
    );
}

#[test]
fn ntt_examples_succeed() {
    assert!(ff::ntt::ntt_root(ricemath_finite_fields_codes::Fp::new(17).unwrap(), 4).is_ok());
    assert!(
        ff::ntt::ntt(
            ricemath_finite_fields_codes::Fp::new(17).unwrap(),
            &mut [1, 2, 3, 4],
            4
        )
        .is_ok()
    );
    assert!(
        ff::ntt::intt(
            ricemath_finite_fields_codes::Fp::new(17).unwrap(),
            &mut [10, 7, 15, 6],
            4
        )
        .is_ok()
    );
    assert!(
        ff::ntt::convolve_cyclic_mod(
            ricemath_finite_fields_codes::Fp::new(17).unwrap(),
            &[1, 2],
            &[3, 4],
            &mut [0; 4],
            &mut [0; 4]
        )
        .is_ok()
    );
    assert!(
        ff::ntt::convolve_mod(
            ricemath_finite_fields_codes::Fp::new(17).unwrap(),
            &[1, 2],
            &[3, 4],
            &mut [0; 4],
            &mut [0; 4]
        )
        .is_ok()
    );
}

#[test]
fn poly_examples_succeed() {
    assert!(ff::poly::degree(&[1, 1]).is_some());
    assert!(
        ff::poly::add(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1],
            &[1],
            &mut [0; 3]
        )
        .is_ok()
    );
    assert!(
        ff::poly::sub(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1],
            &[1],
            &mut [0; 3]
        )
        .is_ok()
    );
    assert!(
        ff::poly::mul(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1],
            &[1],
            &mut [0; 3]
        )
        .is_ok()
    );
    assert!(
        ff::poly::rem(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1],
            &[1],
            &mut [0; 3]
        )
        .is_ok()
    );
    assert!(
        ff::poly::gcd(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1],
            &[1],
            &mut [0; 3]
        )
        .is_ok()
    );
    assert!(
        ff::poly::scale(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1],
            1,
            &mut [0; 3]
        )
        .is_ok()
    );
}

#[test]
fn poly_division_examples_succeed() {
    assert!(
        ff::poly::div_rem(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1],
            &[1],
            &mut [0; 3],
            &mut [0; 3]
        )
        .is_ok()
    );
    assert!(
        ff::poly::monic(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1],
            &mut [0; 3]
        )
        .is_ok()
    );
    assert!(
        ff::poly::eval(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1],
            1
        )
        .is_ok()
    );
    assert!(
        ff::poly::derivative(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1],
            &mut [0; 3]
        )
        .is_ok()
    );
    assert!(
        ff::poly::mul_mod(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1],
            &[1],
            &[1, 1, 1],
            &mut [0; 3]
        )
        .is_ok()
    );
    assert!(
        ff::poly::pow_mod(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1],
            2,
            &[1, 1, 1],
            &mut [0; 3]
        )
        .is_ok()
    );
}

#[test]
fn reed_muller_examples_succeed() {
    assert!(ff::reed_muller::rm_dimension(1, 3).is_ok());
    assert!(ff::reed_muller::rm_generator(1, 3, &mut [0; 4]).is_ok());
    assert!(ff::reed_muller::rm_encode(1, 3, 0).is_ok());
    assert!(ff::reed_muller::rm_decode(1, 3, 0).is_ok());
    assert!(ff::reed_muller::rm1_decode_ml(3, 0).is_ok());
    assert!(ff::reed_muller::rm1_decode_soft(1, &[1, -1]).is_ok());
}

#[test]
fn reed_solomon_examples_succeed() {
    assert!(
        ff::reed_solomon::rs_generator(
            ricemath_finite_fields_codes::Fp::new(7).unwrap(),
            6,
            2,
            3,
            &mut [0; 6]
        )
        .is_ok()
    );
    assert!(
        ff::reed_solomon::rs_encode(
            ricemath_finite_fields_codes::Fp::new(7).unwrap(),
            6,
            2,
            3,
            &[0; 2],
            &mut [0; 6]
        )
        .is_ok()
    );
    assert!(
        ff::reed_solomon::rs_syndromes(
            ricemath_finite_fields_codes::Fp::new(7).unwrap(),
            6,
            2,
            3,
            &[0; 6],
            &mut [0; 4]
        )
        .is_ok()
    );
}

#[test]
fn rs_decode_examples_succeed() {
    assert!(
        ff::rs_decode::rs_decode(
            ricemath_finite_fields_codes::Fp::new(7).unwrap(),
            6,
            2,
            3,
            &[0; 6],
            &mut [0; 6]
        )
        .is_ok()
    );
    assert!(
        ff::rs_decode::rs_decode_erasures(
            ricemath_finite_fields_codes::Fp::new(7).unwrap(),
            6,
            2,
            3,
            &[0; 6],
            &[],
            &mut [0; 6]
        )
        .is_ok()
    );
}

#[test]
fn rs_gf2m_examples_succeed() {
    assert!(
        ff::rs_gf2m::rs2m_generator(
            ricemath_finite_fields_codes::rs_gf2m::Gf2m::new(4, 0x13).unwrap(),
            2,
            1,
            &mut [0; 3]
        )
        .is_ok()
    );
    assert!(
        ff::rs_gf2m::rs2m_encode(
            ricemath_finite_fields_codes::rs_gf2m::Gf2m::new(4, 0x13).unwrap(),
            15,
            11,
            1,
            &[0; 11],
            &mut [0; 15],
            &mut [0; 40]
        )
        .is_ok()
    );
    assert!(
        ff::rs_gf2m::rs2m_encode_bytes(
            ricemath_finite_fields_codes::rs_gf2m::Gf2m::new(8, 0x11D).unwrap(),
            15,
            11,
            1,
            &[0; 11],
            &mut [0; 15],
            &mut [0; 40]
        )
        .is_ok()
    );
}

#[test]
fn rs_gf2m_decoder_examples_succeed() {
    assert!(
        ff::rs_gf2m::rs2m_syndromes(
            ricemath_finite_fields_codes::rs_gf2m::Gf2m::new(4, 0x13).unwrap(),
            15,
            11,
            1,
            &[0; 15],
            &mut [0; 4]
        )
        .is_ok()
    );
    assert!(
        ff::rs_gf2m::rs2m_syndromes_bytes(
            ricemath_finite_fields_codes::rs_gf2m::Gf2m::new(8, 0x11D).unwrap(),
            15,
            11,
            1,
            &[0; 15],
            &mut [0; 4]
        )
        .is_ok()
    );
    assert!(
        ff::rs_gf2m::rs2m_decode(
            ricemath_finite_fields_codes::rs_gf2m::Gf2m::new(4, 0x13).unwrap(),
            15,
            11,
            1,
            &[0; 15],
            &[],
            &mut [0; 15],
            &mut [0; 40]
        )
        .is_ok()
    );
    assert!(
        ff::rs_gf2m::rs2m_decode_bytes(
            ricemath_finite_fields_codes::rs_gf2m::Gf2m::new(8, 0x11D).unwrap(),
            15,
            11,
            1,
            &[0; 15],
            &[],
            &mut [0; 15],
            &mut [0; 40]
        )
        .is_ok()
    );
}

#[test]
fn sqfree_examples_succeed() {
    assert!(
        ff::sqfree::squarefree_factorization(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1, 1],
            &mut [ricemath_finite_fields_codes::Factor::EMPTY; 2]
        )
        .is_ok()
    );
    assert!(
        ff::sqfree::distinct_degree_factorization(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            &[1, 1, 1],
            &mut [ricemath_finite_fields_codes::Factor::EMPTY; 2]
        )
        .is_ok()
    );
}

#[test]
fn weights_examples_succeed() {
    assert!(
        ff::weights::weight_distribution(
            ricemath_finite_fields_codes::Fp::new(2).unwrap(),
            2,
            1,
            &[1, 1],
            &mut [0; 3]
        )
        .is_ok()
    );
    assert!(ff::weights::krawtchouk(2, 3, 0, 0).is_ok());
    assert!(ff::weights::macwilliams(2, 2, 1, &[1, 0, 1], &mut [0; 3]).is_ok());
}

#[test]
fn given_lists_when_read_then_each_example_is_compiled_and_each_missing_form_explained() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/number-forms");
    if !folder.is_dir() {
        println!("SKIPPED: docs/number-forms/ is absent from the crate package");
        return;
    }
    let source = compact(include_str!("number_forms_discrete.rs"));
    let mut count = 0;
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) != Some("tsv") {
            continue;
        }
        let module = path.file_stem().unwrap().to_str().unwrap();
        // Other module tasks own their lists and examples.
        if !source.contains(&format!("fn{module}_examples_succeed()")) {
            continue;
        }
        let table = std::fs::read_to_string(&path).unwrap();
        for row in table.lines().skip(1) {
            let cells: Vec<_> = row.split('\t').collect();
            assert_eq!(cells.len(), 9, "{}: malformed row", path.display());
            assert!(!cells.contains(&"?"), "{}: unknown cell", path.display());
            assert!(!cells[7].is_empty(), "{}: missing example", path.display());
            assert!(!cells[8].is_empty(), "{}: missing reason", path.display());
            // Finite-field elements, bit words and counts retain their integer API.
            assert_eq!(&cells[2..6], &["-"; 4]);
            assert!(cells[6].is_empty(), "no real-valued formula applies");
            let call = format!("ff::{module}::{}({})", cells[0], cells[7]);
            assert!(
                source.contains(&compact(&call)),
                "example not compiled: {call}"
            );
            count += 1;
        }
    }
    assert_eq!(count, 69);
}

fn compact(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && *c != ',')
        .collect()
}
