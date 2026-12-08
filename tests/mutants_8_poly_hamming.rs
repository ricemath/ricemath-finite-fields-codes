//! Boundary checks for the code facts that make the surviving mutants of
//! `docs/mutants/8-poly-hamming.md` equivalent. All expected values are exact mathematics.

use ricemath_finite_fields_codes::{
    Fp, MAX_DEGREE, bch_decode, bch_encode, extended_hamming_decode, extended_hamming_encode,
    hamming_syndrome, poly, rm_decode, rm_encode, rs_decode::rs_decode_erasures,
};

#[test]
fn syndrome_of_the_all_ones_word_is_zero() {
    // XOR of 1..=2^r-1 is 0 for r >= 2: complementing the selected positions keeps the syndrome.
    for r in 2..=6_u32 {
        let n = (1_u32 << r) - 1;
        let all = (1_u64 << n) - 1;
        assert_eq!(hamming_syndrome(r, all), Ok(0), "r = {r}");
    }
}

#[test]
fn extended_words_have_even_weight_and_top_parity_bit() {
    for r in 2..=4_u32 {
        let k = (1_u32 << r) - 1 - r;
        let top = 1_u64 << ((1_u32 << r) - 1);
        for message in 0..(1_u64 << k) {
            let word = extended_hamming_encode(r, message).unwrap();
            assert_eq!(word.count_ones() % 2, 0, "r = {r}, message = {message}");
            let low = extended_hamming_encode(r, message).unwrap() & (top - 1);
            assert_eq!(word & top != 0, low.count_ones() % 2 == 1);
            let d = extended_hamming_decode(r, word).unwrap();
            assert_eq!((d.codeword, d.message, d.errors), (word, message, 0));
        }
    }
    // r = 6: the parity bit is bit 63, the top bit of a u64.
    let k = 64 - 1 - 6;
    let word = extended_hamming_encode(6, (1_u64 << k) - 1).unwrap();
    assert_eq!(word.count_ones() % 2, 0);
    let d = extended_hamming_decode(6, word).unwrap();
    assert_eq!((d.codeword, d.errors), (word, 0));
}

#[test]
fn product_of_two_full_length_polynomials() {
    // (1 + x + ... + x^D)^2 has coefficient min(k, 2D - k) + 1 at x^k, D = MAX_DEGREE.
    let field = Fp::new(1009).unwrap();
    let a = [1_u32; MAX_DEGREE + 1];
    let mut out = [7_u32; 2 * MAX_DEGREE + 2];
    assert_eq!(poly::mul(field, &a, &a, &mut out), Ok(2 * MAX_DEGREE + 1));
    for (k, &c) in out.iter().enumerate().take(2 * MAX_DEGREE + 1) {
        let want = k.min(2 * MAX_DEGREE - k) + 1;
        assert_eq!(c as usize, want, "k = {k}");
    }
    assert_eq!(out[2 * MAX_DEGREE + 1], 0);
    // x^D * x^D = x^(2D): the last coefficient of the product at the capacity limit.
    let mut x = [0_u32; MAX_DEGREE + 1];
    x[MAX_DEGREE] = 1;
    assert_eq!(poly::mul(field, &x, &x, &mut out), Ok(2 * MAX_DEGREE + 1));
    assert!(out[..2 * MAX_DEGREE].iter().all(|&c| c == 0));
    assert_eq!(out[2 * MAX_DEGREE], 1);
}

#[test]
fn bch_codewords_decode_with_zero_errors() {
    // The (7, 4) BCH code with x^3 + x + 1: every codeword has all-zero syndromes.
    for message in 0..16_u64 {
        let codeword = bch_encode(3, 11, 1, message).unwrap();
        let d = bch_decode(3, 11, 1, codeword).unwrap();
        assert_eq!((d.codeword, d.message, d.errors), (codeword, message, 0));
    }
}

#[test]
fn reed_muller_codewords_decode_with_zero_errors() {
    for (r, m, k) in [(1_u32, 3_u32, 4_u32), (1, 4, 5), (2, 4, 11)] {
        for message in 0..(1_u64 << k) {
            let codeword = rm_encode(r, m, message).unwrap();
            let d = rm_decode(r, m, codeword).unwrap();
            assert_eq!((d.codeword, d.message, d.errors), (codeword, message, 0));
        }
    }
}

#[test]
fn erasures_at_the_full_redundancy() {
    // GF(5), n = 4, k = 1, alpha = 2: one known symbol fixes the codeword (MDS), so a known 0
    // gives the zero codeword. n - k = 3 erasures is the limit.
    let field = Fp::new(5).unwrap();
    let mut out = [9_u32; 4];
    assert_eq!(
        rs_decode_erasures(field, 4, 1, 2, &[1, 2, 3, 0], &[0, 1, 2], &mut out),
        Ok(3)
    );
    assert_eq!(out, [0, 0, 0, 0]);
    assert_eq!(
        rs_decode_erasures(field, 4, 1, 2, &[0, 0, 0, 0], &[0, 1, 2], &mut out),
        Ok(0)
    );
    assert_eq!(out, [0, 0, 0, 0]);
}
