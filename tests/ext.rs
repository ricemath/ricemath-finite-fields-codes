//! Exact fixture replay, quotient-algebra laws, and ordered input checks.
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::ext::ExtField;
use ricemath_finite_fields_codes::{Error, Fp, poly};

type Binary = fn(&ExtField, &[u32], &[u32], &mut [u32]) -> Result<(), Error>;
type Unary = fn(&ExtField, &[u32], &mut [u32]) -> Result<(), Error>;

#[test]
fn replay_ext() {
    for (name, expected) in [
        ("new", (8, 5)),
        ("add", (49, 1)),
        ("sub", (49, 0)),
        ("mul", (49, 1)),
        ("inv", (37, 12)),
        ("pow", (196, 0)),
        ("frobenius", (49, 0)),
        ("trace", (49, 0)),
        ("norm", (49, 0)),
    ] {
        let c = common::replay(&format!("ext::{name}"), |r| {
            let f = ExtField::new(r.field(), &r.list("modulus"))?;
            if name == "new" {
                return Ok(format!("m={}", f.degree()));
            }
            let a = r.list("a");
            let mut out = [7; 40];
            match name {
                "trace" => return f.trace(&a).map(common::value),
                "norm" => return f.norm(&a).map(common::value),
                "add" => f.add(&a, &r.list("b"), &mut out)?,
                "sub" => f.sub(&a, &r.list("b"), &mut out)?,
                "mul" => f.mul(&a, &r.list("b"), &mut out)?,
                "inv" => f.inv(&a, &mut out)?,
                "pow" => f.pow(&a, r.u64("e"), &mut out)?,
                _ => f.frobenius(&a, &mut out)?,
            }
            assert!(out[f.degree()..].iter().all(|&x| x == 0));
            Ok(common::out_list(&out[..f.degree()]))
        });
        assert_eq!((c.rows, c.error_rows), expected, "{name}");
    }
}

fn element(mut n: u32, p: u32, m: usize) -> Vec<u32> {
    (0..m)
        .map(|_| {
            let c = n % p;
            n /= p;
            c
        })
        .collect()
}

// Trial division independently selects irreducible small fixture moduli.
fn irreducible(field: Fp, modulus: &[u32]) -> bool {
    for d in 1..=(modulus.len() - 1) / 2 {
        for n in 0..field.modulus().pow(u32::try_from(d).unwrap()) {
            let mut divisor = element(n, field.modulus(), d);
            divisor.push(1);
            if poly::rem(field, modulus, &divisor, &mut [0; 40]).unwrap() == 0 {
                return false;
            }
        }
    }
    true
}

#[test]
fn exhaustive_small_fields_and_laws() {
    let mut fields = 0;
    for r in common::rows("ext::new")
        .into_iter()
        .filter(|r| r.error == "-")
    {
        let (p, modulus) = (r.u32("p"), r.list("modulus"));
        let f = ExtField::new(r.field(), &modulus).unwrap();
        let Some(q) = p.checked_pow(u32::try_from(f.degree()).unwrap()) else {
            continue;
        };
        if q >= 2000 || !irreducible(r.field(), &modulus) {
            continue;
        }
        fields += 1;
        let m = f.degree();
        for n in 0..q {
            let a = element(n, p, m);
            let (mut inverse, mut out) = (vec![7; m], vec![7; m]);
            if n != 0 {
                f.inv(&a, &mut inverse).unwrap();
                f.mul(&a, &inverse, &mut out).unwrap();
                assert_eq!(out, element(1, p, m));
            }
            f.pow(&a, u64::from(q), &mut out).unwrap();
            assert_eq!(out, a);
        }
        for n in 0..20 {
            let (a, b) = (element(n % q, p, m), element((n * 7 + 3) % q, p, m));
            let (mut sum, mut product, mut orbit, mut out) =
                (vec![0; m], vec![0; m], a.clone(), vec![0; m]);
            f.add(&a, &b, &mut sum).unwrap();
            f.mul(&a, &b, &mut product).unwrap();
            assert_eq!(
                f.trace(&sum).unwrap(),
                r.field().add(f.trace(&a).unwrap(), f.trace(&b).unwrap())
            );
            assert_eq!(
                f.norm(&product).unwrap(),
                r.field().mul(f.norm(&a).unwrap(), f.norm(&b).unwrap())
            );
            f.pow(&a, u64::from(p), &mut sum).unwrap();
            f.frobenius(&a, &mut out).unwrap();
            assert_eq!(sum, out);
            for _ in 0..m {
                f.frobenius(&orbit, &mut out).unwrap();
                orbit.clone_from(&out);
            }
            assert_eq!(orbit, a);
        }
    }
    assert!(fields >= 3);
}

#[test]
fn input_order_and_reducible_moduli() {
    let f = ExtField::new(Fp::new(7).unwrap(), &[6, 0, 1, 0, 0]).unwrap();
    assert_eq!(f.degree(), 2);
    assert_eq!(f.inv(&[1, 1], &mut [7; 3]), Err(Error::NoInverse));
    let binary: [Binary; 3] = [ExtField::add, ExtField::sub, ExtField::mul];
    let unary: [Unary; 4] = [
        ExtField::inv,
        ExtField::frobenius,
        |f, a, out| f.pow(a, 0, out),
        |f, a, out| f.pow(a, u64::MAX, out),
    ];
    for bad in [vec![], vec![0], vec![0; 3], vec![7, 0]] {
        for op in binary {
            assert!(matches!(
                op(&f, &bad, &bad, &mut []),
                Err(Error::InvalidInput { name: "a", .. })
            ));
            assert!(matches!(
                op(&f, &[0, 0], &bad, &mut []),
                Err(Error::InvalidInput { name: "b", .. })
            ));
        }
        for op in unary {
            assert!(matches!(
                op(&f, &bad, &mut []),
                Err(Error::InvalidInput { name: "a", .. })
            ));
        }
        assert!(matches!(
            f.trace(&bad),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            f.norm(&bad),
            Err(Error::InvalidInput { name: "a", .. })
        ));
    }
    let short = Err(Error::BufferTooSmall {
        name: "out",
        needed: 2,
    });
    for op in binary {
        assert_eq!(op(&f, &[0, 0], &[0, 0], &mut []), short);
    }
    for op in unary {
        assert_eq!(op(&f, &[0, 0], &mut []), short);
    }
    for modulus in [
        vec![],
        vec![0; 40],
        vec![1],
        vec![1, 2],
        vec![1; 34],
        vec![1, 1, 7],
    ] {
        assert!(matches!(
            ExtField::new(Fp::new(7).unwrap(), &modulus),
            Err(Error::InvalidInput {
                name: "modulus",
                ..
            })
        ));
    }
}
