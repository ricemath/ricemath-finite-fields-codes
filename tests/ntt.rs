//! Tests of the number-theoretic transform against the defining sum and the direct product.

use ricemath_finite_fields_codes::ntt::{convolve_cyclic_mod, convolve_mod, intt, ntt, ntt_root};
use ricemath_finite_fields_codes::{Error, Fp, is_prime};

/// Small deterministic values below `p` (a linear congruential step, no outside data).
fn fill(data: &mut [u32], seed: u64, p: u32) {
    let mut s = seed;
    for x in data.iter_mut() {
        s = s
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *x = u32::try_from((s >> 33) % u64::from(p)).unwrap();
    }
}

fn defining_sum(f: Fp, a: &[u32], w: u32) -> Vec<u32> {
    (0..a.len())
        .map(|k| {
            a.iter().enumerate().fold(0, |acc, (j, &x)| {
                f.add(acc, f.mul(x, f.pow(w, u64::try_from(j * k).unwrap())))
            })
        })
        .collect()
}

fn direct_product(f: Fp, a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] = f.add(out[i + j], f.mul(x, y));
        }
    }
    out
}

#[test]
fn ntt_equals_defining_sum() {
    for (p, n) in [
        (17_u32, 4_usize),
        (17, 16),
        (97, 32),
        (257, 256),
        (12289, 1024),
    ] {
        let f = Fp::new(p).unwrap();
        let w = ntt_root(f, n).unwrap();
        let mut data = vec![0; n];
        fill(&mut data, u64::from(p), p);
        let want = defining_sum(f, &data, w);
        ntt(f, &mut data, w).unwrap();
        assert_eq!(data, want, "p = {p}, n = {n}");
    }
}

#[test]
fn inverse_returns_the_input() {
    for (p, n) in [
        (17_u32, 8_usize),
        (257, 128),
        (12289, 2048),
        (3_221_225_473, 4096),
    ] {
        let f = Fp::new(p).unwrap();
        let w = ntt_root(f, n).unwrap();
        let mut data = vec![0; n];
        fill(&mut data, 7, p);
        let orig = data.clone();
        ntt(f, &mut data, w).unwrap();
        intt(f, &mut data, w).unwrap();
        assert_eq!(data, orig, "p = {p}, n = {n}");
    }
}

#[test]
fn linear_convolution_equals_direct_product() {
    for (p, la, lb) in [
        (17_u32, 2_usize, 3_usize),
        (97, 5, 9),
        (257, 40, 41),
        (12289, 100, 77),
    ] {
        let f = Fp::new(p).unwrap();
        let (mut a, mut b) = (vec![0; la], vec![0; lb]);
        fill(&mut a, 1, p);
        fill(&mut b, 2, p);
        let n = (la + lb - 1).next_power_of_two();
        let (mut out, mut scratch) = (vec![0; n], vec![0; n]);
        let m = convolve_mod(f, &a, &b, &mut out, &mut scratch).unwrap();
        assert_eq!(m, la + lb - 1);
        assert_eq!(&out[..m], &direct_product(f, &a, &b)[..], "p = {p}");
        assert!(out[m..].iter().all(|&x| x == 0));
    }
}

#[test]
fn cyclic_convolution_wraps_the_direct_product() {
    let (p, n) = (257_u32, 16_usize);
    let f = Fp::new(p).unwrap();
    let (mut a, mut b) = (vec![0; n], vec![0; n]);
    fill(&mut a, 3, p);
    fill(&mut b, 4, p);
    let full = direct_product(f, &a, &b);
    let mut want = vec![0; n];
    for (k, &v) in full.iter().enumerate() {
        want[k % n] = f.add(want[k % n], v);
    }
    let (mut out, mut scratch) = (vec![0; n], vec![0; n]);
    convolve_cyclic_mod(f, &a, &b, &mut out, &mut scratch).unwrap();
    assert_eq!(out, want);
}

#[test]
fn lengths_one_and_two() {
    let f = Fp::new(17).unwrap();
    let mut one = [5];
    ntt(f, &mut one, 1).unwrap();
    assert_eq!(one, [5]);
    intt(f, &mut one, 1).unwrap();
    assert_eq!(one, [5]);
    let mut two = [3, 4];
    ntt(f, &mut two, 16).unwrap();
    assert_eq!(two, [7, 16]); // 3 + 4 and 3 - 4
    intt(f, &mut two, 16).unwrap();
    assert_eq!(two, [3, 4]);
    let (mut out, mut scratch) = ([0], [0]);
    assert_eq!(convolve_mod(f, &[6], &[7], &mut out, &mut scratch), Ok(1));
    assert_eq!(out, [8]); // 42 mod 17
}

#[test]
fn prime_near_the_largest_supported_value() {
    // 4294967291 is the largest prime below 2^32; p - 1 = 2 * 3 * 5 * ..., so only n <= 2.
    let big = 4_294_967_291_u32;
    assert!(is_prime(big));
    let f = Fp::new(big).unwrap();
    let w = ntt_root(f, 2).unwrap();
    assert_eq!(w, big - 1);
    let mut data = [big - 1, big - 2];
    let want = defining_sum(f, &data, w);
    ntt(f, &mut data, w).unwrap();
    assert_eq!(data.to_vec(), want);
    intt(f, &mut data, w).unwrap();
    assert_eq!(data, [big - 1, big - 2]);
    // A prime of the form 3 * 2^30 + 1 near 2^32 supports long transforms.
    let p = 3_221_225_473_u32;
    let f = Fp::new(p).unwrap();
    let (a, b) = ([p - 1; 3], [p - 1; 3]);
    let (mut out, mut scratch) = ([0; 8], [0; 8]);
    let m = convolve_mod(f, &a, &b, &mut out, &mut scratch).unwrap();
    assert_eq!(&out[..m], &direct_product(f, &a, &b)[..]);
}

#[test]
fn bad_inputs_name_the_argument() {
    let f = Fp::new(17).unwrap();
    let name = |e: Result<(), Error>| match e {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(name(ntt(f, &mut [], 1)), "data");
    assert_eq!(name(ntt(f, &mut [1, 2, 3], 1)), "data");
    assert_eq!(name(ntt(f, &mut [0; 32], 1)), "data"); // 32 does not divide 16
    assert_eq!(name(ntt(f, &mut [17, 0], 16)), "data");
    assert_eq!(name(ntt(f, &mut [1, 2, 3, 4], 2)), "root"); // order 8, not 4
    assert_eq!(name(ntt(f, &mut [1, 2, 3, 4], 17)), "root");
    assert_eq!(name(intt(f, &mut [1, 2], 1)), "root");
    assert_eq!(
        ntt_root(f, 3).map(|_| ()).map_err(|e| e
            == Error::InvalidInput {
                name: "n",
                reason: "must be a power of two that divides p - 1"
            }),
        Err(true)
    );
    let (mut out, mut scratch) = ([0; 2], [0; 4]);
    assert_eq!(
        convolve_mod(f, &[1, 2], &[3, 4, 5], &mut out, &mut scratch),
        Err(Error::BufferTooSmall {
            name: "out",
            needed: 4
        })
    );
    assert!(matches!(
        convolve_mod(f, &[], &[1], &mut out, &mut scratch),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    let (mut big_out, mut big_scratch) = ([0; 64], [0; 64]);
    assert!(matches!(
        convolve_mod(f, &[1; 20], &[1; 20], &mut big_out, &mut big_scratch),
        Err(Error::InvalidInput { name: "n", .. })
    ));
}
