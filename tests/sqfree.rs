//! Exact replay and algebraic properties of square-free and distinct-degree factorization.
#[cfg(test)]
mod common;

use ricemath_finite_fields_codes::{Error, Factor, Fp, poly, sqfree::{squarefree_factorization, distinct_degree_factorization}};

#[test]
fn replay_squarefree() {
    let c = common::replay("sqfree::squarefree_factorization", |r| {
        let mut out = [Factor::EMPTY; 70];
        let count = squarefree_factorization(r.field(), &r.list("f"), &mut out)?;
        Ok(common::factors(&out, count))
    });
    assert_eq!((c.rows, c.error_rows), (29, 2));
}

#[test]
fn replay_distinct_degree() {
    let c = common::replay("sqfree::distinct_degree_factorization", |r| {
        let mut out = [Factor::EMPTY; 70];
        let count = distinct_degree_factorization(r.field(), &r.list("f"), &mut out)?;
        Ok(common::factors(&out, count))
    });
    assert_eq!((c.rows, c.error_rows), (29, 3));
}
