//! Property tests with a fixed seed: laws, symmetry and round trips. Each value is exact, so there is no
//! tolerance. A failure gives the case that failed.

use ricemath_finite_fields_codes::ntt::{convolve_mod, intt, ntt, ntt_root};
use ricemath_finite_fields_codes::poly::{add, degree, div_rem, eval, mul, mul_mod, pow_mod};
use ricemath_finite_fields_codes::reed_muller::rm1_decode_ml;
use ricemath_finite_fields_codes::rs_gf2m::Gf2m;
use ricemath_finite_fields_codes::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A number in `0..bound`.
    fn below(&mut self, bound: u64) -> u64 {
        (self.next() >> 11) % bound
    }

    /// A number in `0..bound` as `usize`.
    fn index(&mut self, bound: usize) -> usize {
        usize::try_from(self.below(u64::try_from(bound).unwrap())).unwrap()
    }

    /// A number in `0..bound` as `u32`.
    fn small(&mut self, bound: u32) -> u32 {
        u32::try_from(self.below(u64::from(bound))).unwrap()
    }
}

/// Runs a law `CASES` times with the generator of the seed.
fn law(seed: u64, mut check: impl FnMut(&mut Random)) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(&mut random);
    }
}

fn poly(random: &mut Random, p: u32, len: usize) -> Vec<u32> {
    (0..len).map(|_| random.small(p)).collect()
}

const PRIMES: [u32; 6] = [2, 3, 7, 97, 65_537, 4_294_967_291];

#[test]
fn field_operations_are_inverse_functions() {
    law(13, |r| {
        let f = Fp::new(PRIMES[r.index(6)]).unwrap();
        let p = f.modulus();
        let (a, b) = (r.small(p), r.small(p));
        assert_eq!(f.sub(f.add(a, b), b), a, "p={p} a={a} b={b}");
        assert_eq!(f.add(a, f.neg(a)), 0, "p={p} a={a}");
        assert_eq!(f.mul(a, b), f.mul(b, a), "p={p} a={a} b={b}");
        if b != 0 {
            assert_eq!(f.mul(f.div(a, b).unwrap(), b), a, "p={p} a={a} b={b}");
            assert_eq!(f.pow(b, u64::from(p) - 1), 1, "Fermat: p={p} b={b}");
        }
    });
}

#[test]
fn polynomial_division_and_multiplication_agree() {
    law(29, |r| {
        let f = Fp::new(PRIMES[r.index(5)]).unwrap();
        let p = f.modulus();
        let (a, mut b) = (poly(r, p, 6), poly(r, p, 3));
        b.push(1 + r.small(p - 1));
        let (mut q, mut rem) = ([0; 8], [0; 8]);
        let (nq, nr) = div_rem(f, &a, &b, &mut q, &mut rem).unwrap();
        let mut back = [0; 16];
        let n = mul(f, &q[..nq], &b, &mut back).unwrap();
        let mut sum = [0; 16];
        add(f, &back[..n], &rem[..nr], &mut sum).unwrap();
        let mut want = a.clone();
        while want.last() == Some(&0) {
            want.pop();
        }
        let m = degree(&sum).map_or(0, |d| d + 1);
        assert_eq!(&sum[..m], &want[..], "p={p} a={a:?} b={b:?}");
        let x = r.small(p);
        let (ea, eb) = (eval(f, &a, x).unwrap(), eval(f, &b, x).unwrap());
        let mut prod = [0; 16];
        let n = mul(f, &a, &b, &mut prod).unwrap();
        assert_eq!(
            eval(f, &prod[..n], x).unwrap(),
            f.mul(ea, eb),
            "evaluation is a ring map"
        );
    });
}

#[test]
fn modular_power_matches_repeated_modular_product() {
    law(31, |r| {
        let f = Fp::new(97).unwrap();
        let (a, m) = (poly(r, 97, 3), [5, 3, 1, 1]);
        let e = r.below(40);
        let mut want = [0; 8];
        want[0] = 1;
        let mut len = 1;
        for _ in 0..e {
            let mut next = [0; 8];
            len = mul_mod(f, &want[..len], &a, &m, &mut next).unwrap();
            want = next;
        }
        let mut got = [0; 8];
        let n = pow_mod(f, &a, e, &m, &mut got).unwrap();
        assert_eq!(got[..n.max(1)], want[..n.max(1)], "a={a:?} e={e}");
    });
}

