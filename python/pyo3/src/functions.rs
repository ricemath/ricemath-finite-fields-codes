// Copyright (c) 2026 Kevin J. Rice
//! The public functions of the ctypes layer (`python/pyrmathfinitefieldscodes/_functions.py`), grouped
//! by source module of the core crate, with the same names, parameters, results and errors.
//!
//! Done here: `field` (`is_prime`), `poly`, `bch`, `bch_decode` and `bounds`. The modules
//! `hamming`, `irreducible`, `reed_muller`, `reed_solomon`, `rs_decode`, `sqfree`, `factor` and
//! `weights` are in `codes.rs`.
//!
//! An integer argument that does not fit the C type of the ctypes layer raises `ValueError`
//! with the message of the ctypes layer. A slice input is any sized iterable of integers (for
//! example `list`, `bytes`, `bytearray`, `array.array` or `memoryview`). An output buffer is a
//! mutable sequence; on success its items are replaced, as the ctypes layer does.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyInt, PyList, PySlice};
use ricemath_finite_fields_codes::{
    BinaryDecoded, Error, Fp, bch, bounds, is_prime as core_is_prime, ntt as core_ntt, poly,
};

/// Converts one integer argument to the C type `kind` of the ctypes layer, or raises
/// `ValueError("value must fit C type <kind>")` as `integer` of the ctypes layer does.
macro_rules! int_arg {
    ($name:ident, $t:ty, $kind:literal) => {
        #[doc = concat!("Converts an argument to `", stringify!($t), "` (C type `", $kind, "`).")]
        pub(crate) fn $name(value: &Bound<'_, PyAny>) -> PyResult<$t> {
            let message = concat!("value must fit C type ", $kind);
            if !value.is_instance_of::<PyInt>() {
                return Err(PyValueError::new_err(message));
            }
            value
                .extract::<$t>()
                .map_err(|_| PyValueError::new_err(message))
        }
    };
}
int_arg!(u32_arg, u32, "u");
int_arg!(u64_arg, u64, "v");

/// Converts a slice input to a vector of `u32` values (C type `u`).
fn u32_slice(value: &Bound<'_, PyAny>) -> PyResult<Vec<u32>> {
    let mut items = Vec::with_capacity(value.len()?);
    for item in value.try_iter()? {
        items.push(u32_arg(&item?)?);
    }
    Ok(items)
}

/// Returns a zero buffer with the length of the output sequence `out`.
fn out_buffer(out: &Bound<'_, PyAny>) -> PyResult<Vec<u32>> {
    Ok(vec![0; out.len()?])
}

/// Replaces the items of the output sequence `out` with `values`, as `target[:] = ...` does.
fn write_out(out: &Bound<'_, PyAny>, values: &[u32]) -> PyResult<()> {
    let py = out.py();
    out.set_item(PySlice::full(py), PyList::new(py, values)?)
}

/// Builds the exception of a core error as the C layer reports it (`capi/src/lib.rs`,
/// `fault_of` and `Fault::detail`): the kind, the parameter position in the C parameter list
/// `params`, the field name, the reason and, for a small buffer, the `expected` entry count.
pub(crate) fn fault(module: &Bound<'_, PyModule>, e: &Error, params: &[&str]) -> PyErr {
    let (status, field, reason, expected) = match *e {
        Error::InvalidInput { name, reason } => (1, name, reason, None),
        Error::BufferTooSmall { name, needed } => (
            2,
            name,
            "output buffer is too small",
            u64::try_from(needed).ok(),
        ),
        Error::NoInverse => (3, "", "no inverse", None),
        Error::NoValue { reason } => (4, "", reason, None),
        Error::Overflow { reason } => (5, "", reason, None),
        Error::DecodingFailure => (6, "", "no codeword within the correction radius", None),
        _ => (9, "", "unknown error", None),
    };
    let position = params.iter().position(|&name| {
        !field.is_empty() && (name == field || (name == "field" && field == "p"))
    });
    let status = position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(status))
        .unwrap_or(status);
    match crate::build(module, status, field, reason) {
        Ok(error) => {
            if let Some(value) = expected
                && let Err(failed) = error.setattr("expected", value)
            {
                return failed;
            }
            PyErr::from_value(error)
        }
        Err(failed) => failed,
    }
}

