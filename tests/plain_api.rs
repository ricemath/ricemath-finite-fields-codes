//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! The text of a result is exact, so the file proves the same values on each processor. The gate runs this
//! test on each processor it uses. After a wanted change run it with `WRITE_PINS=1`.
//! The comment before a call gives the name of the function in the C header, when that name differs.

use core::fmt::Debug;
use ricemath_finite_fields_codes::bch::{cyclic_encode, qr_generators};
use ricemath_finite_fields_codes::irreducible::{count_irreducible, count_primitive};
use ricemath_finite_fields_codes::ntt::{convolve_cyclic_mod, convolve_mod, intt, ntt, ntt_root};
use ricemath_finite_fields_codes::poly::{
    add as poly_add, degree as poly_degree, derivative as poly_derivative, div_rem as poly_div_rem,
    eval as poly_eval, gcd as poly_gcd, monic as poly_monic, mul as poly_mul,
    mul_mod as poly_mul_mod, pow_mod as poly_pow_mod, rem as poly_rem, scale as poly_scale,
    sub as poly_sub,
};
use ricemath_finite_fields_codes::reed_muller::{rm1_decode_ml, rm1_decode_soft};
use ricemath_finite_fields_codes::rs_decode::rs_decode_erasures;
use ricemath_finite_fields_codes::rs_gf2m::{
    Gf2m, rs2m_decode, rs2m_decode_bytes, rs2m_encode, rs2m_encode_bytes, rs2m_generator,
    rs2m_syndromes, rs2m_syndromes_bytes,
};
use ricemath_finite_fields_codes::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn fp(p: u32) -> Fp {
    Fp::new(p).unwrap()
}