#[test]
fn number_theoretic_transform_round_trips_and_convolves() {
    let f = Fp::new(257).unwrap();
    let root = ntt_root(f, 8).unwrap();
    law(41, |r| {
        let data: Vec<u32> = poly(r, 257, 8);
        let mut x = data.clone();
        ntt(f, &mut x, root).unwrap();
        intt(f, &mut x, root).unwrap();
        assert_eq!(x, data, "round trip");
        let (a, b) = (poly(r, 257, 3), poly(r, 257, 4));
        let (mut got, mut want) = ([0; 8], [0; 8]);
        let n = convolve_mod(f, &a, &b, &mut got, &mut [0; 16]).unwrap();
        let k = mul(f, &a, &b, &mut want).unwrap();
        assert!(
            got[k..n].iter().all(|&x| x == 0),
            "the length is not above the product"
        );
        assert_eq!(got[..k], want[..k], "convolution a={a:?} b={b:?}");
    });
}

#[test]
fn reed_solomon_corrects_one_error() {
    let f = Fp::new(7).unwrap();
    law(53, |r| {
        let message = poly(r, 7, 4);
        let mut word = [0; 6];
        rs_encode(f, 6, 4, 3, &message, &mut word).unwrap();
        let mut syndromes = [1; 2];
        rs_syndromes(f, 6, 4, 3, &word, &mut syndromes).unwrap();
        assert_eq!(
            syndromes,
            [0, 0],
            "a codeword has zero syndromes: {message:?}"
        );
        let mut bad = word;
        let at = r.index(6);
        bad[at] = (bad[at] + 1 + r.small(6)) % 7;
        let mut out = [0; 6];
        rs_decode(f, 6, 4, 3, &bad, &mut out).unwrap();
        assert_eq!(out, word, "message {message:?} error at {at}");
    });
}

#[test]
fn binary_codes_correct_their_radius() {
    law(61, |r| {
        let message = r.below(1 << 11);
        let word = hamming_encode(4, message).unwrap();
        assert_eq!(hamming_syndrome(4, word).unwrap(), 0, "message {message}");
        let flipped = word ^ (1 << r.below(15));
        assert_eq!(
            hamming_decode(4, flipped).unwrap().codeword,
            word,
            "message {message}"
        );
        let ext = extended_hamming_encode(4, message).unwrap();
        let flipped = ext ^ (1 << r.below(16));
        assert_eq!(
            extended_hamming_decode(4, flipped).unwrap().codeword,
            ext,
            "message {message}"
        );
        let k = bch_dimension(4, 19, 2).unwrap();
        let m = r.below(1 << k);
        let code = bch_encode(4, 19, 2, m).unwrap();
        let bad = code ^ (1 << r.below(15)) ^ (1 << r.below(15));
        if bad.count_ones() + 2 >= code.count_ones() || bad != code {
            let got = bch_decode(4, 19, 2, bad).unwrap();
            assert_eq!(got.codeword, code, "bch message {m}");
        }
        let rm = r.below(1 << rm_dimension(1, 4).unwrap());
        let code = rm_encode(1, 4, rm).unwrap();
        let bad = code ^ (1 << r.below(16)) ^ (1 << r.below(16));
        assert_eq!(
            rm_decode(1, 4, bad).unwrap().codeword,
            code,
            "rm message {rm}"
        );
        assert_eq!(
            rm1_decode_ml(4, bad).unwrap().codeword,
            code,
            "rm1 message {rm}"
        );
    });
}

#[test]
fn weight_enumerators_obey_macwilliams_and_krawtchouk_symmetry() {
    let f = Fp::new(2).unwrap();
    law(71, |r| {
        let n = 3 + r.index(5);
        let g: Vec<u32> = (0..n).map(|_| r.small(2)).collect();
        if g.iter().all(|&x| x == 0) {
            return;
        }
        let mut a = vec![0; n + 1];
        weight_distribution(f, n, 1, &g, &mut a).unwrap();
        assert_eq!(
            a.iter().sum::<u64>(),
            2,
            "a code with k = 1 has 2 words: {g:?}"
        );
        let mut dual = vec![0; n + 1];
        macwilliams(2, n, 1, &a, &mut dual).unwrap();
        assert_eq!(dual.iter().sum::<u64>(), 1 << (n - 1), "dual size {g:?}");
        let (q, j, x) = (2 + r.small(4), r.small(9), r.small(9));
        let nn = 9;
        assert_eq!(krawtchouk(q, nn, 0, x).unwrap(), 1, "K_0 is 1");
        if x > 0 {
            // (q-1)^j C(n,j) K_x(j) = (q-1)^x C(n,x) K_j(x) is the symmetry of the Krawtchouk numbers.
            let pow = |e: u32| i128::from(q - 1).pow(e);
            let c = |a: u32, b: u32| krawtchouk(2, a, b, 0).unwrap();
            let left = pow(j) * c(nn, j) * krawtchouk(q, nn, x, j).unwrap();
            let right = pow(x) * c(nn, x) * krawtchouk(q, nn, j, x).unwrap();
            assert_eq!(left, right, "q={q} j={j} x={x}");
        }
    });
}

