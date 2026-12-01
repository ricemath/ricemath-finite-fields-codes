//! Checks of the fixture file itself: it holds every function of the plan, each value row has
//! two routes or more, each error row has no value, and the hard cases of `PLAN.md` have rows.

#[cfg(test)]
mod common;

use common::all_rows;

const PLAN: [&str; 69] = [
    "bch::bch_dimension",
    "bch::bch_encode",
    "bch::bch_generator",
    "bch::bch_syndromes",
    "bch_decode::bch_decode",
    "bounds::gilbert_varshamov_bound",
    "bounds::griesmer_length",
    "bounds::hamming_bound",
    "bounds::plotkin_bound",
    "bounds::singleton_bound",
    "bounds::sphere_volume",
    "ext::add",
    "ext::frobenius",
    "ext::inv",
    "ext::mul",
    "ext::new",
    "ext::norm",
    "ext::pow",
    "ext::sub",
    "ext::trace",
    "factor::equal_degree_factorization",
    "factor::factor",
    "field::add",
    "field::div",
    "field::inv",
    "field::is_prime",
    "field::mul",
    "field::neg",
    "field::new",
    "field::order",
    "field::pow",
    "field::primitive_root",
    "field::sub",
    "hamming::extended_hamming_decode",
    "hamming::extended_hamming_encode",
    "hamming::hamming_decode",
    "hamming::hamming_encode",
    "hamming::hamming_syndrome",
    "irreducible::first_irreducible",
    "irreducible::first_primitive",
    "irreducible::is_irreducible",
    "irreducible::is_primitive",
    "irreducible::order_of_x",
    "poly::add",
    "poly::degree",
    "poly::derivative",
    "poly::div_rem",
    "poly::eval",
    "poly::gcd",
    "poly::monic",
    "poly::mul",
    "poly::mul_mod",
    "poly::pow_mod",
    "poly::rem",
    "poly::scale",
    "poly::sub",
    "reed_muller::rm_decode",
    "reed_muller::rm_dimension",
    "reed_muller::rm_encode",
    "reed_muller::rm_generator",
    "reed_solomon::rs_encode",
    "reed_solomon::rs_generator",
    "reed_solomon::rs_syndromes",
    "rs_decode::rs_decode",
    "sqfree::distinct_degree_factorization",
    "sqfree::squarefree_factorization",
    "weights::krawtchouk",
    "weights::macwilliams",
    "weights::weight_distribution",
];

#[test]
fn the_file_holds_the_plan() {
    let mut names: Vec<String> = all_rows().into_iter().map(|r| r.function).collect();
    names.sort();
    names.dedup();
    assert_eq!(names, PLAN);
}

#[test]
fn value_rows_have_two_routes_and_error_rows_no_value() {
    for r in all_rows() {
        let routes: Vec<&str> = r.routes.split(',').collect();
        assert_eq!(routes.first(), Some(&"O"), "{r:?}");
        assert!(routes.iter().all(|x| ["O", "S", "X"].contains(x)), "{r:?}");
        if r.error == "-" {
            assert!(routes.len() >= 2, "a value row needs two routes: {r:?}");
            assert_ne!(r.out, "-", "{r:?}");
        } else {
            assert_eq!(r.out, "-", "{r:?}");
            let known = ["NoInverse", "NoValue", "Overflow", "DecodingFailure"];
            assert!(
                r.error.starts_with("InvalidInput:") || known.contains(&r.error.as_str()),
                "{r:?}"
            );
        }
    }
}

/// The hard cases of `PLAN.md` ("Hard cases") have rows.
#[test]
fn hard_cases_have_rows() {
    let rows = all_rows();
    let has = |function: &str, needle: &str| {
        rows.iter()
            .any(|r| r.function == function && format!("{:?}{}", r.args, r.out).contains(needle))
    };
    // The largest prime below 2^32, and p - 1 with a large prime factor.
    assert!(has("field::order", "4294967291"));
    // Degree-64 polynomials and a power with e = 2^64 - 1.
    assert!(has("poly::pow_mod", "18446744073709551615"));
    // x^64 + 1 = (x + 1)^64 over GF(2): a p-th power in characteristic p.
    assert!(has("sqfree::squarefree_factorization", "^64"));
    // Overflow of p^m - 1 above u64.
    assert!(
        rows.iter()
            .any(|r| r.function == "irreducible::first_primitive" && r.error == "Overflow")
    );
    // Decoding failures beyond the correction radius.
    assert!(
        rows.iter()
            .any(|r| r.function == "rs_decode::rs_decode" && r.error == "DecodingFailure")
    );
    assert!(
        rows.iter()
            .any(|r| r.function == "bch_decode::bch_decode" && r.error == "DecodingFailure")
    );
    // The extended Golay code [24, 12, 8].
    assert!(has("weights::weight_distribution", "759"));
}