/// The factors that a call wrote: the coefficients and the multiplicity of each.
fn factors(result: Result<usize, Error>, out: &[Factor]) -> Result<Vec<(Vec<u32>, u32)>, Error> {
    result.map(|n| {
        out.iter()
            .take(n)
            .map(|f| (f.poly().to_vec(), f.multiplicity))
            .collect()
    })
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn field_calls() -> Vec<(&'static str, String)> {
    let (f7, f101, f97) = (fp(7), fp(101), fp(97));
    // not here: error_kind: gives a number of the C library only
    // not here: error_kind_name: gives a text of the C library only
    // not here: version: gives a text of the C library only
    pins! {
        is_prime(4_294_967_291);
        is_prime(3_215_031_751);
        Fp::new(2_147_483_647).map(|f| f.modulus());
        Fp::new(91);
        f101.reduce(98_765_432_123);
        f97.add(88, 71);
        f97.sub(13, 71);
        f97.neg(29);
        f97.mul(88, 71);
        f97.pow(5, 123_456_789_012);
        f97.inv(58);
        f97.div(58, 33);
        f97.order(5);
        f101.primitive_root();
        f7.inv(0);
        poly_degree(&[3, 0, 5, 0]);
        with(&[0; 5], |out| poly_add(f101, &[17, 99, 4], &[90, 8], out));
        with(&[0; 5], |out| poly_sub(f101, &[17, 99, 4], &[90, 8, 7], out));
        with(&[0; 5], |out| poly_scale(f101, &[17, 99, 4], 37, out));
        with(&[0; 8], |out| poly_mul(f101, &[17, 99, 4], &[90, 8, 7], out));
        with(&[0; 8], |out| poly_rem(f101, &[17, 99, 4, 61], &[9, 8, 7], out));
        with(&[0; 8], |out| poly_monic(f101, &[17, 99, 4], out));
        with(&[0; 8], |out| poly_gcd(f101, &[90, 98, 44, 7], &[1, 3, 3, 1], out));
        with(&[0; 8], |out| poly_derivative(f101, &[17, 99, 4, 61], out));
        poly_eval(f101, &[17, 99, 4, 61], 53);
        {
            let (mut q, mut r) = ([0; 8], [0; 8]);
            let sizes = poly_div_rem(f101, &[17, 99, 4, 61], &[9, 8, 7], &mut q, &mut r);
            (sizes, q, r)
        };
        with(&[0; 8], |out| poly_mul_mod(f101, &[17, 99, 4], &[90, 8, 7], &[3, 1, 0, 1], out));
        with(&[0; 8], |out| poly_pow_mod(f101, &[17, 99], 1_000_003, &[3, 1, 0, 1], out));
    }
    .to_vec()
}

fn extension_calls() -> Vec<(&'static str, String)> {
    let f3 = fp(3);
    let ext = ExtField::new(f3, &[2, 2, 0, 1]).unwrap();
    pins! {
        with(&[0; 3], |out| ext.add(&[1, 2, 2], &[2, 2, 1], out));
        with(&[0; 3], |out| ext.sub(&[1, 2, 2], &[2, 2, 1], out));
        with(&[0; 3], |out| ext.mul(&[1, 2, 2], &[2, 2, 1], out));
        with(&[0; 3], |out| ext.inv(&[1, 2, 2], out));
        with(&[0; 3], |out| ext.pow(&[1, 2, 2], 987_654_321_987, out));
        with(&[0; 3], |out| ext.frobenius(&[1, 2, 2], out));
        ext.trace(&[1, 2, 2]);
        ext.norm(&[1, 2, 2]);
        ext.order(&[1, 2, 2]);
        with(&[0; 4], |out| ext.min_poly(&[1, 2, 2], out));
        ExtField::new(f3, &[1, 0, 0, 1]).map(|_| ());
    }
    .to_vec()
}

fn code_calls() -> Vec<(&'static str, String)> {
    let (f7, f17, f13) = (fp(7), fp(17), fp(13));
    let word = [1, 4, 2, 6, 3, 5];
    let mut received = [0; 6];
    rs_encode(f7, 6, 4, 3, &[5, 1, 6, 2], &mut received).unwrap();
    received[1] = (received[1] + 3) % 7;
    let mut product = [0; 4];
    let mut pair = [0; 3];
    poly_mul(f13, &[11, 1], &[8, 1], &mut pair).unwrap();
    poly_mul(f13, &pair, &[4, 1], &mut product).unwrap();
    let flipped = bch_encode(4, 19, 2, 0b101_1001).unwrap() ^ 0b1_0000_0100;
    pins! {
        with(&[0; 8], |out| rs_generator(f7, 6, 4, 3, out));
        with(&[0; 6], |out| rs_encode(f7, 6, 4, 3, &[5, 1, 6, 2], out));
        with(&[0; 2], |out| rs_syndromes(f7, 6, 4, 3, &word, out));
        with(&[0; 6], |out| rs_decode(f7, 6, 4, 3, &received, out));
        with(&[0; 6], |out| rs_decode_erasures(f7, 6, 4, 3, &received, &[1], out));
        {
            let mut out = [Factor::EMPTY; 4];
            let n = squarefree_factorization(f13, &[4, 8, 5, 8, 1], &mut out);
            factors(n, &out)
        };
        {
            let mut out = [Factor::EMPTY; 4];
            let n = distinct_degree_factorization(f13, &[5, 3, 0, 1, 8, 1], &mut out);
            factors(n, &out)
        };
        {
            let mut out = [Factor::EMPTY; 4];
            let n = equal_degree_factorization(f13, &product, 1, &mut out);
            factors(n, &out)
        };
        {
            let mut out = [Factor::EMPTY; 6];
            let n = factor(f13, &[12, 4, 5, 9, 11, 1], &mut out);
            factors(n, &out)
        };
        with(&[0; 4], |out| weight_distribution(fp(2), 3, 1, &[1, 1, 1], out));
        krawtchouk(3, 11, 4, 5);
        with(&[0; 4], |out| macwilliams(2, 3, 1, &[1, 0, 0, 1], out));
        bch_generator(4, 19, 2);
        bch_dimension(4, 19, 2);
        bch_encode(4, 19, 2, 0b101_1001);
        with(&[0; 4], |out| bch_syndromes(4, 19, 2, 0b1_0110_1011_1100, out));
        bch_decode(4, 19, 2, flipped);
        qr_generators(23);
        cyclic_encode(7, 0b1011, 0b1101);
        sphere_volume(3, 11, 4);
        plotkin_bound(21, 12);
        griesmer_length(3, 5, 17);
        singleton_bound(5, 13, 6);
        hamming_bound(2, 23, 7);
        gilbert_varshamov_bound(4, 19, 9);
        hamming_encode(4, 0b101_1100_0111);
        hamming_syndrome(4, 0b1011_1000_1101_011);
        hamming_decode(4, 0b1011_1000_1101_011);
        extended_hamming_encode(4, 0b101_1100_0111);
        extended_hamming_decode(4, 0b1011_1000_1101_0110);
        is_irreducible(f13, &[2, 1, 0, 1]);
        order_of_x(f13, &[11, 0, 1]);
        is_primitive(f13, &[2, 1, 0, 1]);
        with(&[0; 6], |out| first_irreducible(f13, 4, out));
        with(&[0; 6], |out| first_primitive(f13, 4, out));
        count_irreducible(f13, 7);
        count_primitive(f17, 5);
        rm_dimension(2, 5);
        with(&[0; 16], |out| rm_generator(2, 4, out));
        rm_encode(2, 4, 0b10_1101_0110_1);
        rm_decode(2, 4, 0b1011_0100_1110_0101);
        rm1_decode_ml(4, 0b1011_0100_1110_0101);
        rm1_decode_soft(3, &[9, -4, 7, -1, 3, 8, -6, 2]);
    }
    .to_vec()
}

fn transform_calls() -> Vec<(&'static str, String)> {
    let w = [3, 9, 14, 1, 7, 7, 2, 0, 5, 11, 4, 4, 6, 13, 8];
    let bytes = [3, 9, 14, 1, 7, 7, 2, 0, 5, 11, 4, 4, 6, 13, 8];
    let (f17, f257, f4) = (fp(17), fp(257), Gf2m::new(4, 19).unwrap());
    let f8 = Gf2m::new(8, 0x11d).unwrap();
    let mut coded = [0; 15];
    rs2m_encode(f4, 15, 11, 1, &w[..11], &mut coded, &mut [0; 16]).unwrap();
    coded[3] ^= 5;
    let mut coded_bytes = [0; 15];
    rs2m_encode_bytes(f8, 15, 11, 1, &bytes[..11], &mut coded_bytes, &mut [0; 16]).unwrap();
    coded_bytes[4] ^= 0x5a;
    let (mut exp, mut log) = ([0u16; 16], [0u16; 16]);
    f4.fill_tables(&mut exp, &mut log).unwrap();
    pins! {
        ntt_root(f257, 64);
        with(&[3, 9, 14, 1], |data| ntt(f17, data, 4));
        with(&[3, 9, 14, 1], |data| intt(f17, data, 4));
        {
            let mut out = [0; 4];
            let n = convolve_mod(f17, &[3, 9, 14], &[1, 7], &mut out, &mut [0; 8]);
            (n, out)
        };
        with(&[0; 4], |out| convolve_cyclic_mod(f17, &[3, 9, 14, 2], &[1, 7, 5, 4], out, &mut [0; 8]));
        // gf2m_add
        f4.add(13, 6);
        // gf2m_mul
        f4.mul(13, 6);
        // gf2m_pow
        f4.pow(13, 123_456_789);
        // gf2m_inv
        f4.inv(13);
        // gf2m_fill_tables
        (exp, log);
        // gf2m_mul_tables
        f4.mul_tables(&exp, &log, 13, 6);
        Gf2m::new(4, 21);
        with(&[0; 8], |out| rs2m_generator(f4, 4, 1, out));
        with(&[0; 15], |out| rs2m_encode(f4, 15, 11, 1, &w[..11], out, &mut [0; 16]));
        with(&[0; 4], |out| rs2m_syndromes(f4, 15, 11, 1, &w, out));
        with(&[0; 15], |out| rs2m_decode(f4, 15, 11, 1, &coded, &[2], out, &mut [0; 40]));
        with(&[0; 15], |out| rs2m_encode_bytes(f8, 15, 11, 1, &bytes[..11], out, &mut [0; 16]));
        with(&[0; 4], |out| rs2m_syndromes_bytes(f8, 15, 11, 1, &coded_bytes, out));
        with(&[0; 15], |out| rs2m_decode_bytes(f8, 15, 11, 1, &coded_bytes, &[2], out, &mut [0; 40]));
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [
        field_calls(),
        extension_calls(),
        code_calls(),
        transform_calls(),
    ]
    .concat()
    {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_values_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(changes("f(1)\t2\n", "f(1)\t2\ng(1)\t3\n"), [""; 0]);
    for new in ["f(1)\t3\n", ""] {
        assert!(changes("f(1)\t2\n", new)[0].starts_with("f(1): was 2"));
    }
}
