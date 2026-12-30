//! Edge inputs: 0, 1, the smallest and the largest numbers of each whole-number type, in each argument of
//! each plain function, alone and in two arguments at the same time, and wrong lengths. The result is a value
//! or an error, never a panic. The crate has no float type, so NaN and infinity do not exist here.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_finite_fields_codes::bch::{cyclic_encode, qr_generators};
use ricemath_finite_fields_codes::irreducible::{count_irreducible, count_primitive};
use ricemath_finite_fields_codes::ntt::{convolve_cyclic_mod, convolve_mod, intt, ntt, ntt_root};
use ricemath_finite_fields_codes::poly::{
    add as poly_add, degree as poly_degree, derivative as poly_derivative, div_rem as poly_div_rem,
    eval as poly_eval, gcd as poly_gcd, monic as poly_monic, mul as poly_mul,
    mul_mod as poly_mul_mod, pow_mod as poly_pow_mod, rem as poly_rem, scale as poly_scale,
    sub as poly_sub,
};
use ricemath_finite_fields_codes::reed_muller::{rm1_decode_ml, rm1_decode_soft};
use ricemath_finite_fields_codes::rs_decode::rs_decode_erasures;
use ricemath_finite_fields_codes::rs_gf2m::{
    Gf2m, rs2m_decode, rs2m_decode_bytes, rs2m_encode, rs2m_encode_bytes, rs2m_generator,
    rs2m_syndromes, rs2m_syndromes_bytes,
};
use ricemath_finite_fields_codes::*;
use std::panic::catch_unwind;

// not here: error_kind: takes an error of the C library, no whole-number argument
// not here: error_kind_name: takes an error kind of the C library, a text comes back
// not here: version: has no argument

/// 0, 1, small values, the largest values of u16, i32, u32 and u64, and a value just above u32.
const SPECIAL: [u64; 13] = [
    0,
    1,
    2,
    3,
    7,
    64,
    65,
    65_535,
    2_147_483_647,
    4_294_967_295,
    4_294_967_296,
    u64::MAX - 1,
    u64::MAX,
];

/// The value in a `u32` argument; a larger value gives the largest `u32`.
fn u(x: u64) -> u32 {
    u32::try_from(x).unwrap_or(u32::MAX)
}

fn z(x: u64) -> usize {
    usize::try_from(x).unwrap_or(usize::MAX)
}

fn h(x: u64) -> u16 {
    u16::try_from(x).unwrap_or(u16::MAX)
}

fn fp(p: u64) -> Result<Fp, Error> {
    Fp::new(u(p))
}

