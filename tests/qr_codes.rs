//! Exact QR fixtures and cyclic-code identities (route P).
#[cfg(test)]
mod common;
use ricemath_finite_fields_codes::bch::{bch_encode, bch_generator, cyclic_encode, qr_generators};

fn product(mut a: u64, mut b: u64) -> u64 {
    let mut c = 0;
    while b != 0 {
        if b & 1 != 0 { c ^= a; }
        a <<= 1;
        b >>= 1;
    }
    c
}
fn remainder(mut a: u64, b: u64) -> u64 {
    while a != 0 && a.ilog2() >= b.ilog2() { a ^= b << (a.ilog2() - b.ilog2()); }
    a
}
#[test]
fn qr_factorization_and_distance() {
    for n in [7, 17, 23, 31, 41, 47] {
        let (a, b) = qr_generators(n).unwrap();
        assert!(a < b);
        assert_eq!(a.ilog2(), (n - 1) / 2);
        assert_eq!(b.ilog2(), (n - 1) / 2);
        assert_eq!(product(product(a, b), 3), (1_u64 << n) | 1);
        for g in [a, b] {
            let k = n - g.ilog2();
            let messages = if n <= 31 { 1_u64 << k } else { 256 };
            let mut d = n;
            for message in 0..messages {
                let word = cyclic_encode(n, g, message).unwrap();
                assert_eq!(remainder(word, g), 0);
                assert_eq!(word >> g.ilog2(), message);
                assert!(word < 1_u64 << n);
                if message != 0 { d = d.min(word.count_ones()); }
            }
            if n <= 31 { assert!(d * d >= n); }
        }
    }
}
#[test]
fn bch_convention_and_boundaries() {
    for (m, prim) in [(2, 7), (3, 11), (4, 19), (5, 37), (6, 67)] {
        let g = bch_generator(m, prim, 1).unwrap();
        let n = (1 << m) - 1;
        for message in [0, 1, (1_u64 << (n - g.ilog2())) - 1] {
            assert_eq!(cyclic_encode(n, g, message), bch_encode(m, prim, 1, message));
        }
    }
    for n in 2..=63 {
        let g = (1_u64 << n) - 1;
        assert_eq!(cyclic_encode(n, g, 1), Ok(g));
    }
}
