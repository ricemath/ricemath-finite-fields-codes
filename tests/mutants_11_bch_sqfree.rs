//! Mutant regressions for BCH, Hamming, Reed-Muller, square-free and factor routines.
use ricemath_finite_fields_codes::{
    Error, Factor, Fp,
    bch::{bch_dimension, bch_encode, bch_generator, cyclic_encode, qr_generators},
    factor::equal_degree_factorization,
    hamming::{
        extended_hamming_decode, extended_hamming_encode, hamming_decode, hamming_encode,
        hamming_syndrome,
    },
    reed_muller::{rm_decode, rm_encode, rm1_decode_ml},
    sqfree::{distinct_degree_factorization, squarefree_factorization},
};

fn mulp(f: Fp, a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = vec![0_u32; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] = f.add(out[i + j], f.mul(x, y));
        }
    }
    out
}

fn product(f: Fp, parts: &[&[u32]]) -> Vec<u32> {
    parts.iter().fold(vec![1], |acc, p| mulp(f, &acc, p))
}

type Func = fn(Fp, &[u32], &mut [Factor]) -> Result<usize, Error>;

fn run(f: Fp, poly: &[u32], func: Func) -> Vec<(u32, Vec<u32>)> {
    let mut out = [Factor::EMPTY; 16];
    let n = func(f, poly, &mut out).expect("factoring succeeds");
    assert!(out[n..].iter().all(|g| g.len == 0 && g.multiplicity == 0));
    out[..n]
        .iter()
        .map(|g| (g.multiplicity, g.poly().to_vec()))
        .collect()
}

#[test]
fn hamming_syndrome_of_single_and_double_errors() {
    for r in 2..=5_u32 {
        let n = (1_u32 << r) - 1;
        for p in 1..=n {
            assert_eq!(hamming_syndrome(r, 1_u64 << (p - 1)), Ok(p));
            for q in 1..p {
                assert_eq!(
                    hamming_syndrome(r, (1_u64 << (p - 1)) | (1_u64 << (q - 1))),
                    Ok(p ^ q)
                );
            }
        }
        assert!(hamming_syndrome(r, 1_u64 << n).is_err());
    }
}

#[test]
fn hamming_encode_is_a_code_of_distance_three() {
    let r = 3;
    let mut words = Vec::new();
    for m in 0..16_u64 {
        let w = hamming_encode(r, m).unwrap();
        assert_eq!(hamming_syndrome(r, w), Ok(0));
        let d = hamming_decode(r, w).unwrap();
        assert_eq!((d.message, d.errors, d.codeword), (m, 0, w));
        words.push(w);
    }
    for (i, &a) in words.iter().enumerate() {
        for &b in &words[..i] {
            assert!((a ^ b).count_ones() >= 3);
        }
    }
    assert_eq!(words[0], 0);
}

#[test]
fn extended_hamming_corrects_one_and_detects_two() {
    let r = 3;
    for m in 0..16_u64 {
        let w = extended_hamming_encode(r, m).unwrap();
        assert_eq!(w.count_ones() % 2, 0);
        assert_eq!(w & 0x7F, hamming_encode(r, m).unwrap());
        assert!(w < 256);
        let d = extended_hamming_decode(r, w).unwrap();
        assert_eq!((d.codeword, d.message, d.errors), (w, m, 0));
        for i in 0..8 {
            let d = extended_hamming_decode(r, w ^ (1 << i)).unwrap();
            assert_eq!((d.codeword, d.message, d.errors), (w, m, 1));
            for j in 0..i {
                assert_eq!(
                    extended_hamming_decode(r, w ^ (1 << i) ^ (1 << j)),
                    Err(Error::DecodingFailure)
                );
            }
        }
        assert!(extended_hamming_decode(r, w | 256).is_err());
    }
    assert!(extended_hamming_encode(r, 16).is_err());
}