/// Returns the class `name` of the pure-Python module `pyrmathfinitefieldscodes._types`.
pub(crate) fn record<'py>(py: Python<'py>, name: &str) -> PyResult<Bound<'py, PyAny>> {
    py.import("pyrmathfinitefieldscodes._types")?.getattr(name)
}

/// Returns a core decode result as `BinaryDecoded` of the package.
pub(crate) fn decoded(py: Python<'_>, d: BinaryDecoded) -> PyResult<Bound<'_, PyAny>> {
    record(py, "BinaryDecoded")?.call1((d.codeword, d.message, d.errors))
}

/// Returns the prime field of `field`, or the error of the C layer.
pub(crate) fn field_of(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    params: &[&str],
) -> PyResult<Fp> {
    Fp::new(u32_arg(field)?).map_err(|e| fault(module, &e, params))
}

// ---- source module `field` ----

/// Tests the primality of `n`.
#[pyfunction]
fn is_prime(py: Python<'_>, n: &Bound<'_, PyAny>) -> PyResult<bool> {
    let n = u32_arg(n)?;
    Ok(py.detach(|| core_is_prime(n)))
}

// ---- source module `poly` ----

/// Returns the degree of the polynomial `a`, or `None` for the zero polynomial.
#[pyfunction]
fn poly_degree(py: Python<'_>, a: &Bound<'_, PyAny>) -> PyResult<Option<usize>> {
    let a = u32_slice(a)?;
    Ok(py.detach(|| poly::degree(&a)))
}

/// The C parameters of a two-input polynomial function.
const POLY2: &[&str] = &[
    "field", "a", "a_len", "b", "b_len", "out", "out_cap", "out_len",
];
/// The C parameters of a one-input polynomial function.
const POLY1: &[&str] = &["field", "a", "a_len", "out", "out_cap", "out_len"];

/// Defines a two-input polynomial function `out = f(field, a, b)` that returns the length.
macro_rules! poly2 {
    ($name:ident, $f:path, $doc:literal) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(
            module: &Bound<'_, PyModule>,
            field: &Bound<'_, PyAny>,
            a: &Bound<'_, PyAny>,
            b: &Bound<'_, PyAny>,
            out: &Bound<'_, PyAny>,
        ) -> PyResult<usize> {
            let field = field_of(module, field, POLY2)?;
            let (a, b, mut o) = (u32_slice(a)?, u32_slice(b)?, out_buffer(out)?);
            let n = module
                .py()
                .detach(|| $f(field, &a, &b, &mut o))
                .map_err(|e| fault(module, &e, POLY2))?;
            write_out(out, &o)?;
            Ok(n)
        }
    };
}
poly2!(
    poly_add,
    poly::add,
    "Sum `a + b` over GF(p); returns the trimmed length."
);
poly2!(
    poly_sub,
    poly::sub,
    "Difference `a - b` over GF(p); returns the trimmed length."
);
poly2!(
    poly_mul,
    poly::mul,
    "Product `a * b` over GF(p); returns the trimmed length."
);
poly2!(
    poly_rem,
    poly::rem,
    "Remainder of `a / b` over GF(p); returns the trimmed length."
);
poly2!(
    poly_gcd,
    poly::gcd,
    "Monic gcd of `a` and `b` over GF(p); returns the trimmed length."
);

/// Defines a one-input polynomial function `out = f(field, a)` that returns the length.
macro_rules! poly1 {
    ($name:ident, $f:path, $doc:literal) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(
            module: &Bound<'_, PyModule>,
            field: &Bound<'_, PyAny>,
            a: &Bound<'_, PyAny>,
            out: &Bound<'_, PyAny>,
        ) -> PyResult<usize> {
            let field = field_of(module, field, POLY1)?;
            let (a, mut o) = (u32_slice(a)?, out_buffer(out)?);
            let n = module
                .py()
                .detach(|| $f(field, &a, &mut o))
                .map_err(|e| fault(module, &e, POLY1))?;
            write_out(out, &o)?;
            Ok(n)
        }
    };
}
poly1!(
    poly_monic,
    poly::monic,
    "Monic scaling of `a` over GF(p); returns the trimmed length."
);
poly1!(
    poly_derivative,
    poly::derivative,
    "Derivative of `a` over GF(p); returns the trimmed length."
);

