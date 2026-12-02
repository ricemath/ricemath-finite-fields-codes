//! Exact polynomial counts and independent enumeration properties (route P).
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::Fp;
use ricemath_finite_fields_codes::irreducible::{
    count_irreducible, count_primitive, is_irreducible, is_primitive,
};

#[test]
fn enumerated_counts() {
    for p in [2_u32, 3] {
        let field = Fp::new(p).unwrap();
        for m in 1..=8_u32 {
            let mut irreducible = 0_u128;
            let mut primitive = 0_u64;
            for mut code in 0..p.pow(m) {
                let mut f = vec![0; usize::try_from(m).unwrap()];
                for c in &mut f {
                    *c = code % p;
                    code /= p;
                }
                f.push(1);
                irreducible += u128::from(is_irreducible(field, &f).unwrap());
                primitive += u64::from(is_primitive(field, &f).unwrap());
            }
            let m = usize::try_from(m).unwrap();
            assert_eq!(count_irreducible(field, m), Ok(irreducible));
            assert_eq!(count_primitive(field, m), Ok(primitive));
            assert!(u128::from(primitive) <= irreducible);
        }
    }
}

#[test]
fn replay_counts() {
    let mut lines = include_str!("data/poly_counts.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\tcase\targs\terror\tout\troutes")
    );
    let mut counts = [0; 3];
    for line in lines {
        let columns: Vec<_> = line.split('\t').collect();
        let [function, case, args, error, out, routes] = columns.as_slice() else {
            panic!("invalid row: {line}");
        };
        let (p, m) = args.split_once(';').unwrap();
        let field = Fp::new(p.strip_prefix("p=").unwrap().parse().unwrap()).unwrap();
        let m = m.strip_prefix("m=").unwrap().parse().unwrap();
        let result = match *function {
            "irreducible::count_irreducible" => count_irreducible(field, m).map(common::value),
            "irreducible::count_primitive" => count_primitive(field, m).map(common::value),
            _ => panic!("unknown function: {function}"),
        };
        match result {
            Ok(value) => {
                assert_eq!(*error, "-", "{case}");
                assert_eq!(value, *out, "{function}: {case}");
                assert!(routes.split(',').count() >= 2);
                counts[0] += 1;
            }
            Err(e) => {
                assert_eq!(common::error_text(&e), *error, "{function}: {case}");
                assert_eq!(*out, "-");
                counts[if *error == "Overflow" { 1 } else { 2 }] += 1;
            }
        }
    }
    assert_eq!(counts, [0, 0, 0]); // Replace with measured generator row counts.
}

#[test]
fn degree_one() {
    for p in [2_u32, 3, 5, 7, 251, 65521] {
        let field = Fp::new(p).unwrap();
        let mut n = p - 1;
        let mut phi = n;
        for q in 2..p {
            if n % q == 0 {
                phi = phi / q * (q - 1);
                while n % q == 0 {
                    n /= q;
                }
            }
        }
        assert_eq!(count_irreducible(field, 1), Ok(u128::from(p)));
        assert_eq!(count_primitive(field, 1), Ok(u64::from(phi)));
    }
}
