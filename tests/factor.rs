//! Exact replay and independent algebraic checks of complete and equal-degree factoring.
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::{
    Error, Factor, Fp,
    factor::{equal_degree_factorization, factor},
    poly,
};

fn assert_replay_coverage(counts: common::Replay, values: usize, errors: usize) {
    // Fixture density can grow; preserve minimum coverage of both kinds of row.
    assert!(counts.rows >= values, "too few value rows: {counts:?}");
    assert!(
        counts.error_rows >= errors,
        "too few error rows: {counts:?}"
    );
}

#[test]
fn replay_coverage_accepts_denser_fixtures() {
    // Given the reported dense totals, when coverage is checked, then extra rows pass.
    for (rows, error_rows, values, errors) in [(44, 5, 8, 5), (218, 2, 29, 2)] {
        assert_replay_coverage(common::Replay { rows, error_rows }, values, errors);
        assert_replay_coverage(
            common::Replay {
                rows,
                error_rows: error_rows + 1,
            },
            values,
            errors,
        );
    }
}

#[test]
fn replay_coverage_rejects_missing_rows() {
    // Given fewer rows than the baseline, when coverage is checked, then it fails.
    for (values, errors) in [(8, 5), (29, 2)] {
        for counts in [
            common::Replay {
                rows: values - 1,
                error_rows: errors,
            },
            common::Replay {
                rows: values,
                error_rows: errors - 1,
            },
        ] {
            assert!(
                std::panic::catch_unwind(|| assert_replay_coverage(counts, values, errors))
                    .is_err()
            );
        }
    }
}

#[test]
fn replay_equal_degree() {
    let c = common::replay("factor::equal_degree_factorization", |r| {
        let mut out = vec![Factor::EMPTY; 70];
        let count = equal_degree_factorization(r.field(), &r.list("f"), r.usize("d"), &mut out)?;
        Ok(common::factors(&out, count))
    });
    assert_replay_coverage(c, 8, 5);
}

#[test]
fn replay_factor() {
    let c = common::replay("factor::factor", |r| {
        let mut out = vec![Factor::EMPTY; 70];
        let count = factor(r.field(), &r.list("f"), &mut out)?;
        Ok(common::factors(&out, count))
    });
    assert_replay_coverage(c, 29, 2);
}

fn multiply(field: Fp, a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = vec![0; a.len() + b.len()];
    let len = poly::mul(field, a, b, &mut out).unwrap();
    out.truncate(len);
    out
}

fn trial_irreducible(field: Fp, f: &[u32]) {
    for d in 1..=(f.len() - 1) / 2 {
        let mut divisor = vec![0; d + 1];
        divisor[d] = 1;
        loop {
            let mut q = [0; 65];
            let mut r = [0; 65];
            let (_, len) = poly::div_rem(field, f, &divisor, &mut q, &mut r).unwrap();
            assert_ne!(len, 0, "divisor {divisor:?} of {f:?}");
            let mut i = 0;
            while i < d && divisor[i] == field.modulus() - 1 {
                divisor[i] = 0;
                i += 1;
            }
            if i == d {
                break;
            }
            divisor[i] += 1;
        }
    }
}

fn verify(field: Fp, f: &[u32], trial: bool) -> Vec<Factor> {
    let mut out = vec![
        Factor {
            multiplicity: 99,
            ..Factor::EMPTY
        };
        70
    ];
    let count = factor(field, f, &mut out).unwrap();
    assert!(out[count..].iter().all(|&g| g == Factor::EMPTY));
    let mut rebuilt = vec![*f.last().unwrap()];
    for g in &out[..count] {
        assert_eq!(g.poly().last(), Some(&1));
        assert!(g.coeffs[g.len..].iter().all(|&c| c == 0));
        assert!(g.multiplicity > 0);
        if trial {
            trial_irreducible(field, g.poly());
        }
        for _ in 0..g.multiplicity {
            rebuilt = multiply(field, &rebuilt, g.poly());
        }
    }
    assert_eq!(rebuilt, f);
    for pair in out[..count].windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        assert!(
            a.len < b.len
                || (a.len == b.len && a.poly().iter().rev().cmp(b.poly().iter().rev()).is_lt())
        );
    }
    out[..count].to_vec()
}

