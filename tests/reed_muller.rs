//! Fixture replay and route P properties for the binary Reed-Muller codes.

#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::Error;
use ricemath_finite_fields_codes::reed_muller::{rm_decode, rm_dimension, rm_encode, rm_generator};

#[test]
fn replay_reed_muller() {
    let got = [
        common::replay("reed_muller::rm_dimension", |r| {
            rm_dimension(r.u32("r"), r.u32("m")).map(common::value)
        }),
        common::replay("reed_muller::rm_generator", |r| {
            let mut rows = [0u64; 64];
            let k = rm_generator(r.u32("r"), r.u32("m"), &mut rows)?;
            assert!(
                rows.iter().skip(k).all(|&x| x == 0),
                "rows after k are zero"
            );
            Ok(format!("rows={}", common::list(&rows[..k])))
        }),
        common::replay("reed_muller::rm_encode", |r| {
            rm_encode(r.u32("r"), r.u32("m"), r.u64("message")).map(common::value)
        }),
        common::replay("reed_muller::rm_decode", |r| {
            rm_decode(r.u32("r"), r.u32("m"), r.u64("word")).map(|d| common::decoded(&d))
        }),
    ];
    let got = got.map(|c| (c.rows, c.error_rows));
    assert_eq!(got, [(15, 3), (15, 0), (60, 4), (136, 1)]);
}

fn rows_of(r: u32, m: u32) -> Vec<u64> {
    let mut rows = [0u64; 64];
    let k = rm_generator(r, m, &mut rows).expect("valid code");
    rows[..k].to_vec()
}

#[test]
fn minimum_distance_is_two_to_m_minus_r() {
    for m in 1..=4u32 {
        for r in 0..=m {
            let rows = rows_of(r, m);
            let mut best = u32::MAX;
            for msg in 1u32..(1 << rows.len()) {
                let w = rows
                    .iter()
                    .enumerate()
                    .filter(|(t, _)| (msg >> t) & 1 == 1)
                    .fold(0u64, |a, (_, x)| a ^ x);
                best = best.min(w.count_ones());
            }
            assert_eq!(best, 1 << (m - r), "RM({r},{m})");
        }
    }
}

#[test]
fn dual_of_rm_r_m_is_rm_m_minus_r_minus_1() {
    for m in 1..=4u32 {
        for r in 0..m {
            let a = rows_of(r, m);
            let b = rows_of(m - r - 1, m);
            for x in &a {
                for y in &b {
                    assert_eq!((x & y).count_ones() % 2, 0, "RM({r},{m}) vs dual");
                }
            }
        }
    }
}

#[test]
fn corrects_every_pattern_up_to_radius() {
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    for (r, m) in [(1u32, 4u32), (2, 5)] {
        let k = rm_dimension(r, m).expect("valid");
        let n = 1u32 << m;
        let radius = (1usize << (m - r - 1)) - 1;
        for _ in 0..3 {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let message = (seed >> 20) & ((1u64 << k) - 1);
            let cw = rm_encode(r, m, message).expect("valid");
            let mut patterns = vec![0u64];
            for _ in 0..radius {
                let mut next = Vec::new();
                for &p in &patterns {
                    let top = if p == 0 { 0 } else { 64 - p.leading_zeros() };
                    for j in top..n {
                        next.push(p | (1u64 << j));
                    }
                }
                for &p in &next {
                    let d = rm_decode(r, m, cw ^ p).expect("correctable");
                    assert_eq!((d.codeword, d.message), (cw, message), "RM({r},{m}) {p:#x}");
                }
                patterns.extend(next);
                patterns.sort_unstable();
                patterns.dedup();
            }
            assert_eq!(rm_decode(r, m, cw).map(|d| d.errors), Ok(0));
        }
    }
}

#[test]
fn dimension_is_binomial_sum() {
    for m in 1..=6u32 {
        for r in 0..=m {
            let mut sum = 0u64;
            let mut c = 1u64;
            for i in 0..=r {
                sum += c;
                c = c * u64::from(m - i) / u64::from(i + 1);
            }
            assert_eq!(rm_dimension(r, m), Ok(u32::try_from(sum).expect("small")));
        }
    }
}

#[test]
fn input_checks_m_then_r() {
    let name = |e: Result<u32, Error>| match e {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("unexpected {other:?}"),
    };
    assert_eq!(name(rm_dimension(9, 0)), "m");
    assert_eq!(name(rm_dimension(0, 7)), "m");
    assert_eq!(name(rm_dimension(3, 2)), "r");
    let mut small = [0u64; 2];
    assert!(matches!(
        rm_generator(1, 3, &mut small),
        Err(Error::BufferTooSmall { name: "rows", .. })
    ));
    assert!(matches!(
        rm_encode(0, 2, 2),
        Err(Error::InvalidInput {
            name: "message",
            ..
        })
    ));
    assert!(matches!(
        rm_decode(0, 2, 16),
        Err(Error::InvalidInput { name: "word", .. })
    ));
}
