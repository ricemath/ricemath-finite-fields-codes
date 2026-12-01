//! Exact replay and algebraic properties of square-free and distinct-degree factorization.
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::{
    Error, Factor, Fp, poly,
    sqfree::{distinct_degree_factorization, squarefree_factorization},
};

#[test]
fn replay_squarefree() {
    let c = common::replay("sqfree::squarefree_factorization", |r| {
        let mut out = vec![Factor::EMPTY; 70];
        let count = squarefree_factorization(r.field(), &r.list("f"), &mut out)?;
        Ok(common::factors(&out, count))
    });
    assert_eq!((c.rows, c.error_rows), (29, 2));
}

#[test]
fn replay_distinct_degree() {
    let c = common::replay("sqfree::distinct_degree_factorization", |r| {
        let mut out = vec![Factor::EMPTY; 70];
        let count = distinct_degree_factorization(r.field(), &r.list("f"), &mut out)?;
        Ok(common::factors(&out, count))
    });
    assert_eq!((c.rows, c.error_rows), (29, 3));
}

fn multiply(field: Fp, a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = vec![0; a.len() + b.len()];
    let len = poly::mul(field, a, b, &mut out).unwrap();
    out.truncate(len);
    out
}

fn coprime(field: Fp, a: &[u32], b: &[u32]) {
    let mut g = [0; 65];
    assert_eq!(poly::gcd(field, a, b, &mut g).unwrap(), 1);
    assert_eq!(g[0], 1);
}

fn verify_squarefree(field: Fp, f: &[u32]) -> Vec<Factor> {
    let marker = Factor {
        multiplicity: 99,
        len: 1,
        coeffs: [1; 65],
    };
    let mut out = vec![marker; 70];
    let count = squarefree_factorization(field, f, &mut out).unwrap();
    assert!(out[count..].iter().all(|&g| g == Factor::EMPTY));
    let mut rebuilt = vec![*f.last().unwrap()];
    for (i, g) in out[..count].iter().enumerate() {
        assert_eq!(g.poly().last(), Some(&1));
        assert!(g.coeffs[g.len..].iter().all(|&c| c == 0));
        if i > 0 {
            assert!(out[i - 1].multiplicity < g.multiplicity);
        }
        let mut derivative = [0; 65];
        let len = poly::derivative(field, g.poly(), &mut derivative).unwrap();
        coprime(field, g.poly(), &derivative[..len]);
        for other in &out[..i] {
            coprime(field, g.poly(), other.poly());
        }
        for _ in 0..g.multiplicity {
            rebuilt = multiply(field, &rebuilt, g.poly());
        }
    }
    assert_eq!(rebuilt, f);
    out[..count].to_vec()
}

fn seeded(field: Fp, seed: &mut u32, degree: usize) -> Vec<u32> {
    let mut f: Vec<u32> = (0..degree)
        .map(|_| {
            *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (*seed >> 16) % field.modulus()
        })
        .collect();
    f.push(1 + *seed % (field.modulus() - 1));
    f
}

#[test]
fn seeded_squarefree_properties() {
    for p in [2, 3, 7] {
        let field = Fp::new(p).unwrap();
        let mut seed = 17;
        for n in 0..20 {
            let f = seeded(field, &mut seed, 1 + n % 12);
            verify_squarefree(field, &f);
        }
    }
}

#[test]
fn seeded_distinct_degree_properties() {
    for p in [2, 3, 7] {
        let field = Fp::new(p).unwrap();
        let mut seed = 91;
        for n in 0..10 {
            let f = seeded(field, &mut seed, 4 + n);
            let squarefree = verify_squarefree(field, &f);
            let radical = squarefree
                .iter()
                .fold(vec![1], |a, g| multiply(field, &a, g.poly()));
            let marker = Factor {
                multiplicity: 99,
                len: 1,
                coeffs: [1; 65],
            };
            let mut out = vec![marker; 70];
            let count = distinct_degree_factorization(field, &radical, &mut out).unwrap();
            let mut rebuilt = vec![1];
            let mut degrees = 0;
            let mut previous = 0;
            for g in &out[..count] {
                assert!(g.multiplicity > previous);
                previous = g.multiplicity;
                assert_eq!((g.len - 1) % usize::try_from(g.multiplicity).unwrap(), 0);
                assert_eq!(g.poly().last(), Some(&1));
                degrees += g.len - 1;
                rebuilt = multiply(field, &rebuilt, g.poly());
            }
            assert_eq!(degrees, radical.len() - 1);
            assert_eq!(rebuilt, radical);
            assert!(out[count..].iter().all(|&g| g == Factor::EMPTY));
        }
    }
}

#[test]
fn characteristic_roots() {
    let mut f = [0; 65];
    f[0] = 1;
    f[64] = 1;
    let parts = verify_squarefree(Fp::new(2).unwrap(), &f);
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].poly(), &[1, 1]);
    assert_eq!(parts[0].multiplicity, 64);
    let parts = verify_squarefree(Fp::new(3).unwrap(), &[2, 0, 0, 1, 0, 0, 1]);
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].poly(), &[2, 1, 1]);
    assert_eq!(parts[0].multiplicity, 3);
}

#[test]
fn input_checks_and_output_capacity() {
    let field = Fp::new(3).unwrap();
    for function in [squarefree_factorization, distinct_degree_factorization] {
        for f in [&[][..], &[0, 0], &[3, 1], &[1; 66]] {
            assert!(matches!(
                function(field, f, &mut []),
                Err(Error::InvalidInput { name: "f", .. })
            ));
        }
        assert_eq!(
            function(field, &[1, 1], &mut []),
            Err(Error::BufferTooSmall {
                name: "out",
                needed: 1
            })
        );
        assert_eq!(function(field, &[2, 0, 0], &mut []), Ok(0));
        let mut out = [Factor {
            multiplicity: 9,
            ..Factor::EMPTY
        }; 2];
        assert_eq!(function(field, &[2], &mut out), Ok(0));
        assert_eq!(out, [Factor::EMPTY; 2]);
    }
    assert!(matches!(
        distinct_degree_factorization(field, &[1, 2, 1], &mut []),
        Err(Error::InvalidInput { name: "f", .. })
    ));
    assert_eq!(
        squarefree_factorization(field, &[0, 0, 2, 1], &mut [Factor::EMPTY; 1]),
        Err(Error::BufferTooSmall {
            name: "out",
            needed: 2
        })
    );
    assert_eq!(
        distinct_degree_factorization(field, &[0, 1, 0, 1], &mut [Factor::EMPTY; 1]),
        Err(Error::BufferTooSmall {
            name: "out",
            needed: 2
        })
    );
}
