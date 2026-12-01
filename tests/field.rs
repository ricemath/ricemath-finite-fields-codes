//! Tests of the prime field GF(p) (seed): the replay of every fixture row and the route P
//! properties.

#[cfg(test)]
mod common;

use common::{replay, value};
use ricemath_finite_fields_codes::field::is_prime;
use ricemath_finite_fields_codes::{Error, Fp};

#[test]
fn replay_field() {
    let counts = [
        replay("field::new", |r| {
            Fp::new(r.u32("p")).map(|f| format!("p={}", f.modulus()))
        }),
        replay("field::is_prime", |r| Ok(value(is_prime(r.u32("n"))))),
        replay("field::add", |r| {
            Ok(value(r.field().add(r.u32("a"), r.u32("b"))))
        }),
        replay("field::sub", |r| {
            Ok(value(r.field().sub(r.u32("a"), r.u32("b"))))
        }),
        replay("field::mul", |r| {
            Ok(value(r.field().mul(r.u32("a"), r.u32("b"))))
        }),
        replay("field::div", |r| {
            r.field().div(r.u32("a"), r.u32("b")).map(value)
        }),
        replay("field::neg", |r| Ok(value(r.field().neg(r.u32("a"))))),
        replay("field::inv", |r| r.field().inv(r.u32("a")).map(value)),
        replay("field::order", |r| r.field().order(r.u32("a")).map(value)),
        replay("field::pow", |r| {
            Ok(value(r.field().pow(r.u32("a"), r.u64("e"))))
        }),
        replay("field::primitive_root", |r| {
            Ok(value(r.field().primitive_root()))
        }),
    ];
    let got: Vec<(usize, usize)> = counts.iter().map(|c| (c.rows, c.error_rows)).collect();
    assert_eq!(
        got,
        [
            (5, 9),
            (14, 0),
            (63, 0),
            (63, 0),
            (63, 0),
            (51, 12),
            (54, 0),
            (34, 20),
            (34, 20),
            (54, 0),
            (9, 0)
        ]
    );
}

/// Route P: the field laws on a sample, Fermat's little theorem, the inverse, and the order of
/// the primitive root.
#[test]
fn field_laws() {
    for p in [2_u32, 3, 7, 65_521, 4_294_967_291] {
        let f = Fp::new(p).unwrap();
        let xs = [0_u32, 1, 2 % p, p - 1, p / 2, 123_456_789 % p];
        for &a in &xs {
            assert_eq!(f.add(a, f.neg(a)), 0);
            assert_eq!(f.sub(a, a), 0);
            assert_eq!(f.pow(a, u64::from(p)), a);
            if a != 0 {
                assert_eq!(f.mul(a, f.inv(a).unwrap()), 1);
                assert_eq!(u64::from(p - 1) % f.order(a).unwrap(), 0);
            }
            for &b in &xs {
                assert_eq!(f.mul(a, b), f.mul(b, a));
                assert_eq!(f.add(f.mul(a, b), a), f.mul(a, f.add(b, 1)));
            }
        }
        let g = f.primitive_root();
        assert_eq!(f.order(g).unwrap(), u64::from(p - 1));
    }
    assert_eq!(Fp::new(4).unwrap_err(), Fp::new(1).unwrap_err());
    assert!(matches!(
        Fp::new(7).unwrap().order(14),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert_eq!(Fp::new(7).unwrap().inv(0), Err(Error::NoInverse));
}

/// The prime test agrees with trial division up to 10 000 and on the strong pseudoprimes of
/// the bases 2, 3, 5 and 7.
#[test]
fn prime_test_small_and_pseudoprimes() {
    let trial = |n: u32| n >= 2 && (2..n).take_while(|d| d * d <= n).all(|d| n % d != 0);
    for n in 0..10_000 {
        assert_eq!(is_prime(n), trial(n), "{n}");
    }
    for n in [2_047_u32, 1_373_653, 25_326_001, 3_215_031_751] {
        assert!(!is_prime(n), "{n}");
    }
    assert!(is_prime(u32::MAX - 4));
}