/// Runs the call; a panic gives the name of the function and the arguments.
fn run<R: Debug>(name: &str, a: &[u64], call: impl FnOnce() -> Result<R, Error>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    assert!(result.is_ok(), "panic in {name}{a:?}");
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug>(
    name: &str,
    good: [u64; N],
    call: impl Fn([u64; N]) -> Result<R, Error>,
) {
    assert!(
        call(good).is_ok(),
        "{name}: the good input fails: {:?}",
        call(good).err()
    );
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn fields_and_polynomials() {
    sweeps! {
        // name(argument = good value, ...) => call;
        is_prime(n = 97) => Ok::<_, Error>(is_prime(u(n)));
        field_new(p = 97) => fp(p).map(Fp::modulus);
        field_ops(p = 97, a = 88, b = 71) => {
            let f = fp(p)?;
            let (a, b) = (u(a), u(b));
            f.div(a, b)?;
            Ok((f.reduce(u64::from(a) * u64::from(b)), f.add(a, b), f.sub(a, b), f.neg(a), f.mul(a, b), f.inv(a)?))
        };
        field_pow(p = 97, a = 5, e = 123_456) => fp(p).map(|f| (f.pow(u(a), e), f.order(u(a)), f.primitive_root()));
        poly_degree(a = 1, b = 0) => Ok::<_, Error>(poly_degree(&[u(a), u(b)]));
        poly_add(p = 101, a = 17, b = 90) => {
            let mut out = [0; 5];
            poly_add(fp(p)?, &[u(a), 99], &[u(b), 8, 4], &mut out).map(|n| (n, out))
        };
        poly_sub(p = 101, a = 17, b = 90) => {
            let mut out = [0; 5];
            poly_sub(fp(p)?, &[u(a), 99], &[u(b), 8, 4], &mut out).map(|n| (n, out))
        };
        poly_scale(p = 101, a = 17, c = 37) => {
            let mut out = [0; 5];
            poly_scale(fp(p)?, &[u(a), 99], u(c), &mut out).map(|n| (n, out))
        };
        poly_mul(p = 101, a = 17, b = 90) => {
            let mut out = [0; 8];
            poly_mul(fp(p)?, &[u(a), 99], &[u(b), 8, 4], &mut out).map(|n| (n, out))
        };
        poly_rem(p = 101, a = 17, b = 9) => {
            let mut out = [0; 8];
            poly_rem(fp(p)?, &[u(a), 99, 4], &[u(b), 8, 7], &mut out).map(|n| (n, out))
        };
        poly_monic(p = 101, a = 17, b = 99) => {
            let mut out = [0; 8];
            poly_monic(fp(p)?, &[u(a), u(b), 4], &mut out).map(|n| (n, out))
        };
        poly_gcd(p = 101, a = 90, b = 1) => {
            let mut out = [0; 8];
            poly_gcd(fp(p)?, &[u(a), 98, 44, 7], &[u(b), 3, 3, 1], &mut out).map(|n| (n, out))
        };
        poly_derivative(p = 101, a = 17, b = 99) => {
            let mut out = [0; 8];
            poly_derivative(fp(p)?, &[u(a), u(b), 4, 61], &mut out).map(|n| (n, out))
        };
        poly_eval(p = 101, a = 17, x = 53) => poly_eval(fp(p)?, &[u(a), 99, 4, 61], u(x));
        poly_div_rem(p = 101, a = 17, b = 9) => {
            let (mut q, mut r) = ([0; 8], [0; 8]);
            poly_div_rem(fp(p)?, &[u(a), 99, 4, 61], &[u(b), 8, 7], &mut q, &mut r).map(|n| (n, q, r))
        };
        poly_mul_mod(p = 101, a = 17, m = 3) => {
            let mut out = [0; 8];
            poly_mul_mod(fp(p)?, &[u(a), 99], &[90, 8, 7], &[u(m), 1, 0, 1], &mut out).map(|n| (n, out))
        };
        poly_pow_mod(p = 101, a = 17, e = 1_000_003, m = 3) => {
            let mut out = [0; 8];
            poly_pow_mod(fp(p)?, &[u(a), 99], e, &[u(m), 1, 0, 1], &mut out).map(|n| (n, out))
        };
    }
}

#[test]
fn extension_fields() {
    sweeps! {
        ext_new(p = 3, c = 2, d = 2) => fp(p).and_then(|f| ExtField::new(f, &[u(c), u(d), 0, 1])).map(|_| ());
        ext_ops(a = 1, b = 2, e = 987_654) => {
            let ext = ExtField::new(Fp::new(3)?, &[2, 2, 0, 1])?;
            let (x, y) = ([u(a), u(b), 2], [2, 2, u(a)]);
            let mut out = [0; 3];
            ext.add(&x, &y, &mut out)?;
            ext.sub(&x, &y, &mut out)?;
            ext.mul(&x, &y, &mut out)?;
            ext.pow(&x, e, &mut out)?;
            ext.frobenius(&x, &mut out)?;
            let mut min = [0; 4];
            Ok((ext.trace(&x)?, ext.norm(&x)?, ext.order(&x)?, ext.min_poly(&x, &mut min)?))
        };
        ext_inv(a = 1, b = 2) => {
            let ext = ExtField::new(Fp::new(3)?, &[2, 2, 0, 1])?;
            let mut out = [0; 3];
            ext.inv(&[u(a), u(b), 2], &mut out)
        };
    }
}

#[test]
fn reed_solomon_and_factoring() {
    sweeps! {
        rs_generator(p = 7, n = 6, k = 4, alpha = 3) => {
            let mut out = [0; 8];
            rs_generator(fp(p)?, z(n), z(k), u(alpha), &mut out)
        };
        rs_encode(p = 7, n = 6, k = 4, alpha = 3, m = 5) => {
            let mut out = [0; 6];
            rs_encode(fp(p)?, z(n), z(k), u(alpha), &[u(m), 1, 6, 2], &mut out)
        };
        rs_syndromes(p = 7, n = 6, k = 4, alpha = 3, w = 1) => {
            let mut out = [0; 2];
            rs_syndromes(fp(p)?, z(n), z(k), u(alpha), &[u(w), 5, 5, 1, 6, 2], &mut out)
        };
        rs_decode(p = 7, n = 6, k = 4, alpha = 3, w = 5) => {
            let mut out = [0; 6];
            rs_decode(fp(p)?, z(n), z(k), u(alpha), &[u(w), 5, 5, 1, 6, 2], &mut out)
        };
        rs_decode_erasures(p = 7, n = 6, k = 4, alpha = 3, w = 5, e = 0) => {
            let mut out = [0; 6];
            rs_decode_erasures(fp(p)?, z(n), z(k), u(alpha), &[u(w), 5, 5, 1, 6, 2], &[z(e)], &mut out)
        };
        squarefree_factorization(p = 13, a = 4, b = 8) => {
            let mut out = [Factor::EMPTY; 4];
            squarefree_factorization(fp(p)?, &[u(a), u(b), 5, 8, 1], &mut out)
        };
        distinct_degree_factorization(p = 13, a = 5, b = 3) => {
            let mut out = [Factor::EMPTY; 4];
            distinct_degree_factorization(fp(p)?, &[u(a), u(b), 0, 1, 8, 1], &mut out)
        };
        equal_degree_factorization(p = 13, a = 11, d = 1) => {
            let mut out = [Factor::EMPTY; 4];
            equal_degree_factorization(fp(p)?, &[u(a), 0, 1, 0, 0, 0], z(d), &mut out).or(Ok(0))
        };
        factor(p = 13, a = 12, b = 4) => {
            let mut out = [Factor::EMPTY; 6];
            factor(fp(p)?, &[u(a), u(b), 5, 9, 11, 1], &mut out)
        };
        weight_distribution(p = 2, n = 3, k = 1, g = 1) => {
            let mut out = [0; 4];
            weight_distribution(fp(p)?, z(n), z(k), &[u(g), 1, 1], &mut out)
        };
        krawtchouk(q = 3, n = 11, j = 4, x = 5) => krawtchouk(u(q), u(n), u(j), u(x));
        macwilliams(q = 2, n = 3, k = 1, a = 1) => {
            let mut out = [0; 4];
            macwilliams(u(q), z(n), u(k), &[a, 0, 0, 1], &mut out)
        };
    }
}

#[test]
fn binary_codes() {
    sweeps! {
        bch_generator(m = 4, prim = 19, t = 2) => bch_generator(u(m), u(prim), u(t));
        bch_dimension(m = 4, prim = 19, t = 2) => bch_dimension(u(m), u(prim), u(t));
        bch_encode(m = 4, prim = 19, t = 2, msg = 89) => bch_encode(u(m), u(prim), u(t), msg);
        bch_syndromes(m = 4, prim = 19, t = 2, w = 5_820) => {
            let mut out = [0; 4];
            bch_syndromes(u(m), u(prim), u(t), w, &mut out)
        };
        bch_decode(m = 4, prim = 19, t = 2, w = 5_820) => bch_decode(u(m), u(prim), u(t), w).map(|d| d.errors).or(Ok(0));
        qr_generators(n = 23) => qr_generators(u(n));
        cyclic_encode(n = 7, g = 11, msg = 13) => cyclic_encode(u(n), g, msg);
        hamming_encode(r = 4, msg = 1_479) => hamming_encode(u(r), msg);
        hamming_syndrome(r = 4, w = 23_757) => hamming_syndrome(u(r), w);
        hamming_decode(r = 4, w = 23_757) => hamming_decode(u(r), w).map(|d| d.errors);
        extended_hamming_encode(r = 4, msg = 1_479) => extended_hamming_encode(u(r), msg);
        extended_hamming_decode(r = 4, w = 23_758) => extended_hamming_decode(u(r), w).map(|d| d.errors);
        rm_dimension(r = 2, m = 5) => rm_dimension(u(r), u(m));
        rm_generator(r = 2, m = 4) => {
            let mut out = [0; 16];
            rm_generator(u(r), u(m), &mut out)
        };
        rm_encode(r = 2, m = 4, msg = 1_453) => rm_encode(u(r), u(m), msg);
        rm_decode(r = 2, m = 4, w = 46_309) => rm_decode(u(r), u(m), w).map(|d| d.errors);
        rm1_decode_ml(m = 4, w = 46_309) => rm1_decode_ml(u(m), w).map(|d| d.errors);
        rm1_decode_soft(m = 3, s = 9) => rm1_decode_soft(u(m), &[i32::try_from(s).unwrap_or(i32::MAX), -4, 7, -1, 3, 8, -6, 2]).map(|d| d.errors);
    }
}

#[test]
fn bounds_and_irreducibles() {
    sweeps! {
        sphere_volume(q = 3, n = 11, r = 4) => sphere_volume(u(q), u(n), u(r));
        plotkin_bound(n = 21, d = 12) => plotkin_bound(u(n), u(d));
        griesmer_length(q = 3, k = 5, d = 17) => griesmer_length(u(q), u(k), d);
        singleton_bound(q = 5, n = 13, d = 6) => singleton_bound(u(q), u(n), u(d));
        hamming_bound(q = 2, n = 23, d = 7) => hamming_bound(u(q), u(n), u(d));
        gilbert_varshamov_bound(q = 4, n = 19, d = 9) => gilbert_varshamov_bound(u(q), u(n), u(d));
        is_irreducible(p = 13, a = 2, b = 1) => is_irreducible(fp(p)?, &[u(a), u(b), 0, 1]);
        order_of_x(p = 13, a = 11, b = 0) => order_of_x(fp(p)?, &[u(a), u(b), 1]);
        is_primitive(p = 13, a = 11, b = 0) => is_primitive(fp(p)?, &[u(a), u(b), 1]);
        first_irreducible(p = 13, m = 4) => {
            let mut out = [0; 6];
            first_irreducible(fp(p)?, z(m), &mut out)
        };
        first_primitive(p = 13, m = 4) => {
            let mut out = [0; 6];
            first_primitive(fp(p)?, z(m), &mut out)
        };
        count_irreducible(p = 13, m = 7) => count_irreducible(fp(p)?, z(m));
        count_primitive(p = 17, m = 5) => count_primitive(fp(p)?, z(m));
    }
}

#[test]
fn transforms_and_binary_extension_fields() {
    sweeps! {
        ntt_root(p = 257, n = 64) => ntt_root(fp(p)?, z(n));
        ntt(p = 17, a = 3, root = 4) => {
            let mut data = [u(a), 9, 14, 1];
            ntt(fp(p)?, &mut data, u(root)).map(|()| data)
        };
        intt(p = 17, a = 3, root = 4) => {
            let mut data = [u(a), 9, 14, 1];
            intt(fp(p)?, &mut data, u(root)).map(|()| data)
        };
        convolve_mod(p = 17, a = 3, b = 1) => {
            let mut out = [0; 4];
            convolve_mod(fp(p)?, &[u(a), 9, 14], &[u(b), 7], &mut out, &mut [0; 8]).map(|n| (n, out))
        };
        convolve_cyclic_mod(p = 17, a = 3, b = 1) => {
            let mut out = [0; 4];
            convolve_cyclic_mod(fp(p)?, &[u(a), 9, 14, 2], &[u(b), 7, 5, 4], &mut out, &mut [0; 8]).map(|()| out)
        };
        gf2m_new(m = 4, poly = 19) => Gf2m::new(z(m), u(poly)).map(|_| ());
        gf2m_add(a = 13, b = 6) => Gf2m::new(4, 19)?.add(h(a), h(b));
        gf2m_mul(a = 13, b = 6) => Gf2m::new(4, 19)?.mul(h(a), h(b));
        gf2m_pow(a = 13, e = 123_456_789) => Gf2m::new(4, 19)?.pow(h(a), e);
        gf2m_inv(a = 13) => Gf2m::new(4, 19)?.inv(h(a));
        gf2m_fill_tables(m = 4, poly = 19) => {
            let (mut exp, mut log) = ([0; 16], [0; 16]);
            Gf2m::new(z(m), u(poly))?.fill_tables(&mut exp, &mut log)
        };
        gf2m_mul_tables(a = 13, b = 6) => {
            let f = Gf2m::new(4, 19)?;
            let (mut exp, mut log) = ([0; 16], [0; 16]);
            f.fill_tables(&mut exp, &mut log)?;
            f.mul_tables(&exp, &log, h(a), h(b))
        };
        rs2m_generator(parity = 4, root = 1) => {
            let mut out = [0; 8];
            rs2m_generator(Gf2m::new(4, 19)?, z(parity), z(root), &mut out)
        };
        rs2m_encode(n = 15, k = 11, root = 1, m = 3) => {
            let mut out = [0; 15];
            let msg = [h(m), 9, 14, 1, 7, 7, 2, 0, 5, 11, 4];
            rs2m_encode(Gf2m::new(4, 19)?, z(n), z(k), z(root), &msg, &mut out, &mut [0; 16])
        };
        rs2m_syndromes(n = 15, k = 11, root = 1, w = 3) => {
            let mut out = [0; 4];
            let word = [h(w), 9, 14, 1, 7, 7, 2, 0, 5, 11, 4, 4, 6, 13, 8];
            rs2m_syndromes(Gf2m::new(4, 19)?, z(n), z(k), z(root), &word, &mut out)
        };
        rs2m_decode(n = 15, k = 11, root = 1, w = 3, e = 2) => {
            let mut out = [0; 15];
            let word = [h(w), 9, 14, 1, 7, 7, 2, 0, 5, 11, 4, 4, 6, 13, 8];
            rs2m_decode(Gf2m::new(4, 19)?, z(n), z(k), z(root), &word, &[z(e)], &mut out, &mut [0; 40])
                .or(Ok(0))
        };
        rs2m_encode_bytes(n = 15, k = 11, root = 1, m = 3) => {
            let mut out = [0; 15];
            let msg = [u8::try_from(m).unwrap_or(u8::MAX), 9, 14, 1, 7, 7, 2, 0, 5, 11, 4];
            rs2m_encode_bytes(Gf2m::new(8, 0x11d)?, z(n), z(k), z(root), &msg, &mut out, &mut [0; 16])
        };
        rs2m_syndromes_bytes(n = 15, k = 11, root = 1, w = 3) => {
            let mut out = [0; 4];
            let word = [u8::try_from(w).unwrap_or(u8::MAX), 9, 14, 1, 7, 7, 2, 0, 5, 11, 4, 4, 6, 13, 8];
            rs2m_syndromes_bytes(Gf2m::new(8, 0x11d)?, z(n), z(k), z(root), &word, &mut out)
        };
        rs2m_decode_bytes(n = 15, k = 11, root = 1, w = 3, e = 2) => {
            let mut out = [0; 15];
            let word = [u8::try_from(w).unwrap_or(u8::MAX), 9, 14, 1, 7, 7, 2, 0, 5, 11, 4, 4, 6, 13, 8];
            rs2m_decode_bytes(Gf2m::new(8, 0x11d)?, z(n), z(k), z(root), &word, &[z(e)], &mut out, &mut [0; 40])
                .or(Ok(0))
        };
    }
}

/// Empty lists and lists of a wrong length are an error or a value, never a panic.
#[test]
fn empty_and_wrong_length_lists() {
    let f = Fp::new(13).unwrap();
    for len in [0_usize, 1, 2, 3, 5, 64, 65, 66, 200] {
        let list = vec![1_u32; len];
        let mut out32 = vec![0_u32; len];
        let name = format!("length {len}");
        let n = [u64::try_from(len).unwrap()];
        run(&name, &n, || poly_add(f, &list, &list, &mut out32));
        run(&name, &n, || poly_mul(f, &list, &list, &mut out32));
        run(&name, &n, || poly_rem(f, &list, &list, &mut out32));
        run(&name, &n, || poly_gcd(f, &list, &list, &mut out32));
        run(&name, &n, || poly_monic(f, &list, &mut out32));
        run(&name, &n, || poly_derivative(f, &list, &mut out32));
        run(&name, &n, || poly_eval(f, &list, 5));
        run(&name, &n, || {
            poly_mul_mod(f, &list, &list, &list, &mut out32)
        });
        run(&name, &n, || poly_pow_mod(f, &list, 9, &list, &mut out32));
        run(&name, &n, || ntt(f, &mut out32, 3));
        run(&name, &n, || intt(f, &mut out32, 3));
        run(&name, &n, || {
            convolve_mod(f, &list, &list, &mut out32, &mut vec![0; len])
        });
    }
}

/// Lists of a wrong length in the code functions.
#[test]
fn wrong_length_lists_in_the_codes() {
    let f = Fp::new(13).unwrap();
    let g = Gf2m::new(4, 19).unwrap();
    for len in [0_usize, 1, 2, 3, 5, 64, 65, 66, 200] {
        let list = vec![1_u32; len];
        let words = vec![1_u16; len];
        let mut out32 = vec![0_u32; len];
        let mut out16 = vec![0_u16; len];
        let mut factors = vec![Factor::EMPTY; len];
        let mut out64 = vec![0_u64; len];
        let name = format!("length {len}");
        let n = [u64::try_from(len).unwrap()];
        run(&name, &n, || {
            rs_encode(f, len, len / 2, 2, &list, &mut out32)
        });
        run(&name, &n, || {
            rs_syndromes(f, len, len / 2, 2, &list, &mut out32)
        });
        run(&name, &n, || {
            rs_decode(f, len, len / 2, 2, &list, &mut out32)
        });
        run(&name, &n, || {
            rs_decode_erasures(f, len, len / 2, 2, &list, &[len, 0, 0], &mut out32)
        });
        run(&name, &n, || factor(f, &list, &mut factors));
        run(&name, &n, || {
            squarefree_factorization(f, &list, &mut factors)
        });
        run(&name, &n, || {
            distinct_degree_factorization(f, &list, &mut factors)
        });
        run(&name, &n, || {
            equal_degree_factorization(f, &list, len, &mut factors)
        });
        run(&name, &n, || is_irreducible(f, &list));
        run(&name, &n, || order_of_x(f, &list));
        run(&name, &n, || is_primitive(f, &list));
        run(&name, &n, || {
            weight_distribution(f, len, len, &list, &mut out64)
        });
        run(&name, &n, || {
            macwilliams(2, len, 1, &out64.clone(), &mut out64)
        });
        run(&name, &n, || {
            bch_syndromes(
                4,
                19,
                2,
                99,
                &mut out16.iter().map(|_| 0_u32).collect::<Vec<_>>(),
            )
        });
        run(&name, &n, || rm_generator(2, 4, &mut out64));
        run(&name, &n, || rm1_decode_soft(3, &vec![1_i32; len]));
        run(&name, &n, || g.fill_tables(&mut out16, &mut vec![0; len]));
        run(&name, &n, || g.mul_tables(&words, &words, 3, 4));
        run(&name, &n, || rs2m_generator(g, len, 1, &mut out16));
        run(&name, &n, || {
            rs2m_encode(g, len, len / 2, 1, &words, &mut out16, &mut vec![0; len])
        });
        run(&name, &n, || {
            rs2m_syndromes(g, len, len / 2, 1, &words, &mut out16)
        });
        run(&name, &n, || {
            rs2m_decode(
                g,
                len,
                len / 2,
                1,
                &words,
                &[len],
                &mut out16,
                &mut vec![0; len],
            )
        });
    }
}

/// A list with the largest value in each place must not overflow a sum or a product.
#[test]
fn lists_of_the_largest_values() {
    let f = Fp::new(4_294_967_291).unwrap();
    let big = [u32::MAX; 4];
    let mut out32 = [0_u32; 16];
    let mut out64 = [0_u64; 16];
    let n = [0];
    for m in 1..=6 {
        for value in [i32::MIN, i32::MAX, -1, 0, 1] {
            run("rm1_decode_soft", &n, || {
                rm1_decode_soft(m, &vec![value; 1 << m])
            });
        }
    }
    run("macwilliams", &n, || {
        macwilliams(2, 3, 1, &[u64::MAX; 4], &mut out64)
    });
    run("macwilliams", &n, || {
        macwilliams(2, 3, 1, &[u64::MAX, 0, 0, u64::MAX], &mut out64)
    });
    run("weight_distribution", &n, || {
        weight_distribution(f, 4, 1, &big, &mut out64)
    });
    run("poly_mul", &n, || poly_mul(f, &big, &big, &mut out32));
    run("poly_eval", &n, || poly_eval(f, &big, u32::MAX));
    run("poly_mul_mod", &n, || {
        poly_mul_mod(f, &big, &big, &big, &mut out32)
    });
    run("ntt", &n, || ntt(f, &mut out32[..4], u32::MAX));
    run("convolve_mod", &n, || {
        convolve_mod(f, &big, &big, &mut out32, &mut [0; 16])
    });
    run("factor", &n, || factor(f, &big, &mut [Factor::EMPTY; 8]));
}