/// Scales `a` by the constant `c` over GF(p); returns the trimmed length.
#[pyfunction]
#[pyo3(pass_module)]
fn poly_scale(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    c: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    const P: &[&str] = &["field", "a", "a_len", "c", "out", "out_cap", "out_len"];
    let field = field_of(module, field, P)?;
    let (a, c, mut o) = (u32_slice(a)?, u32_arg(c)?, out_buffer(out)?);
    let n = module
        .py()
        .detach(|| poly::scale(field, &a, c, &mut o))
        .map_err(|e| fault(module, &e, P))?;
    write_out(out, &o)?;
    Ok(n)
}

/// Quotient `q` and remainder `r` of `a / b` over GF(p); returns both trimmed lengths.
#[pyfunction]
#[pyo3(pass_module)]
fn poly_div_rem(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
    q: &Bound<'_, PyAny>,
    r: &Bound<'_, PyAny>,
) -> PyResult<(usize, usize)> {
    const P: &[&str] = &[
        "field", "a", "a_len", "b", "b_len", "q", "q_cap", "q_len", "r", "r_cap", "r_len",
    ];
    let field = field_of(module, field, P)?;
    let (a, b) = (u32_slice(a)?, u32_slice(b)?);
    let (mut qo, mut ro) = (out_buffer(q)?, out_buffer(r)?);
    let lengths = module
        .py()
        .detach(|| poly::div_rem(field, &a, &b, &mut qo, &mut ro))
        .map_err(|e| fault(module, &e, P))?;
    write_out(q, &qo)?;
    write_out(r, &ro)?;
    Ok(lengths)
}

/// Evaluates `a` at `x` over GF(p).
#[pyfunction]
#[pyo3(pass_module)]
fn poly_eval(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    x: &Bound<'_, PyAny>,
) -> PyResult<u32> {
    const P: &[&str] = &["field", "a", "a_len", "x", "out"];
    let field = field_of(module, field, P)?;
    let (a, x) = (u32_slice(a)?, u32_arg(x)?);
    module
        .py()
        .detach(|| poly::eval(field, &a, x))
        .map_err(|e| fault(module, &e, P))
}

/// Product `a * b` modulo `m` over GF(p); returns the trimmed length.
#[pyfunction]
#[pyo3(pass_module)]
fn poly_mul_mod(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
    m: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    const P: &[&str] = &[
        "field", "a", "a_len", "b", "b_len", "m", "m_len", "out", "out_cap", "out_len",
    ];
    let field = field_of(module, field, P)?;
    let (a, b, m, mut o) = (
        u32_slice(a)?,
        u32_slice(b)?,
        u32_slice(m)?,
        out_buffer(out)?,
    );
    let n = module
        .py()
        .detach(|| poly::mul_mod(field, &a, &b, &m, &mut o))
        .map_err(|e| fault(module, &e, P))?;
    write_out(out, &o)?;
    Ok(n)
}

/// Power `a^e` modulo `m` over GF(p); returns the trimmed length.
#[pyfunction]
#[pyo3(pass_module)]
fn poly_pow_mod(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    e: &Bound<'_, PyAny>,
    m: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    const P: &[&str] = &[
        "field", "a", "a_len", "e", "m", "m_len", "out", "out_cap", "out_len",
    ];
    let field = field_of(module, field, P)?;
    let (a, e, m, mut o) = (u32_slice(a)?, u64_arg(e)?, u32_slice(m)?, out_buffer(out)?);
    let n = module
        .py()
        .detach(|| poly::pow_mod(field, &a, e, &m, &mut o))
        .map_err(|err| fault(module, &err, P))?;
    write_out(out, &o)?;
    Ok(n)
}

// ---- source module `ntt` ----

/// Run `ntt` or `intt` into `out`; returns the length.
fn transform_into(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    data: &Bound<'_, PyAny>,
    root: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    inverse: bool,
) -> PyResult<usize> {
    const P: &[&str] = &[
        "field", "data", "data_len", "root", "out", "out_cap", "out_len",
    ];
    let field = field_of(module, field, P)?;
    let (data, root, mut o) = (u32_slice(data)?, u32_arg(root)?, out_buffer(out)?);
    let n = data.len();
    let result = module.py().detach(|| {
        let Some(window) = o.get_mut(..n) else {
            return Err(Error::BufferTooSmall {
                name: "out",
                needed: n,
            });
        };
        window.copy_from_slice(&data);
        if inverse {
            core_ntt::intt(field, window, root)
        } else {
            core_ntt::ntt(field, window, root)
        }
    });
        }
        o[..n].copy_from_slice(&data);
        if inverse {
            core_ntt::intt(field, &mut o[..n], root)
        } else {
            core_ntt::ntt(field, &mut o[..n], root)
        }
    });
    result.map_err(|e| fault(module, &e, P))?;
    write_out(out, &o)?;
    Ok(n)
}

