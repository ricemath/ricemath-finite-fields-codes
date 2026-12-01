//! Tests of the polynomials over GF(p) (seed): the replay of every fixture row and the route P
//! properties.

#[cfg(test)]
mod common;

use common::{Row, out_list, replay, value};
use ricemath_finite_fields_codes::{Error, Fp, MAX_LEN, poly};

/// An output slice of `2 MAX_LEN + 3` entries filled with a marker, so that a function that does
/// not zero `out[len..]` is found.
fn buf() -> Vec<u32> {
    vec![7; 2 * MAX_LEN + 3]
}

/// `out=[..]` of `out[..len]`, after the check that the rest is zero.
fn result(out: &[u32], len: usize) -> String {
    assert!(out[len..].iter().all(|&c| c == 0), "out[len..] is not zero");
    out_list(&out[..len])
}

type Binary = fn(Fp, &[u32], &[u32], &mut [u32]) -> Result<usize, Error>;

fn binary(r: &Row, f: Binary) -> Result<String, Error> {
    let mut out = buf();
    let len = f(r.field(), &r.list("a"), &r.list("b"), &mut out)?;
    Ok(result(&out, len))
}

#[test]
fn replay_poly() {
    let counts = [
        replay("poly::degree", |r| {
            Ok(poly::degree(&r.list("a")).map_or_else(|| value("none"), value))
        }),
        replay("poly::add", |r| binary(r, poly::add)),
        replay("poly::sub", |r| binary(r, poly::sub)),
        replay("poly::mul", |r| binary(r, poly::mul)),
        replay("poly::gcd", |r| binary(r, poly::gcd)),
        replay("poly::rem", |r| binary(r, poly::rem)),
        replay("poly::div_rem", |r| {
            let (mut q, mut rr) = (buf(), buf());
            let (lq, lr) = poly::div_rem(r.field(), &r.list("a"), &r.list("b"), &mut q, &mut rr)?;
            let (q, rr) = (result(&q, lq), result(&rr, lr));
            Ok(format!("q={};r={}", &q[4..], &rr[4..]))
        }),
        replay("poly::scale", |r| {
            let mut out = buf();
            let len = poly::scale(r.field(), &r.list("a"), r.u32("c"), &mut out)?;
            Ok(result(&out, len))
        }),
        replay("poly::monic", |r| {
            let mut out = buf();
            let len = poly::monic(r.field(), &r.list("a"), &mut out)?;
            Ok(result(&out, len))
        }),
        replay("poly::eval", |r| {
            poly::eval(r.field(), &r.list("a"), r.u32("x")).map(value)
        }),
        replay("poly::derivative", |r| {
            let mut out = buf();
            let len = poly::derivative(r.field(), &r.list("a"), &mut out)?;
            Ok(result(&out, len))
        }),
        replay("poly::mul_mod", |r| {
            let mut out = buf();
            let len = poly::mul_mod(
                r.field(),
                &r.list("a"),
                &r.list("b"),
                &r.list("m"),
                &mut out,
            )?;
            Ok(result(&out, len))
        }),
        replay("poly::pow_mod", |r| {
            let mut out = buf();
            let len = poly::pow_mod(r.field(), &r.list("a"), r.u64("e"), &r.list("m"), &mut out)?;
            Ok(result(&out, len))
        }),
    ];
    let got: Vec<(usize, usize)> = counts.iter().map(|c| (c.rows, c.error_rows)).collect();
    assert_eq!(
        got,
        [
            (6, 0),
            (50, 2),
            (50, 2),
            (50, 2),
            (50, 2),
            (50, 1),
            (50, 1),
            (50, 0),
            (44, 1),
            (50, 1),
            (50, 0),
            (50, 1),
            (250, 2)
        ]
    );
}

/// Route P: `a = q b + r` with `deg r < deg b`; the gcd divides both and is monic; the product
/// rule of the derivative; `x^(p^2) = x` modulo an irreducible quadratic.
#[test]
fn division_gcd_derivative() {
    let f = Fp::new(13).unwrap();
    let a = [3_u32, 0, 7, 1, 12, 5, 9];
    let b = [2_u32, 11, 4, 6];
    let (mut q, mut r) = ([0_u32; 8], [0_u32; 8]);
    let (lq, lr) = poly::div_rem(f, &a, &b, &mut q, &mut r).unwrap();
    assert!(lr < 4);
    let (mut qb, mut back) = ([0_u32; 12], [0_u32; 12]);
    let lqb = poly::mul(f, &q[..lq], &b, &mut qb).unwrap();
    let lb = poly::add(f, &qb[..lqb], &r[..lr], &mut back).unwrap();
    assert_eq!(&back[..lb], &a);
    let mut g = [0_u32; 8];
    let lg = poly::gcd(f, &a, &b, &mut g).unwrap();
    assert_eq!(g[lg - 1], 1);
    let mut rem = [0_u32; 8];
    assert_eq!(poly::rem(f, &a, &g[..lg], &mut rem), Ok(0));
    assert_eq!(poly::rem(f, &b, &g[..lg], &mut rem), Ok(0));
    // (a b)' = a' b + a b'.
    let (mut ab, mut d1, mut da, mut db, mut t1, mut t2, mut d2) = (
        [0_u32; 12],
        [0_u32; 12],
        [0_u32; 12],
        [0_u32; 12],
        [0_u32; 12],
        [0_u32; 12],
        [0_u32; 12],
    );
    let lab = poly::mul(f, &a, &b, &mut ab).unwrap();
    let l1 = poly::derivative(f, &ab[..lab], &mut d1).unwrap();
    let lda = poly::derivative(f, &a, &mut da).unwrap();
    let ldb = poly::derivative(f, &b, &mut db).unwrap();
    let lt1 = poly::mul(f, &da[..lda], &b, &mut t1).unwrap();
    let lt2 = poly::mul(f, &a, &db[..ldb], &mut t2).unwrap();
    let l2 = poly::add(f, &t1[..lt1], &t2[..lt2], &mut d2).unwrap();
    assert_eq!(&d1[..l1], &d2[..l2]);
    // x^2 + 1 is irreducible over GF(7) (7 = 3 mod 4): x^49 = x.
    let f7 = Fp::new(7).unwrap();
    let mut out = [0_u32; 3];
    assert_eq!(poly::pow_mod(f7, &[0, 1], 49, &[1, 0, 1], &mut out), Ok(2));
    assert_eq!(out, [0, 1, 0]);
}

/// The input checks come first; a short output is `BufferTooSmall` with the needed length.
#[test]
fn input_checks_and_buffers() {
    let f = Fp::new(5).unwrap();
    let mut out = [0_u32; 2];
    assert!(matches!(
        poly::mul(f, &[1, 5], &[1], &mut out),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert_eq!(
        poly::mul(f, &[1, 1], &[1, 1], &mut out),
        Err(Error::BufferTooSmall {
            name: "out",
            needed: 3
        })
    );
    let (mut q, mut r) = ([0_u32; 1], [0_u32; 4]);
    assert_eq!(
        poly::div_rem(f, &[1, 2, 3], &[1, 1], &mut q, &mut r),
        Err(Error::BufferTooSmall {
            name: "q",
            needed: 2
        })
    );
    let long = [1_u32; 66];
    assert!(matches!(
        poly::eval(f, &long, 1),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    let mut zero_len = [9_u32; 3];
    assert_eq!(poly::sub(f, &[1, 2], &[1, 2], &mut zero_len), Ok(0));
    assert_eq!(zero_len, [0, 0, 0]);
}
