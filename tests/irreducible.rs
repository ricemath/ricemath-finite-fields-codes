//! Exact replay and route P properties for irreducible and primitive polynomials.
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::irreducible::{
    first_irreducible, first_primitive, is_irreducible, is_primitive, order_of_x,
};
use ricemath_finite_fields_codes::{Error, Fp, poly};

#[test]
fn replay_irreducibility() {
    let c = common::replay("irreducible::is_irreducible", |r| {
        is_irreducible(r.field(), &r.list("f")).map(common::value)
    });
    assert_eq!((c.rows, c.error_rows), (66, 4));
    let c = common::replay("irreducible::order_of_x", |r| {
        order_of_x(r.field(), &r.list("f")).map(common::value)
    });
    assert_eq!((c.rows, c.error_rows), (24, 46));
    let c = common::replay("irreducible::is_primitive", |r| {
        is_primitive(r.field(), &r.list("f")).map(common::value)
    });
    assert_eq!((c.rows, c.error_rows), (66, 4));
}

type Search = fn(Fp, usize, &mut [u32]) -> Result<usize, Error>;
fn search_result(r: &common::Row, search: Search) -> Result<String, Error> {
    let mut out = [7; 70];
    let len = search(r.field(), r.usize("m"), &mut out)?;
    assert_eq!(len, r.usize("m") + 1);
    assert!(out[len..].iter().all(|&c| c == 0));
    Ok(common::out_list(&out[..len]))
}

#[test]
fn replay_searches() {
    let c = common::replay("irreducible::first_irreducible", |r| {
        search_result(r, first_irreducible)
    });
    assert_eq!((c.rows, c.error_rows), (17, 2));
    let c = common::replay("irreducible::first_primitive", |r| {
        search_result(r, first_primitive)
    });
    assert_eq!((c.rows, c.error_rows), (16, 3));
}

fn candidate(mut code: u32, p: u32, n: usize) -> Vec<u32> {
    let mut f = vec![0; n + 1];
    for c in &mut f[..n] {
        *c = code % p;
        code /= p;
    }
    f[n] = 1;
    f
}

fn mobius(mut n: u32) -> i64 {
    let mut sign = 1;
    let limit = n;
    for q in 2..=limit {
        if n % q == 0 {
            n /= q;
            sign = -sign;
            if n % q == 0 {
                return 0;
            }
        }
    }
    sign
}

#[test]
fn gauss_counts() {
    for (p, max_n) in [(2_u32, 8_u32), (3, 5)] {
        let field = Fp::new(p).unwrap();
        for n in 1..=max_n {
            let count = (0..p.pow(n))
                .filter(|&code| {
                    is_irreducible(field, &candidate(code, p, usize::try_from(n).unwrap())).unwrap()
                })
                .count();
            let sum: i64 = (1..=n)
                .filter(|d| n % d == 0)
                .map(|d| mobius(d) * i64::from(p.pow(n / d)))
                .sum();
            assert_eq!(i64::try_from(count).unwrap(), sum / i64::from(n));
        }
    }
}

#[test]
fn products_are_reducible() {
    let field = Fp::new(7).unwrap();
    let mut seed = 17_u32;
    for i in 0..20 {
        seed = (seed * 109 + 89) % 65_521;
        let a = candidate(seed, 7, 1 + i % 4);
        seed = (seed * 109 + 89) % 65_521;
        let b = candidate(seed, 7, 1 + i % 3);
        let mut product = [0; 10];
        let len = poly::mul(field, &a, &b, &mut product).unwrap();
        assert!(!is_irreducible(field, &product[..len]).unwrap());
    }
}

#[test]
fn orders_and_first_primitive() {
    let mut count = 0;
    for (p, n) in [(2_u32, 4_u32), (3, 3), (5, 2)] {
        let field = Fp::new(p).unwrap();
        let n_usize = usize::try_from(n).unwrap();
        let mut earlier: Vec<_> = (0..p.pow(n))
            .map(|code| candidate(code, p, n_usize))
            .collect();
        earlier.sort_by_key(|f| {
            (
                *f[..n_usize].iter().max().unwrap(),
                f[..n_usize].iter().rev().copied().collect::<Vec<_>>(),
            )
        });
        let mut first = [7; 70];
        let len = first_primitive(field, n_usize, &mut first).unwrap();
        assert!(is_irreducible(field, &first[..len]).unwrap());
        assert!(is_primitive(field, &first[..len]).unwrap());
        for f in &earlier {
            if f == &first[..len] {
                break;
            }
            assert!(!is_primitive(field, f).unwrap());
        }
        for f in earlier
            .iter()
            .filter(|f| f[0] != 0 && is_irreducible(field, f).unwrap())
            .take(4)
        {
            if count == 10 {
                break;
            }
            let order = order_of_x(field, f).unwrap();
            let size = u64::from(p).pow(n) - 1;
            assert_eq!(size % order, 0);
            assert_eq!(is_primitive(field, f).unwrap(), order == size);
            count += 1;
        }
    }
    assert_eq!(count, 10);
}

#[test]
fn check_order_and_output_room() {
    let field = Fp::new(2).unwrap();
    let searches: [Search; 2] = [first_irreducible, first_primitive];
    for search in searches {
        assert!(matches!(
            search(field, 0, &mut []),
            Err(Error::InvalidInput { name: "m", .. })
        ));
        assert_eq!(
            search(field, 3, &mut [7; 3]),
            Err(Error::BufferTooSmall {
                name: "out",
                needed: 4
            })
        );
    }
    assert_eq!(is_irreducible(field, &[0, 1, 0]), Ok(true));
    assert_eq!(is_primitive(field, &[0, 1]), Ok(false));
    assert!(matches!(
        order_of_x(field, &[0, 1]),
        Err(Error::InvalidInput { name: "f", .. })
    ));
}