#[test]
fn bch_15_codes_have_the_known_generators() {
    assert_eq!(bch_generator(4, 0b10011, 1), Ok(0b10011));
    assert_eq!(bch_generator(4, 0b10011, 2), Ok(0b1_1101_0001));
    assert_eq!(bch_generator(4, 0b10011, 3), Ok(0b101_0011_0111));
    assert_eq!(bch_generator(3, 0b1011, 2), Ok(0b111_1111));
    assert_eq!(bch_dimension(4, 0b10011, 2), Ok(7));
    let g = 0b1_1101_0001_u64;
    assert_eq!(bch_encode(4, 0b10011, 2, 1), Ok(g));
    let mut min = u32::MAX;
    for m in 1..128_u64 {
        let w = bch_encode(4, 0b10011, 2, m).unwrap();
        assert_eq!(w, cyclic_encode(15, g, m).unwrap());
        min = min.min(w.count_ones());
    }
    assert_eq!(min, 5);
    assert!(bch_encode(4, 0b10011, 2, 128).is_err());
}

#[test]
fn cyclic_encode_boundaries() {
    assert_eq!(cyclic_encode(7, 0b1011, 1), Ok(0b1011));
    assert_eq!(cyclic_encode(7, 0b1011, 2), Ok(0b10110));
    assert_eq!(
        cyclic_encode(7, 0b1011, 15).map(|w| w.count_ones() % 2),
        Ok(1)
    );
    assert!(cyclic_encode(7, 0b1011, 16).is_err());
    assert!(cyclic_encode(7, 1, 0).is_err());
    assert!(cyclic_encode(7, 0, 0).is_err());
    assert!(cyclic_encode(7, 0b10, 0).is_err());
    assert!(cyclic_encode(7, (1 << 7) | 1, 0).is_err());
    assert_eq!(
        cyclic_encode(7, 0b11, 63),
        Ok(63 << 1 | (u64::from(63_u64.count_ones()) % 2))
    );
    assert_eq!(cyclic_encode(2, 0b11, 1), Ok(0b11));
    assert!(cyclic_encode(2, 0b11, 2).is_err());
    assert!(cyclic_encode(1, 0b11, 0).is_err());
    assert!(cyclic_encode(64, 0b11, 0).is_err());
    assert!(cyclic_encode(63, 0b11, 1).is_ok());
}

#[test]
fn qr_generators_exist_only_for_the_right_primes() {
    for n in 0..=70_u32 {
        let ok = matches!(n, 7 | 17 | 23 | 31 | 41 | 47);
        match qr_generators(n) {
            Ok((a, b)) => {
                assert!(ok, "n = {n}");
                assert_ne!(a, b);
                for g in [a, b] {
                    assert_eq!(g.ilog2(), (n - 1) / 2);
                    assert_eq!(cyclic_encode(n, g, 0), Ok(0));
                }
            }
            Err(_) => assert!(!ok, "n = {n}"),
        }
    }
    let (a, b) = qr_generators(7).unwrap();
    let mut pair = [a, b];
    pair.sort_unstable();
    assert_eq!(pair, [0b1011, 0b1101]);
}

#[test]
fn equal_degree_factorization_orders_and_checks() {
    let f3 = Fp::new(3).unwrap();
    let q: [&[u32]; 3] = [&[1, 0, 1], &[2, 1, 1], &[2, 2, 1]];
    let prod = product(f3, &q);
    let mut out = [Factor::EMPTY; 6];
    assert_eq!(equal_degree_factorization(f3, &prod, 2, &mut out), Ok(3));
    for (g, want) in out.iter().zip(q) {
        assert_eq!((g.multiplicity, g.poly()), (1, want));
    }
    assert!(out[3..].iter().all(|g| g.len == 0));
    assert!(equal_degree_factorization(f3, &prod, 2, &mut out[..2]).is_err());
    assert_eq!(
        equal_degree_factorization(f3, &prod, 2, &mut out[..3]),
        Ok(3)
    );
    assert!(equal_degree_factorization(f3, &prod, 4, &mut out).is_err());
    let mixed = product(f3, &[&[1, 1], &[2, 1], &[1, 0, 1]]);
    assert!(equal_degree_factorization(f3, &mixed, 2, &mut out).is_err());
    assert!(equal_degree_factorization(f3, &mixed, 1, &mut out).is_err());

    let f2 = Fp::new(2).unwrap();
    let cubes: [&[u32]; 2] = [&[1, 1, 0, 1], &[1, 0, 1, 1]];
    let got = equal_degree_factorization(f2, &product(f2, &cubes), 3, &mut out);
    assert_eq!(got, Ok(2));
    assert_eq!(out[0].poly(), cubes[0]);
    assert_eq!(out[1].poly(), cubes[1]);

    let f7 = Fp::new(7).unwrap();
    let lin: Vec<Vec<u32>> = (0..5).map(|a| vec![a, 1]).collect();
    let refs: Vec<&[u32]> = lin.iter().map(Vec::as_slice).collect();
    assert_eq!(
        equal_degree_factorization(f7, &product(f7, &refs), 1, &mut out),
        Ok(5)
    );
    for (a, g) in out.iter().take(5).enumerate() {
        assert_eq!(g.poly(), [u32::try_from(a).unwrap(), 1]);
    }
}

