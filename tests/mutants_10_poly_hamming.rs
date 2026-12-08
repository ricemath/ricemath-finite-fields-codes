//! Brute-force checks for the code facts that make the surviving mutants of
//! `docs/mutants/10-poly-hamming.md` equivalent: the erasure decoder of Reed-Solomon codes and the
//! maximum-likelihood decoder of first-order Reed-Muller codes agree with a search over every codeword.

use ricemath_finite_fields_codes::{
    Error, Fp, reed_muller::rm1_decode_ml, rm_encode, rs_decode::rs_decode_erasures, rs_encode,
};

/// Deterministic pseudo-random sequence (64-bit linear congruential step, high bits).
fn next(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state >> 33
}

#[test]
fn erasure_decoding_matches_a_search_over_all_codewords() {
    // RS(6, 2) over GF(7) with alpha = 3: distance 5, so 2e + f <= 4 is the decoding radius.
    let (p, n, k, alpha) = (7_u32, 6_usize, 2_usize, 3_u32);
    let field = Fp::new(p).unwrap();
    let mut codewords = Vec::new();
    for m0 in 0..p {
        for m1 in 0..p {
            let mut c = [0_u32; 6];
            rs_encode(field, n, k, alpha, &[m0, m1], &mut c).unwrap();
            codewords.push(c);
        }
    }
    let erasure_sets: [&[usize]; 7] = [
        &[],
        &[0],
        &[5],
        &[1, 4],
        &[0, 2, 3],
        &[5, 4, 3],
        &[0, 1, 2, 3],
    ];
    let mut state = 1_u64;
    for erasures in erasure_sets {
        for _ in 0..600 {
            let base = codewords[usize::try_from(next(&mut state) % 49).unwrap()];
            let mut word = base;
            let flips = next(&mut state) % 5;
            for _ in 0..flips {
                let pos = usize::try_from(next(&mut state) % 6).unwrap();
                word[pos] = u32::try_from(next(&mut state) % 7).unwrap();
            }
            for &e in erasures {
                if next(&mut state) % 2 == 0 {
                    word[e] = u32::try_from(next(&mut state) % 7).unwrap();
                }
            }
            // The codeword with 2e + f <= n - k is unique when it exists.
            let within: Vec<_> = codewords
                .iter()
                .filter(|c| {
                    let errors = (0..n)
                        .filter(|i| !erasures.contains(i) && c[*i] != word[*i])
                        .count();
                    2 * errors + erasures.len() <= n - k
                })
                .collect();
            assert!(within.len() <= 1);
            let mut out = [0_u32; 6];
            let got = rs_decode_erasures(field, n, k, alpha, &word, erasures, &mut out);
            match within.first() {
                Some(c) => {
                    let changed = (0..n).filter(|&i| c[i] != word[i]).count();
                    assert_eq!(got, Ok(changed), "word {word:?}, erasures {erasures:?}");
                    assert_eq!(&out, *c, "word {word:?}, erasures {erasures:?}");
                }
                None => assert_eq!(
                    got,
                    Err(Error::DecodingFailure),
                    "word {word:?}, erasures {erasures:?}"
                ),
            }
        }
    }
}

fn check_ml(m: u32, word: u64, codewords: &[u64]) {
    let best = codewords
        .iter()
        .map(|&c| ((c ^ word).count_ones(), c))
        .min()
        .unwrap();
    let d = rm1_decode_ml(m, word).unwrap();
    assert_eq!((d.errors, d.codeword), best, "m = {m}, word = {word}");
}

#[test]
fn first_order_ml_decoding_picks_the_nearest_least_codeword() {
    // Nearest codeword first, then the least word on a tie (the documented order).
    for m in 1..=6_u32 {
        let codewords: Vec<u64> = (0..(1_u64 << (m + 1)))
            .map(|msg| rm_encode(1, m, msg).unwrap())
            .collect();
        let n = 1_u32 << m;
        if m <= 4 {
            for word in 0..(1_u64 << n) {
                check_ml(m, word, &codewords);
            }
        } else {
            let mut state = u64::from(m);
            for _ in 0..3000 {
                let word = (next(&mut state) << 32 | next(&mut state))
                    & if n == 64 { u64::MAX } else { (1 << n) - 1 };
                check_ml(m, word, &codewords);
            }
            for &c in &codewords {
                check_ml(m, c, &codewords);
            }
        }
    }
}