#[test]
fn bounds_keep_their_order() {
    law(83, |r| {
        let (q, n) = (2 + r.small(4), 5 + r.small(15));
        let d = 3 + r.small(n - 3);
        let radius = r.small(n);
        let (v0, v1) = (
            sphere_volume(q, n, radius).unwrap(),
            sphere_volume(q, n, (radius + 1).min(n)).unwrap(),
        );
        assert!(v0 <= v1, "sphere volume grows: q={q} n={n} r={radius}");
        let (hamming, singleton) = (hamming_bound(q, n, d), singleton_bound(q, n, d));
        if let (Ok(h), Ok(s)) = (hamming, singleton) {
            let gv = gilbert_varshamov_bound(q, n, d).unwrap();
            assert!(
                gv <= h && gv <= s,
                "the lower bound is below the upper bounds: q={q} n={n} d={d}"
            );
        }
    });
}

#[test]
fn binary_extension_field_laws() {
    let f = Gf2m::new(8, 0x11d).unwrap();
    let (mut exp, mut log) = ([0; 256], [0; 256]);
    f.fill_tables(&mut exp, &mut log).unwrap();
    law(97, |r| {
        let (a, b) = (
            u16::try_from(r.below(256)).unwrap(),
            u16::try_from(r.below(256)).unwrap(),
        );
        assert_eq!(f.mul(a, b).unwrap(), f.mul(b, a).unwrap(), "a={a} b={b}");
        assert_eq!(
            f.mul_tables(&exp, &log, a, b).unwrap(),
            f.mul(a, b).unwrap(),
            "a={a} b={b}"
        );
        assert_eq!(f.add(f.add(a, b).unwrap(), b).unwrap(), a, "a={a} b={b}");
        if a != 0 {
            assert_eq!(f.mul(a, f.inv(a).unwrap()).unwrap(), 1, "a={a}");
            assert_eq!(f.pow(a, 255).unwrap(), 1, "a={a}");
        }
    });
}

#[test]
fn extension_field_laws() {
    let ext = ExtField::new(Fp::new(3).unwrap(), &[2, 2, 0, 1]).unwrap();
    law(101, |r| {
        let (a, b) = (poly(r, 3, 3), poly(r, 3, 3));
        let (mut ab, mut ba) = ([0; 3], [0; 3]);
        ext.mul(&a, &b, &mut ab).unwrap();
        ext.mul(&b, &a, &mut ba).unwrap();
        assert_eq!(ab, ba, "a={a:?} b={b:?}");
        if a.iter().any(|&x| x != 0) {
            let (mut inv, mut one) = ([0; 3], [0; 3]);
            ext.inv(&a, &mut inv).unwrap();
            ext.mul(&a, &inv, &mut one).unwrap();
            assert_eq!(one, [1, 0, 0], "a={a:?}");
            let (mut frob, mut cube) = ([0; 3], [0; 3]);
            ext.frobenius(&a, &mut frob).unwrap();
            ext.pow(&a, 3, &mut cube).unwrap();
            assert_eq!(frob, cube, "Frobenius is the p-th power: a={a:?}");
        }
    });
}

#[test]
fn irreducible_search_and_factoring_are_consistent() {
    let f = Fp::new(5).unwrap();
    law(103, |r| {
        let m = 2 + r.index(4);
        let mut out = [0; 8];
        let n = first_irreducible(f, m, &mut out).unwrap();
        assert!(is_irreducible(f, &out[..n]).unwrap(), "m={m}");
        let (a, b) = (poly(r, 5, 3), poly(r, 5, 3));
        let (mut ma, mut mb) = (a.clone(), b.clone());
        ma.push(1);
        mb.push(1);
        let mut product = [0; 16];
        let len = mul(f, &ma, &mb, &mut product).unwrap();
        let mut factors = [Factor::EMPTY; 8];
        let count = factor(f, &product[..len], &mut factors).unwrap();
        let degree: usize = factors[..count]
            .iter()
            .map(|x| (x.poly().len() - 1) * usize::try_from(x.multiplicity).unwrap())
            .sum();
        assert_eq!(
            degree,
            len - 1,
            "the degrees of the factors add up: {ma:?} {mb:?}"
        );
    });
}