#[test]
fn squarefree_parts_sorted_by_multiplicity() {
    let f3 = Fp::new(3).unwrap();
    let a: &[u32] = &[1, 1];
    let b: &[u32] = &[2, 1];
    let c: &[u32] = &[1, 0, 1];
    // (x+1)^3 (x+2) (x^2+1)^2: a cube is a p-th power, so the derivative step runs.
    let f = product(f3, &[a, a, a, b, c, c]);
    assert_eq!(
        run(f3, &f, squarefree_factorization),
        vec![(1, b.to_vec()), (2, c.to_vec()), (3, a.to_vec())]
    );
    let nine = product(f3, &[a, a, a, a, a, a, a, a, a]);
    assert_eq!(
        run(f3, &nine, squarefree_factorization),
        vec![(9, a.to_vec())]
    );
    let mixed = product(f3, &[a, a, a, a, b, b, b, b, b, b, b]);
    assert_eq!(
        run(f3, &mixed, squarefree_factorization),
        vec![(4, a.to_vec()), (7, b.to_vec())]
    );
    assert_eq!(run(f3, &[2], squarefree_factorization).len(), 0);
    let mut tiny = [Factor::EMPTY; 1];
    assert!(squarefree_factorization(f3, &f, &mut tiny).is_err());
    let f2 = Fp::new(2).unwrap();
    let x: &[u32] = &[0, 1];
    let y: &[u32] = &[1, 1, 1];
    let g = product(f2, &[x, x, y, y, y, y]);
    assert_eq!(
        run(f2, &g, squarefree_factorization),
        vec![(2, x.to_vec()), (4, y.to_vec())]
    );
}

#[test]
fn distinct_degree_groups() {
    let f2 = Fp::new(2).unwrap();
    let l: [&[u32]; 2] = [&[0, 1], &[1, 1]];
    let q: &[u32] = &[1, 1, 1];
    let c: &[u32] = &[1, 1, 0, 1];
    let d: &[u32] = &[1, 0, 0, 1, 1];
    let quint: &[u32] = &[1, 0, 1, 0, 0, 1];
    let f = product(f2, &[l[0], l[1], q, c]);
    assert_eq!(
        run(f2, &f, distinct_degree_factorization),
        vec![(1, mulp(f2, l[0], l[1])), (2, q.to_vec()), (3, c.to_vec())]
    );
    for irr in [l[0], q, c, d, quint] {
        assert_eq!(
            run(f2, irr, distinct_degree_factorization),
            vec![(u32::try_from(irr.len() - 1).unwrap(), irr.to_vec())]
        );
    }
    let two = product(f2, &[q, d]);
    assert_eq!(
        run(f2, &two, distinct_degree_factorization),
        vec![(2, q.to_vec()), (4, d.to_vec())]
    );
    let six = product(f2, &[c, quint, l[1]]);
    assert_eq!(
        run(f2, &six, distinct_degree_factorization),
        vec![(1, l[1].to_vec()), (3, c.to_vec()), (5, quint.to_vec())]
    );
    assert_eq!(run(f2, &[1], distinct_degree_factorization).len(), 0);
    assert!(
        distinct_degree_factorization(f2, &product(f2, &[q, q]), &mut [Factor::EMPTY; 4]).is_err()
    );
    assert!(distinct_degree_factorization(f2, &f, &mut [Factor::EMPTY; 2]).is_err());
    let f5 = Fp::new(5).unwrap();
    let h = product(f5, &[&[0, 1], &[1, 1], &[2, 1], &[3, 1], &[4, 1]]);
    assert_eq!(
        run(f5, &h, distinct_degree_factorization),
        vec![(1, h.clone())]
    );
}

fn weight_ones(word: u64, n: u32) -> u32 {
    (word & if n == 64 { u64::MAX } else { (1 << n) - 1 }).count_ones()
}

