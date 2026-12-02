//! Exact generated rows and minimal-polynomial/order properties in quotient algebras.
#[cfg(test)]
mod common;
use ricemath_finite_fields_codes::{Error, ExtField, Fp, is_irreducible};

#[test]
fn checks_before_arithmetic() {
    let f = ExtField::new(Fp::new(2).unwrap(), &[1, 1, 1]).unwrap();
    assert!(matches!(
        f.min_poly(&[], &mut []),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        f.order(&[2, 0]),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert_eq!(
        f.min_poly(&[0, 1], &mut [0; 2]),
        Err(Error::BufferTooSmall {
            name: "out",
            needed: 3
        })
    );
}

#[test]
fn replay_and_properties() {
    let mut counts = [0; 4];
    for line in include_str!("data/ext_minpoly.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
    {
        let cols: Vec<_> = line.split('\t').collect();
        assert_eq!(cols.len(), 6);
        let row = common::Row {
            function: cols[0].into(),
            case: cols[1].into(),
            args: cols[2]
                .split(';')
                .map(|s| {
                    let (key, value) = s.split_once('=').unwrap();
                    (key.into(), value.into())
                })
                .collect(),
            error: cols[3].into(),
            out: cols[4].into(),
            routes: cols[5].into(),
        };
        let p = row.u32("p");
        let (modulus, a) = (row.list("modulus"), row.list("a"));
        let fp = row.field();
        let f = ExtField::new(fp, &modulus).unwrap();
        let room = cols[2]
            .split(';')
            .find_map(|s| s.strip_prefix("room="))
            .map_or(f.degree() + 4, |s| s.parse().unwrap());
        let mut out = vec![p; room];
        let result = if cols[0] == "ext::min_poly" {
            counts[0] += 1;
            f.min_poly(&a, &mut out).map(|n| {
                assert!(out[n..].iter().all(|&c| c == 0));
                let mut value = vec![0; f.degree()];
                for &c in out[..n].iter().rev() {
                    let mut next = vec![0; f.degree()];
                    f.mul(&value, &a, &mut next).unwrap();
                    next[0] = fp.add(next[0], c);
                    value = next;
                }
                assert!(value.iter().all(|&c| c == 0));
                if is_irreducible(fp, &modulus).unwrap() {
                    assert_eq!(f.degree() % (n - 1), 0);
                    assert!(is_irreducible(fp, &out[..n]).unwrap());
                }
                common::out_list(&out[..n])
            })
        } else {
            assert_eq!(cols[0], "ext::order");
            counts[1] += 1;
            f.order(&a).map(|e| {
                f.pow(&a, e, &mut out).unwrap();
                assert_eq!(out[0], 1);
                assert!(out[1..].iter().all(|&c| c == 0));
                assert_eq!(
                    (u128::from(p).pow(u32::try_from(f.degree()).unwrap()) - 1) % u128::from(e),
                    0
                );
                common::value(e)
            })
        };
        match result {
            Ok(value) => {
                counts[2] += 1;
                assert_eq!(cols[3], "-");
                assert_eq!(value, cols[4], "{} {}", cols[0], cols[1]);
                assert!(cols[5].split(',').count() >= 2);
            }
            Err(e) => {
                counts[3] += 1;
                assert_eq!(common::error_text(&e), cols[3], "{} {}", cols[0], cols[1]);
            }
        }
    }
    assert_eq!(counts, [64, 63, 72, 55]);
}