/// Number-theoretic transform of `data` into `out`; returns the length.
#[pyfunction]
#[pyo3(pass_module)]
fn ntt(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    data: &Bound<'_, PyAny>,
    root: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    transform_into(module, field, data, root, out, false)
}

/// Inverse number-theoretic transform of `data` into `out`; returns the length.
#[pyfunction]
#[pyo3(pass_module)]
fn intt(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    data: &Bound<'_, PyAny>,
    root: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    transform_into(module, field, data, root, out, true)
}

/// Root of unity of order `n` for the transform over GF(p).
#[pyfunction]
#[pyo3(pass_module)]
fn ntt_root(module: &Bound<'_, PyModule>, field: &Bound<'_, PyAny>, n: usize) -> PyResult<u32> {
    const P: &[&str] = &["field", "n", "out"];
    let field = field_of(module, field, P)?;
    module
        .py()
        .detach(|| core_ntt::ntt_root(field, n))
        .map_err(|e| fault(module, &e, P))
}

/// Cyclic convolution of `a` and `b` over GF(p); returns the length.
#[pyfunction]
#[pyo3(pass_module)]
fn convolve_cyclic_mod(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    scratch: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    const P: &[&str] = &[
        "field",
        "a",
        "a_len",
        "b",
        "b_len",
        "out",
        "out_cap",
        "scratch",
        "scratch_cap",
        "out_len",
    ];
    let field = field_of(module, field, P)?;
    let (a, b, mut o, mut s) = (
        u32_slice(a)?,
        u32_slice(b)?,
        out_buffer(out)?,
        out_buffer(scratch)?,
    );
    module
        .py()
        .detach(|| core_ntt::convolve_cyclic_mod(field, &a, &b, &mut o, &mut s))
        .map_err(|e| fault(module, &e, P))?;
    write_out(out, &o)?;
    write_out(scratch, &s)?;
    Ok(a.len())
}

/// Exact product of `a` and `b` over GF(p); returns the product length.
#[pyfunction]
#[pyo3(pass_module)]
fn convolve_mod(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    scratch: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    const P: &[&str] = &[
        "field",
        "a",
        "a_len",
        "b",
        "b_len",
        "out",
        "out_cap",
        "scratch",
        "scratch_cap",
        "out_len",
    ];
    let field = field_of(module, field, P)?;
    let (a, b, mut o, mut s) = (
        u32_slice(a)?,
        u32_slice(b)?,
        out_buffer(out)?,
        out_buffer(scratch)?,
    );
    let n = module
        .py()
        .detach(|| core_ntt::convolve_mod(field, &a, &b, &mut o, &mut s))
        .map_err(|e| fault(module, &e, P))?;
    write_out(out, &o)?;
    write_out(scratch, &s)?;
    Ok(n)
}

// ---- source modules `bch` and `bch_decode` ----

/// The C parameters of a BCH function with a scalar result.
const BCH: &[&str] = &["m", "prim", "t", "out"];

/// BCH generator polynomial bit mask of the narrow-sense code over GF(2^m).
#[pyfunction]
#[pyo3(pass_module)]
fn bch_generator(
    module: &Bound<'_, PyModule>,
    m: &Bound<'_, PyAny>,
    prim: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
) -> PyResult<u64> {
    let (m, prim, t) = (u32_arg(m)?, u32_arg(prim)?, u32_arg(t)?);
    module
        .py()
        .detach(|| bch::bch_generator(m, prim, t))
        .map_err(|e| fault(module, &e, BCH))
}

