//! The replay helper rejects wrong results: each `should_panic` test gives the helper a broken
//! function and expects the panic with the list of failed rows.

#[cfg(test)]
mod common;

use common::{replay, value};
use ricemath_finite_fields_codes::{Error, poly};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_one() {
    replay("field::mul", |r| {
        Ok(value(r.field().mul(r.u32("a"), r.u32("b")) ^ 1))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    replay("field::inv", |r| {
        Ok(value(r.field().inv(r.u32("a")).unwrap_or(0)))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    replay("poly::div_rem", |r| {
        let (mut q, mut rr) = ([0_u32; 200], [0_u32; 200]);
        poly::div_rem(r.field(), &r.list("a"), &r.list("b"), &mut q, &mut rr)
            .map_err(|_| Error::InvalidInput {
                name: "a",
                reason: "test",
            })
            .map(|_| String::new())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_untrimmed_output() {
    replay("poly::add", |r| {
        let mut out = [0_u32; 200];
        let len = poly::add(r.field(), &r.list("a"), &r.list("b"), &mut out)?;
        Ok(common::out_list(&out[..=len]))
    });
}

#[test]
fn replay_accepts_the_seed_functions() {
    let c = replay("field::neg", |r| Ok(value(r.field().neg(r.u32("a")))));
    assert_eq!((c.rows, c.error_rows), (54, 0));
}
