//! Manual comparison of prime-field modular exponentiation implementations.

use std::hint::black_box;
use std::time::Instant;

use ricemath_finite_fields_codes::Fp;

fn old_mul(a: u64, b: u64, n: u64) -> u64 {
    (u128::from(a) * u128::from(b) % u128::from(n)) as u64
}

fn old_pow(mut a: u64, mut e: u64, n: u64) -> u64 {
    a %= n;
    let mut out = 1 % n;
    while e != 0 {
        if e & 1 == 1 {
            out = old_mul(out, a, n);
        }
        a = old_mul(a, a, n);
        e >>= 1;
    }
    out
}

fn main() {
    let field = Fp::new(4_294_967_291).unwrap();
    let rounds = 1_000_000_u64;
    let start = Instant::now();
    let mut sink = 0_u32;
    for i in 0..rounds {
        sink ^= field.pow(black_box(3_917_231), black_box(i ^ 0xdead_beef));
    }
    let new_elapsed = start.elapsed();
    let start = Instant::now();
    let mut old_sink = 0_u64;
    for i in 0..rounds {
        old_sink ^= old_pow(
            black_box(3_917_231),
            black_box(i ^ 0xdead_beef),
            4_294_967_291,
        );
    }
    let old_elapsed = start.elapsed();
    println!("new={new_elapsed:?} old={old_elapsed:?} sinks={sink},{old_sink}");
}