/// BCH message length `k` of the narrow-sense code.
#[pyfunction]
#[pyo3(pass_module)]
fn bch_dimension(
    module: &Bound<'_, PyModule>,
    m: &Bound<'_, PyAny>,
    prim: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
) -> PyResult<u32> {
    let (m, prim, t) = (u32_arg(m)?, u32_arg(prim)?, u32_arg(t)?);
    module
        .py()
        .detach(|| bch::bch_dimension(m, prim, t))
        .map_err(|e| fault(module, &e, BCH))
}

/// Systematic BCH encoding of a message bit mask.
#[pyfunction]
#[pyo3(pass_module)]
fn bch_encode(
    module: &Bound<'_, PyModule>,
    m: &Bound<'_, PyAny>,
    prim: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
    message: &Bound<'_, PyAny>,
) -> PyResult<u64> {
    const P: &[&str] = &["m", "prim", "t", "message", "out"];
    let (m, prim, t, message) = (u32_arg(m)?, u32_arg(prim)?, u32_arg(t)?, u64_arg(message)?);
    module
        .py()
        .detach(|| bch::bch_encode(m, prim, t, message))
        .map_err(|e| fault(module, &e, P))
}

/// The `2t` syndromes of a received word, written to `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn bch_syndromes(
    module: &Bound<'_, PyModule>,
    m: &Bound<'_, PyAny>,
    prim: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
    word: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    const P: &[&str] = &["m", "prim", "t", "word", "out", "out_cap"];
    let (m, prim, t, word) = (u32_arg(m)?, u32_arg(prim)?, u32_arg(t)?, u64_arg(word)?);
    let mut o = out_buffer(out)?;
    module
        .py()
        .detach(|| bch::bch_syndromes(m, prim, t, word, &mut o))
        .map_err(|e| fault(module, &e, P))?;
    write_out(out, &o)
}

/// Both generators of the binary quadratic-residue code of length `n`.
#[pyfunction]
#[pyo3(pass_module)]
fn qr_generators<'py>(
    module: &Bound<'py, PyModule>,
    n: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let n = u32_arg(n)?;
    let py = module.py();
    let (g1, g2) = py
        .detach(|| bch::qr_generators(n))
        .map_err(|e| fault(module, &e, &["n", "out"]))?;
    record(py, "QrGenerators")?.call1((g1, g2))
}

/// Systematic encoding with a cyclic generator bit mask.
#[pyfunction]
#[pyo3(pass_module)]
fn cyclic_encode(
    module: &Bound<'_, PyModule>,
    n: &Bound<'_, PyAny>,
    g: &Bound<'_, PyAny>,
    message: &Bound<'_, PyAny>,
) -> PyResult<u64> {
    let (n, g, message) = (u32_arg(n)?, u64_arg(g)?, u64_arg(message)?);
    module
        .py()
        .detach(|| bch::cyclic_encode(n, g, message))
        .map_err(|e| fault(module, &e, &["n", "g", "message", "out"]))
}

/// Bounded-distance BCH decoding of a received word.
#[pyfunction]
#[pyo3(pass_module)]
fn bch_decode<'py>(
    module: &Bound<'py, PyModule>,
    m: &Bound<'py, PyAny>,
    prim: &Bound<'py, PyAny>,
    t: &Bound<'py, PyAny>,
    word: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (m, prim, t, word) = (u32_arg(m)?, u32_arg(prim)?, u32_arg(t)?, u64_arg(word)?);
    let py = module.py();
    let d = py
        .detach(|| ricemath_finite_fields_codes::bch_decode::bch_decode(m, prim, t, word))
        .map_err(|e| fault(module, &e, &["m", "prim", "t", "word", "out"]))?;
    decoded(py, d)
}

// ---- source module `bounds` ----

/// Defines a bound `f(q, n, x)` with a `u128` result; `x` is the third parameter name.
macro_rules! bound3 {
    ($name:ident, $f:path, $x:ident, $doc:literal) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(
            module: &Bound<'_, PyModule>,
            q: &Bound<'_, PyAny>,
            n: &Bound<'_, PyAny>,
            $x: &Bound<'_, PyAny>,
        ) -> PyResult<u128> {
            let (q, n, x) = (u32_arg(q)?, u32_arg(n)?, u32_arg($x)?);
            module
                .py()
                .detach(|| $f(q, n, x))
                .map_err(|e| fault(module, &e, &["q", "n", stringify!($x), "out"]))
        }
    };
}
bound3!(
    sphere_volume,
    bounds::sphere_volume,
    r,
    "Volume of a Hamming ball of radius `r`."
);
bound3!(
    singleton_bound,
    bounds::singleton_bound,
    d,
    "Singleton upper bound on the codeword count."
);
bound3!(
    hamming_bound,
    bounds::hamming_bound,
    d,
    "Hamming upper bound on the codeword count."
);
bound3!(
    gilbert_varshamov_bound,
    bounds::gilbert_varshamov_bound,
    d,
    "Gilbert-Varshamov lower bound on the codeword count."
);

