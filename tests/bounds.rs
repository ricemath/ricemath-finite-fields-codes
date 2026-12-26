//! Exact fixture replay and mathematical properties for code bounds.

#[cfg(test)]
mod common;

use common::{replay, value};
use ricemath_finite_fields_codes::Error;
use ricemath_finite_fields_codes::bounds::{
    gilbert_varshamov_bound, griesmer_length, hamming_bound, plotkin_bound, singleton_bound,
    sphere_volume,
};

#[test]
fn replay_bounds() {
    let got = [
        replay("bounds::sphere_volume", |r| {
            sphere_volume(r.u32("q"), r.u32("n"), r.u32("r")).map(value)
        }),
        replay("bounds::singleton_bound", |r| {
            singleton_bound(r.u32("q"), r.u32("n"), r.u32("d")).map(value)
        }),
        replay("bounds::hamming_bound", |r| {
            hamming_bound(r.u32("q"), r.u32("n"), r.u32("d")).map(value)
        }),
        replay("bounds::gilbert_varshamov_bound", |r| {
            gilbert_varshamov_bound(r.u32("q"), r.u32("n"), r.u32("d")).map(value)
        }),
        replay("bounds::plotkin_bound", |r| {
            plotkin_bound(r.u32("n"), r.u32("d")).map(value)
        }),
        replay("bounds::griesmer_length", |r| {
            griesmer_length(r.u32("q"), r.u32("k"), r.u64("d")).map(value)
        }),
    ];
    let got = got.map(|c| (c.rows, c.error_rows));
    assert_eq!(got, [(6, 4), (36, 12), (30, 18), (30, 18), (14, 5), (7, 4)]);
}

#[test]
fn perfect_codes_meet_hamming_bound() {
    for r in 2..=5_u32 {
        let n = (1_u32 << r) - 1;
        assert_eq!(hamming_bound(2, n, 3).unwrap(), 1_u128 << (n - r));
    }
    assert_eq!(hamming_bound(2, 23, 7).unwrap(), 1 << 12);
    assert_eq!(hamming_bound(3, 11, 5).unwrap(), 3_u128.pow(6));
}

// Direct binomial definition for the small grid; no bound API supplies expectations.
fn sphere_definition(q: u32, n: u32, radius: u32) -> u128 {
    fn factorial(n: u32) -> u128 {
        (1..=n).map(u128::from).product()
    }

    // n <= 20, so even the unreduced factorial products fit in u128.
    (0..=radius)
        .map(|i| {
            let choose = factorial(n) / (factorial(i) * factorial(n - i));
            choose * u128::from(q - 1).pow(i)
        })
        .sum()
}

#[test]
fn bounds_order_on_small_grid() {
    // Given the small grid, when bounds run, then each matches its exact definition.
    // Bounds need not be ordered: each one is checked unconditionally.
    for q in [2, 3, 4] {
        for n in 1..=20 {
            for d in 1..=n {
                let words = u128::from(q).pow(n);
                let packing_volume = sphere_definition(q, n, (d - 1) / 2);
                let covering_volume = sphere_definition(q, n, d - 1);
                assert_eq!(
                    sphere_volume(q, n, (d - 1) / 2).unwrap(),
                    packing_volume,
                    "Packing volume: q={q}, n={n}, d={d}"
                );
                assert_eq!(
                    sphere_volume(q, n, d - 1).unwrap(),
                    covering_volume,
                    "Covering volume: q={q}, n={n}, d={d}"
                );
                assert_eq!(
                    gilbert_varshamov_bound(q, n, d).unwrap(),
                    words.div_ceil(covering_volume),
                    "Gilbert-Varshamov: q={q}, n={n}, d={d}"
                );
                assert_eq!(
                    hamming_bound(q, n, d).unwrap(),
                    words / packing_volume,
                    "Hamming: q={q}, n={n}, d={d}"
                );
                assert_eq!(
                    singleton_bound(q, n, d).unwrap(),
                    u128::from(q).pow(n - d + 1),
                    "Singleton: q={q}, n={n}, d={d}"
                );
            }
        }
    }
}

#[test]
fn griesmer_simplex_and_full_spheres() {
    for k in 1..=10_u32 {
        let n = (1_u32 << k) - 1;
        let d = 1_u64 << (k - 1);
        assert_eq!(griesmer_length(2, k, d).unwrap(), u64::from(n));
    }
    for (q, n) in [(2, 127), (3, 80), (4, 60)] {
        assert_eq!(sphere_volume(q, n, n).unwrap(), u128::from(q).pow(n));
    }
}

#[test]
fn input_checks_and_overflow_edges() {
    assert!(matches!(
        sphere_volume(1, 1, 0),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert!(matches!(
        sphere_volume(2, 1, 2),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        singleton_bound(2, 0, 1),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        hamming_bound(2, 5, 6),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    assert_eq!(
        singleton_bound(2, 128, 1),
        Err(Error::Overflow { reason: "bound" })
    );
    assert_eq!(
        sphere_volume(2, 128, 128),
        Err(Error::Overflow {
            reason: "sphere volume"
        })
    );
}

#[test]
fn griesmer_length_is_fast_for_a_large_k() {
    let start = std::time::Instant::now();
    assert_eq!(griesmer_length(2, 2_147_483_647, 1).unwrap(), 2_147_483_647);
    assert!(start.elapsed() < core::time::Duration::from_secs(1));
}

#[test]
fn griesmer_length_matches_the_term_sum_on_a_grid() {
    for q in 2_u32..=5 {
        for k in 1_u32..=40 {
            for d in 1_u64..=200 {
                let mut expected = 0_u64;
                let mut power = 1_u64;
                for _ in 0..k {
                    expected += d.div_ceil(power);
                    power = power.saturating_mul(u64::from(q));
                }
                assert_eq!(
                    griesmer_length(q, k, d).unwrap(),
                    expected,
                    "q={q} k={k} d={d}"
                );
            }
        }
    }
}