#[test]
fn seeded_reconstruction_and_trial_division() {
    for p in [2, 5, 65521] {
        let field = Fp::new(p).unwrap();
        let mut seed = 17_u32;
        for n in 0..20 {
            let degree = 1 + n % 8;
            let mut f = vec![1];
            let mut coefficients = Vec::new();
            for _ in 0..degree {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let c = seed % p;
                coefficients.push(c);
                f = multiply(field, &f, &[c, 1]);
            }
            if p != 65521 {
                coefficients.push(1);
                f = coefficients;
            }
            let lead = 1 + seed % (p - 1);
            for c in &mut f {
                *c = field.mul(*c, lead);
            }
            verify(field, &f, true);
        }
    }
}

#[test]
fn multiplication_order_and_equal_degree() {
    let field = Fp::new(5).unwrap();
    let pieces = [[0, 1], [1, 1], [2, 1], [3, 1]];
    let a = pieces.iter().fold(vec![1], |f, g| multiply(field, &f, g));
    let b = pieces
        .iter()
        .rev()
        .fold(vec![1], |f, g| multiply(field, &f, g));
    assert_eq!(verify(field, &a, true), verify(field, &b, true));
    let mut out = vec![Factor::EMPTY; 70];
    let count = equal_degree_factorization(field, &a, 1, &mut out).unwrap();
    assert_eq!(&out[..count], verify(field, &a, true));
    assert!(out[count..].iter().all(|&g| g == Factor::EMPTY));
}

#[test]
fn structured_degree_64() {
    let mut f = [0; 65];
    f[0] = 1;
    f[1] = 1;
    f[64] = 1;
    verify(Fp::new(2).unwrap(), &f, true);
}

#[test]
fn odd_characteristic_without_forming_prime_power() {
    let p = 2_147_483_647;
    let field = Fp::new(p).unwrap();
    assert!(u64::from(p).checked_pow(3).is_none());
    // A cubic is irreducible exactly when it has no root. For p = 1 mod 3,
    // x^3 - a has no root when a is a noncube in the multiplicative group.
    let pieces: Vec<_> = (2..p)
        .filter(|&a| field.pow(a, u64::from((p - 1) / 3)) != 1)
        .take(2)
        .map(|a| [field.neg(a), 0, 0, 1])
        .collect();
    let f = multiply(field, &pieces[0], &pieces[1]);
    let mut out = [Factor::EMPTY; 3];
    let count = equal_degree_factorization(field, &f, 3, &mut out).unwrap();
    assert_eq!(count, 2);
    assert!(
        pieces
            .iter()
            .all(|g| out[..count].iter().any(|h| h.poly() == g))
    );
    assert!(out[..count].iter().all(|g| g.multiplicity == 1));
    assert_eq!(&out[..count], verify(field, &f, false));
    assert!(out[count..].iter().all(|&g| g == Factor::EMPTY));
}

#[test]
fn input_checks_and_capacity() {
    let field = Fp::new(2).unwrap();
    for f in [&[][..], &[0], &[2, 1], &[1; 66]] {
        assert!(matches!(
            factor(field, f, &mut []),
            Err(Error::InvalidInput { name: "f", .. })
        ));
    }
    for (f, d, name) in [
        (&[0][..], 0, "f"),
        (&[1], 0, "f"),
        (&[1, 1, 1], 0, "d"),
        (&[1, 0, 0, 1], 2, "d"),
        (&[1, 1], 2, "d"),
        (&[1, 0, 1], 1, "f"),
        (&[0, 1, 1, 1], 1, "f"),
    ] {
        assert!(matches!(equal_degree_factorization(field, f, d, &mut []),
            Err(Error::InvalidInput { name: got, .. }) if got == name));
    }
    for result in [
        factor(field, &[0, 1, 1], &mut []),
        equal_degree_factorization(field, &[0, 1, 1], 1, &mut []),
    ] {
        assert_eq!(
            result,
            Err(Error::BufferTooSmall {
                name: "out",
                needed: 2
            })
        );
    }
    let mut out = [Factor {
        multiplicity: 99,
        ..Factor::EMPTY
    }; 2];
    assert_eq!(factor(field, &[1, 0], &mut out), Ok(0));
    assert_eq!(out, [Factor::EMPTY; 2]);
}