/// Plotkin upper bound on the number of binary codewords.
#[pyfunction]
#[pyo3(pass_module)]
fn plotkin_bound(
    module: &Bound<'_, PyModule>,
    n: &Bound<'_, PyAny>,
    d: &Bound<'_, PyAny>,
) -> PyResult<u128> {
    let (n, d) = (u32_arg(n)?, u32_arg(d)?);
    module
        .py()
        .detach(|| bounds::plotkin_bound(n, d))
        .map_err(|e| fault(module, &e, &["n", "d", "out"]))
}

/// Griesmer lower bound on the length of a linear code.
#[pyfunction]
#[pyo3(pass_module)]
fn griesmer_length(
    module: &Bound<'_, PyModule>,
    q: &Bound<'_, PyAny>,
    k: &Bound<'_, PyAny>,
    d: &Bound<'_, PyAny>,
) -> PyResult<u64> {
    let (q, k, d) = (u32_arg(q)?, u32_arg(k)?, u64_arg(d)?);
    module
        .py()
        .detach(|| bounds::griesmer_length(q, k, d))
        .map_err(|e| fault(module, &e, &["q", "k", "d", "out"]))
}

/// Adds every function of this file to the module.
pub(crate) fn add_all(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(is_prime, module)?)?;
    module.add_function(wrap_pyfunction!(poly_degree, module)?)?;
    module.add_function(wrap_pyfunction!(poly_add, module)?)?;
    module.add_function(wrap_pyfunction!(poly_sub, module)?)?;
    module.add_function(wrap_pyfunction!(poly_mul, module)?)?;
    module.add_function(wrap_pyfunction!(poly_rem, module)?)?;
    module.add_function(wrap_pyfunction!(poly_gcd, module)?)?;
    module.add_function(wrap_pyfunction!(poly_monic, module)?)?;
    module.add_function(wrap_pyfunction!(poly_derivative, module)?)?;
    module.add_function(wrap_pyfunction!(poly_scale, module)?)?;
    module.add_function(wrap_pyfunction!(poly_div_rem, module)?)?;
    module.add_function(wrap_pyfunction!(poly_eval, module)?)?;
    module.add_function(wrap_pyfunction!(poly_mul_mod, module)?)?;
    module.add_function(wrap_pyfunction!(poly_pow_mod, module)?)?;
    module.add_function(wrap_pyfunction!(ntt, module)?)?;
    module.add_function(wrap_pyfunction!(intt, module)?)?;
    module.add_function(wrap_pyfunction!(convolve_mod, module)?)?;
    module.add_function(wrap_pyfunction!(ntt_root, module)?)?;
    module.add_function(wrap_pyfunction!(convolve_cyclic_mod, module)?)?;
    module.add_function(wrap_pyfunction!(bch_generator, module)?)?;
    module.add_function(wrap_pyfunction!(bch_dimension, module)?)?;
    module.add_function(wrap_pyfunction!(bch_encode, module)?)?;
    module.add_function(wrap_pyfunction!(bch_syndromes, module)?)?;
    module.add_function(wrap_pyfunction!(qr_generators, module)?)?;
    module.add_function(wrap_pyfunction!(cyclic_encode, module)?)?;
    module.add_function(wrap_pyfunction!(bch_decode, module)?)?;
    module.add_function(wrap_pyfunction!(sphere_volume, module)?)?;
    module.add_function(wrap_pyfunction!(singleton_bound, module)?)?;
    module.add_function(wrap_pyfunction!(hamming_bound, module)?)?;
    module.add_function(wrap_pyfunction!(gilbert_varshamov_bound, module)?)?;
    module.add_function(wrap_pyfunction!(plotkin_bound, module)?)?;
    module.add_function(wrap_pyfunction!(griesmer_length, module)?)?;
    Ok(())
}
