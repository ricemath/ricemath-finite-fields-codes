//! Exact replay and independent properties of weight enumerators.
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::weights::{krawtchouk, macwilliams, weight_distribution};
use ricemath_finite_fields_codes::{Error, Fp};

#[test]
fn replay_weights() {
    let c = common::replay("weights::weight_distribution", |r| {
        let mut out = [99; 70];
        weight_distribution(
            r.field(),
            r.usize("n"),
            r.usize("k"),
            &r.list("generator"),
            &mut out,
        )?;
        assert!(out.iter().skip(r.usize("n") + 1).all(|&v| v == 0));
        Ok(common::out_list(&out[..=r.usize("n")]))
    });
    assert_eq!((c.rows, c.error_rows), (8, 7));
    let c = common::replay("weights::krawtchouk", |r| {
        krawtchouk(r.u32("q"), r.u32("n"), r.u32("j"), r.u32("x")).map(common::value)
    });
    assert_eq!((c.rows, c.error_rows), (6, 8));
    let c = common::replay("weights::macwilliams", |r| {
        let mut out = [99; 70];
        macwilliams(
            r.u32("q"),
            r.usize("n"),
            r.u32("k"),
            &r.list64("a"),
            &mut out,
        )?;
        assert!(out.iter().skip(r.usize("n") + 1).all(|&v| v == 0));
        Ok(common::out_list(&out[..=r.usize("n")]))
    });
    assert_eq!((c.rows, c.error_rows), (7, 7));
}

#[test]
fn message_counts_and_dual_involution() {
    for r in common::rows("weights::weight_distribution")
        .iter()
        .filter(|r| r.error == "-")
    {
        let (n, k, p) = (r.usize("n"), r.u32("k"), r.u32("p"));
        let mut a = vec![0; n + 1];
        weight_distribution(r.field(), n, r.usize("k"), &r.list("generator"), &mut a).unwrap();
        assert_eq!(a.iter().sum::<u64>(), u64::from(p).pow(k));
        if [7, 24, 11].contains(&n) {
            let mut dual = vec![0; n + 1];
            let mut back = vec![0; n + 1];
            macwilliams(p, n, k, &a, &mut dual).unwrap();
            macwilliams(p, n, u32::try_from(n).unwrap() - k, &dual, &mut back).unwrap();
            assert_eq!(back, a);
        }
        if n == 24 {
            assert_eq!((a[8], a[12]), (759, 2576));
        }
    }
}

fn choose(n: u32, k: u32) -> i128 {
    (0..k).fold(1, |v, i| v * i128::from(n - i) / i128::from(i + 1))
}

#[test]
fn krawtchouk_orthogonality() {
    for q in [2, 3] {
        for n in 0..=8 {
            for i in 0..=n {
                for j in 0..=n {
                    let sum: i128 = (0..=n)
                        .map(|x| {
                            choose(n, x)
                                * i128::from(q - 1).pow(x)
                                * krawtchouk(q, n, i, x).unwrap()
                                * krawtchouk(q, n, j, x).unwrap()
                        })
                        .sum();
                    let expected = if i == j {
                        i128::from(q).pow(n) * i128::from(q - 1).pow(i) * choose(n, i)
                    } else {
                        0
                    };
                    assert_eq!(sum, expected, "q={q}, n={n}, i={i}, j={j}");
                }
            }
        }
    }
}

#[test]
fn weight_distribution_input_checks() {
    let f = Fp::new(2).unwrap();
    let mut out = [99; 70];
    for (n, k, g, name) in [
        (0, 0, &[][..], "n"),
        (1, 0, &[][..], "k"),
        (1, 1, &[2][..], "generator"),
    ] {
        assert!(
            matches!(weight_distribution(f, n, k, g, &mut []), Err(Error::InvalidInput { name: actual, .. }) if actual == name)
        );
    }
    assert!(matches!(
        weight_distribution(f, 1, 1, &[1], &mut []),
        Err(Error::BufferTooSmall {
            name: "out",
            needed: 2
        })
    ));
    weight_distribution(f, 2, 2, &[1, 0, 1, 0], &mut out).unwrap();
    assert_eq!(&out[..3], &[2, 2, 0]); // Dependent rows retain message multiplicity.
}

#[test]
fn krawtchouk_input_checks() {
    for (q, n, j, x, name) in [
        (1, 65, 66, 66, "q"),
        (2, 65, 66, 66, "n"),
        (2, 1, 2, 2, "j"),
        (2, 1, 1, 2, "x"),
    ] {
        assert!(
            matches!(krawtchouk(q, n, j, x), Err(Error::InvalidInput { name: actual, .. }) if actual == name)
        );
    }
    assert!(matches!(
        krawtchouk(u32::MAX, 64, 64, 0),
        Err(Error::Overflow { .. })
    ));
}

#[test]
fn macwilliams_input_checks_and_overflow() {
    let mut out = [99; 70];
    for (q, n, k, a, name) in [
        (1, 65, 0, &[][..], "q"),
        (2, 65, 0, &[][..], "n"),
        (2, 1, 128, &[1, 1][..], "a"),
    ] {
        assert!(
            matches!(macwilliams(q, n, k, a, &mut []), Err(Error::InvalidInput { name: actual, .. }) if actual == name)
        );
    }
    assert!(matches!(
        macwilliams(2, 1, 0, &[1, 0], &mut []),
        Err(Error::BufferTooSmall {
            name: "out",
            needed: 2
        })
    ));
    for (k, a) in [(1, &[0, 1, 1][..]), (2, &[1, 3, 0][..])] {
        assert!(matches!(
            macwilliams(2, 2, k, a, &mut out),
            Err(Error::InvalidInput { name: "a", .. })
        ));
    }
    macwilliams(4, 0, 0, &[1], &mut out).unwrap();
    assert_eq!(out[0], 1);
    assert!(out[1..].iter().all(|&v| v == 0));
    let mut a = [0; 65];
    a[0] = 1;
    assert!(matches!(macwilliams(2, 64, 0, &a, &mut out), Ok(())));
    assert!(matches!(
        macwilliams(3, 64, 0, &[1; 65], &mut out),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    a[1] = 0;
    assert!(matches!(
        macwilliams(3, 64, 0, &a, &mut out),
        Err(Error::Overflow { .. })
    ));
}

#[test]
fn hamming_dual_involution() {
    let generator = [
        1, 0, 0, 0, 1, 1, 0, 0, 1, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 1, 1, 0, 0, 0, 1, 1, 1, 1,
    ];
    let (mut a, mut dual, mut back) = ([0; 8], [0; 8], [0; 8]);
    weight_distribution(Fp::new(2).unwrap(), 7, 4, &generator, &mut a).unwrap();
    assert!(a[1..3].iter().all(|&v| v == 0));
    macwilliams(2, 7, 4, &a, &mut dual).unwrap();
    macwilliams(2, 7, 3, &dual, &mut back).unwrap();
    assert_eq!(a, back);
}