#[test]
fn rm_decode_corrects_up_to_half_the_distance() {
    for (r, m) in [(1_u32, 3_u32), (1, 4), (2, 4), (2, 5)] {
        let n = 1_u32 << m;
        let t = ((1_u32 << (m - r)) - 1) / 2;
        let k = ricemath_finite_fields_codes::reed_muller::rm_dimension(r, m).unwrap();
        for msg in (0..1_u64 << k).step_by(((1_u64 << k) / 37).max(1) as usize) {
            let w = rm_encode(r, m, msg).unwrap();
            let d = rm_decode(r, m, w).unwrap();
            assert_eq!((d.codeword, d.message, d.errors), (w, msg, 0));
            for i in 0..n {
                let d = rm_decode(r, m, w ^ (1 << i)).unwrap();
                assert_eq!((d.codeword, d.message, d.errors), (w, msg, 1));
                if t >= 3 {
                    let e = (1_u64 << i) | (1 << ((i + 1) % n)) | (1 << ((i + 5) % n));
                    let d = rm_decode(r, m, w ^ e).unwrap();
                    assert_eq!((d.codeword, d.message, d.errors), (w, msg, 3));
                }
            }
        }
    }
    // RM(1,3) has distance 4: every two-error word is a tie and fails.
    for i in 0..8 {
        for j in 0..i {
            assert_eq!(
                rm_decode(1, 3, (1 << i) | (1 << j)),
                Err(Error::DecodingFailure)
            );
        }
    }
    assert!(rm_decode(1, 3, 256).is_err());
    assert!(rm_decode(1, 3, 255).is_ok() || rm_decode(1, 3, 255) == Err(Error::DecodingFailure));
}

#[test]
fn rm1_ml_matches_brute_force_with_least_word_on_ties() {
    let mut s = 0x1234_5678_9ABC_DEF1_u64;
    for m in 1..=6_u32 {
        let n = 1_u32 << m;
        let words: Vec<u64> = (0..1_u64 << (m + 1))
            .map(|x| rm_encode(1, m, x).unwrap())
            .collect();
        let mut tests: Vec<u64> = Vec::new();
        for _ in 0..60 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            tests.push(if n == 64 { s } else { s & ((1 << n) - 1) });
        }
        if m <= 3 {
            tests = (0..1_u64 << n).collect();
        }
        for w in tests {
            let (mut best, mut bd) = (u64::MAX, u32::MAX);
            for &c in &words {
                let d = weight_ones(c ^ w, n);
                if d < bd || (d == bd && c < best) {
                    (best, bd) = (c, d);
                }
            }
            let got = rm1_decode_ml(m, w).unwrap();
            assert_eq!((got.codeword, got.errors), (best, bd), "m={m} w={w:#x}");
            assert_eq!(rm_encode(1, m, got.message), Ok(best));
        }
    }
}

#[test]
fn poly_mul_accumulates_exactly_for_unequal_lengths_and_large_modulus() {
    use ricemath_finite_fields_codes::poly;
    let f7 = Fp::new(7).unwrap();
    let mut out = [0_u32; 8];
    // (1 + 2x + 3x^2)(4 + 5x) = 4 + 13x + 22x^2 + 15x^3 = 4 + 6x + x^2 + x^3 mod 7.
    assert_eq!(poly::mul(f7, &[1, 2, 3], &[4, 5], &mut out), Ok(4));
    assert_eq!(out[..4], [4, 6, 1, 1]);
    assert_eq!(poly::mul(f7, &[4, 5], &[1, 2, 3], &mut out), Ok(4));
    assert_eq!(out[..4], [4, 6, 1, 1]);
    let p = 4_294_967_291_u32;
    let big = Fp::new(p).unwrap();
    // (-1 - x)(-1 - x) = 1 + 2x + x^2; (-1)(-1) sums stay exact near 2^64.
    assert_eq!(
        poly::mul(big, &[p - 1, p - 1], &[p - 1, p - 1], &mut out),
        Ok(3)
    );
    assert_eq!(out[..3], [1, 2, 1]);
    let a = [p - 1, p - 1, p - 1];
    assert_eq!(poly::mul(big, &a, &a, &mut out), Ok(5));
    assert_eq!(out[..5], [1, 2, 3, 2, 1]);
}
