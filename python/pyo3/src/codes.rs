// Copyright (c) 2026 Kevin J. Rice
//! The public functions of the ctypes layer from the core source modules `hamming`,
//! `irreducible`, `reed_muller`, `reed_solomon`, `rs_decode`, `sqfree`, `factor` and `weights`,
//! with the same names, parameters, results and errors as `_functions.py`.
//!
//! Results follow `result_of` of the ctypes layer: a function with an output buffer and a
//! count pointer in its C prototype returns that count; one with an output buffer and no count
//! returns `None`; the other functions return their scalar or record result.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyInt, PyList, PySlice, PyTuple};
use ricemath_finite_fields_codes::{
    Factor, factor as fac, hamming, irreducible, reed_muller, reed_solomon, rs_decode as rsd,
    sqfree, weights,
};

use crate::functions::{decoded, fault, field_of, record, u32_arg, u64_arg};

/// Converts one integer argument to `usize` (C type `s`), or raises the ctypes `ValueError`.
fn usize_arg(value: &Bound<'_, PyAny>) -> PyResult<usize> {
    let message = "value must fit C type s";
    if !value.is_instance_of::<PyInt>() {
        return Err(PyValueError::new_err(message));
    }
    value
        .extract::<usize>()
        .map_err(|_| PyValueError::new_err(message))
}

/// Converts a slice input item by item with `convert`.
fn slice_of<T>(
    value: &Bound<'_, PyAny>,
    convert: fn(&Bound<'_, PyAny>) -> PyResult<T>,
) -> PyResult<Vec<T>> {
    let mut items = Vec::with_capacity(value.len()?);
    for item in value.try_iter()? {
        items.push(convert(&item?)?);
    }
    Ok(items)
}

/// Converts one item to `i32` (C type `i`).
fn i32_arg(value: &Bound<'_, PyAny>) -> PyResult<i32> {
    let message = "value must fit C type i";
    if !value.is_instance_of::<PyInt>() {
        return Err(PyValueError::new_err(message));
    }
    value
        .extract::<i32>()
        .map_err(|_| PyValueError::new_err(message))
}

/// Replaces the items of the output sequence `out` with `values`.
fn write<'py, T>(out: &Bound<'py, PyAny>, values: Vec<T>) -> PyResult<()>
where
    T: IntoPyObject<'py>,
{
    let py = out.py();
    out.set_item(PySlice::full(py), PyList::new(py, values)?)
}

/// Replaces the items of `out` with `Factor` records of the package.
fn write_factors(out: &Bound<'_, PyAny>, values: &[Factor]) -> PyResult<()> {
    let py = out.py();
    let class = record(py, "Factor")?;
    let mut items = Vec::with_capacity(values.len());
    for v in values {
        let coeffs = PyTuple::new(py, v.coeffs)?;
        items.push(class.call1((v.multiplicity, v.len, coeffs))?);
    }
    out.set_item(PySlice::full(py), PyList::new(py, items)?)
}

// ---- source module `hamming` ----

/// Defines `f(r, x) -> u64` of the Hamming module; `x` is the second parameter name.
macro_rules! hamming_u64 {
    ($name:ident, $x:ident, $doc:literal) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(
            module: &Bound<'_, PyModule>,
            r: &Bound<'_, PyAny>,
            $x: &Bound<'_, PyAny>,
        ) -> PyResult<u64> {
            let (r, x) = (u32_arg(r)?, u64_arg($x)?);
            module
                .py()
                .detach(|| hamming::$name(r, x))
                .map_err(|e| fault(module, &e, &["r", stringify!($x), "out"]))
        }
    };
}
hamming_u64!(hamming_encode, message, "Systematic Hamming encoding.");
hamming_u64!(
    extended_hamming_encode,
    message,
    "Extended Hamming encoding."
);

/// Defines a Hamming decoder `f(r, word) -> BinaryDecoded`.
macro_rules! hamming_dec {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name<'py>(
            module: &Bound<'py, PyModule>,
            r: &Bound<'py, PyAny>,
            word: &Bound<'py, PyAny>,
        ) -> PyResult<Bound<'py, PyAny>> {
            let (r, word) = (u32_arg(r)?, u64_arg(word)?);
            let py = module.py();
            let d = py
                .detach(|| hamming::$name(r, word))
                .map_err(|e| fault(module, &e, &["r", "word", "out"]))?;
            decoded(py, d)
        }
    };
}
hamming_dec!(hamming_decode, "Hamming decoding of one error.");
hamming_dec!(extended_hamming_decode, "Extended Hamming decoding.");

/// Hamming syndrome of a received word.
#[pyfunction]
#[pyo3(pass_module)]
fn hamming_syndrome(
    module: &Bound<'_, PyModule>,
    r: &Bound<'_, PyAny>,
    word: &Bound<'_, PyAny>,
) -> PyResult<u32> {
    let (r, word) = (u32_arg(r)?, u64_arg(word)?);
    module
        .py()
        .detach(|| hamming::hamming_syndrome(r, word))
        .map_err(|e| fault(module, &e, &["r", "word", "out"]))
}

// ---- source module `irreducible` ----

/// The C parameters of a test on one polynomial `f`.
const FTEST: &[&str] = &["field", "f", "f_len", "out"];

/// Irreducibility test of `f` over GF(p).
#[pyfunction]
#[pyo3(pass_module)]
fn is_irreducible(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    f: &Bound<'_, PyAny>,
) -> PyResult<bool> {
    let field = field_of(module, field, FTEST)?;
    let f = slice_of(f, u32_arg)?;
    module
        .py()
        .detach(|| irreducible::is_irreducible(field, &f))
        .map_err(|e| fault(module, &e, FTEST))
}

/// Primitivity test of `f` over GF(p).
#[pyfunction]
#[pyo3(pass_module)]
fn is_primitive(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    f: &Bound<'_, PyAny>,
) -> PyResult<bool> {
    let field = field_of(module, field, FTEST)?;
    let f = slice_of(f, u32_arg)?;
    module
        .py()
        .detach(|| irreducible::is_primitive(field, &f))
        .map_err(|e| fault(module, &e, FTEST))
}

/// Multiplicative order of `x` modulo `f` over GF(p).
#[pyfunction]
#[pyo3(pass_module)]
fn order_of_x(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    f: &Bound<'_, PyAny>,
) -> PyResult<u64> {
    let field = field_of(module, field, FTEST)?;
    let f = slice_of(f, u32_arg)?;
    module
        .py()
        .detach(|| irreducible::order_of_x(field, &f))
        .map_err(|e| fault(module, &e, FTEST))
}

/// Defines `f(field, m, out) -> count` that writes the first polynomial of degree `m`.
macro_rules! first_poly {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(
            module: &Bound<'_, PyModule>,
            field: &Bound<'_, PyAny>,
            m: &Bound<'_, PyAny>,
            out: &Bound<'_, PyAny>,
        ) -> PyResult<usize> {
            const P: &[&str] = &["field", "m", "out", "out_cap", "out_len"];
            let field = field_of(module, field, P)?;
            let (m, mut o) = (usize_arg(m)?, vec![0u32; out.len()?]);
            let n = module
                .py()
                .detach(|| irreducible::$name(field, m, &mut o))
                .map_err(|e| fault(module, &e, P))?;
            write(out, o)?;
            Ok(n)
        }
    };
}
first_poly!(
    first_irreducible,
    "First monic irreducible polynomial of degree `m`."
);
first_poly!(
    first_primitive,
    "First monic primitive polynomial of degree `m`."
);

/// Number of monic irreducible polynomials of degree `m` over GF(p).
#[pyfunction]
#[pyo3(pass_module)]
fn count_irreducible(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    m: &Bound<'_, PyAny>,
) -> PyResult<u128> {
    const P: &[&str] = &["field", "m", "out"];
    let field = field_of(module, field, P)?;
    let m = usize_arg(m)?;
    module
        .py()
        .detach(|| irreducible::count_irreducible(field, m))
        .map_err(|e| fault(module, &e, P))
}

/// Number of monic primitive polynomials of degree `m` over GF(p).
#[pyfunction]
#[pyo3(pass_module)]
fn count_primitive(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    m: &Bound<'_, PyAny>,
) -> PyResult<u64> {
    const P: &[&str] = &["field", "m", "out"];
    let field = field_of(module, field, P)?;
    let m = usize_arg(m)?;
    module
        .py()
        .detach(|| irreducible::count_primitive(field, m))
        .map_err(|e| fault(module, &e, P))
}

// ---- source module `reed_muller` ----

/// Message length of the Reed-Muller code RM(r, m).
#[pyfunction]
#[pyo3(pass_module)]
fn rm_dimension(
    module: &Bound<'_, PyModule>,
    r: &Bound<'_, PyAny>,
    m: &Bound<'_, PyAny>,
) -> PyResult<u32> {
    let (r, m) = (u32_arg(r)?, u32_arg(m)?);
    module
        .py()
        .detach(|| reed_muller::rm_dimension(r, m))
        .map_err(|e| fault(module, &e, &["r", "m", "out"]))
}

/// Generator rows of RM(r, m), written to `rows`; returns the row count.
#[pyfunction]
#[pyo3(pass_module)]
fn rm_generator(
    module: &Bound<'_, PyModule>,
    r: &Bound<'_, PyAny>,
    m: &Bound<'_, PyAny>,
    rows: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    const P: &[&str] = &["r", "m", "rows", "rows_cap", "rows_len"];
    let (r, m, mut o) = (u32_arg(r)?, u32_arg(m)?, vec![0u64; rows.len()?]);
    let n = module
        .py()
        .detach(|| reed_muller::rm_generator(r, m, &mut o))
        .map_err(|e| fault(module, &e, P))?;
    write(rows, o)?;
    Ok(n)
}

/// Reed-Muller encoding of a message bit mask.
#[pyfunction]
#[pyo3(pass_module)]
fn rm_encode(
    module: &Bound<'_, PyModule>,
    r: &Bound<'_, PyAny>,
    m: &Bound<'_, PyAny>,
    message: &Bound<'_, PyAny>,
) -> PyResult<u64> {
    let (r, m, message) = (u32_arg(r)?, u32_arg(m)?, u64_arg(message)?);
    module
        .py()
        .detach(|| reed_muller::rm_encode(r, m, message))
        .map_err(|e| fault(module, &e, &["r", "m", "message", "out"]))
}

/// Majority-logic decoding of RM(r, m).
#[pyfunction]
#[pyo3(pass_module)]
fn rm_decode<'py>(
    module: &Bound<'py, PyModule>,
    r: &Bound<'py, PyAny>,
    m: &Bound<'py, PyAny>,
    word: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (r, m, word) = (u32_arg(r)?, u32_arg(m)?, u64_arg(word)?);
    let py = module.py();
    let d = py
        .detach(|| reed_muller::rm_decode(r, m, word))
        .map_err(|e| fault(module, &e, &["r", "m", "word", "out"]))?;
    decoded(py, d)
}

/// Maximum-likelihood decoding of RM(1, m).
#[pyfunction]
#[pyo3(pass_module)]
fn rm1_decode_ml<'py>(
    module: &Bound<'py, PyModule>,
    m: &Bound<'py, PyAny>,
    word: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (m, word) = (u32_arg(m)?, u64_arg(word)?);
    let py = module.py();
    let d = py
        .detach(|| reed_muller::rm1_decode_ml(m, word))
        .map_err(|e| fault(module, &e, &["m", "word", "out"]))?;
    decoded(py, d)
}

/// Soft-decision decoding of RM(1, m).
#[pyfunction]
#[pyo3(pass_module)]
fn rm1_decode_soft<'py>(
    module: &Bound<'py, PyModule>,
    m: &Bound<'py, PyAny>,
    soft: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let (m, soft) = (u32_arg(m)?, slice_of(soft, i32_arg)?);
    let py = module.py();
    let d = py
        .detach(|| reed_muller::rm1_decode_soft(m, &soft))
        .map_err(|e| fault(module, &e, &["m", "soft", "soft_len", "out"]))?;
    decoded(py, d)
}

// ---- source modules `reed_solomon` and `rs_decode` ----

/// Reed-Solomon generator polynomial; returns its length.
#[pyfunction]
#[pyo3(pass_module)]
fn rs_generator(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    n: &Bound<'_, PyAny>,
    k: &Bound<'_, PyAny>,
    alpha: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    const P: &[&str] = &["field", "n", "k", "alpha", "out", "out_cap", "out_len"];
    let field = field_of(module, field, P)?;
    let (n, k, alpha) = (usize_arg(n)?, usize_arg(k)?, u32_arg(alpha)?);
    let mut o = vec![0u32; out.len()?];
    let len = module
        .py()
        .detach(|| reed_solomon::rs_generator(field, n, k, alpha, &mut o))
        .map_err(|e| fault(module, &e, P))?;
    write(out, o)?;
    Ok(len)
}

/// Defines `f(field, n, k, alpha, x, out)` of the RS modules; `R` is the result type.
macro_rules! rs_fn {
    ($name:ident, $path:path, $x:ident, $r:ty, $p:expr, $doc:literal) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(
            module: &Bound<'_, PyModule>,
            field: &Bound<'_, PyAny>,
            n: &Bound<'_, PyAny>,
            k: &Bound<'_, PyAny>,
            alpha: &Bound<'_, PyAny>,
            $x: &Bound<'_, PyAny>,
            out: &Bound<'_, PyAny>,
        ) -> PyResult<$r> {
            const P: &[&str] = $p;
            let field = field_of(module, field, P)?;
            let (n, k, alpha) = (usize_arg(n)?, usize_arg(k)?, u32_arg(alpha)?);
            let x = slice_of($x, u32_arg)?;
            let mut o = vec![0u32; out.len()?];
            let result = module
                .py()
                .detach(|| $path(field, n, k, alpha, &x, &mut o))
                .map_err(|e| fault(module, &e, P))?;
            write(out, o)?;
            Ok(result)
        }
    };
}
rs_fn!(
    rs_encode,
    reed_solomon::rs_encode,
    message,
    (),
    &[
        "field",
        "n",
        "k",
        "alpha",
        "message",
        "message_len",
        "out",
        "out_cap"
    ],
    "Systematic Reed-Solomon encoding, written to `out`."
);
rs_fn!(
    rs_syndromes,
    reed_solomon::rs_syndromes,
    word,
    (),
    &[
        "field", "n", "k", "alpha", "word", "word_len", "out", "out_cap"
    ],
    "The `n - k` syndromes of a received word, written to `out`."
);
rs_fn!(
    rs_decode,
    rsd::rs_decode,
    word,
    usize,
    &[
        "field",
        "n",
        "k",
        "alpha",
        "word",
        "word_len",
        "out",
        "out_cap",
        "out_errors"
    ],
    "Reed-Solomon error decoding; returns the corrected symbol count."
);

/// Reed-Solomon error and erasure decoding; returns the corrected symbol count.
#[pyfunction]
#[pyo3(pass_module)]
fn rs_decode_erasures(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    n: &Bound<'_, PyAny>,
    k: &Bound<'_, PyAny>,
    alpha: &Bound<'_, PyAny>,
    word: &Bound<'_, PyAny>,
    erasures: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    const P: &[&str] = &[
        "field",
        "n",
        "k",
        "alpha",
        "word",
        "word_len",
        "erasures",
        "erasures_len",
        "out",
        "out_cap",
        "out_errors",
    ];
    let field = field_of(module, field, P)?;
    let (n, k, alpha) = (usize_arg(n)?, usize_arg(k)?, u32_arg(alpha)?);
    let (word, erasures) = (slice_of(word, u32_arg)?, slice_of(erasures, usize_arg)?);
    let mut o = vec![0u32; out.len()?];
    let count = module
        .py()
        .detach(|| rsd::rs_decode_erasures(field, n, k, alpha, &word, &erasures, &mut o))
        .map_err(|e| fault(module, &e, P))?;
    write(out, o)?;
    Ok(count)
}

// ---- source modules `sqfree` and `factor` ----

/// The C parameters of a factor-list function.
const FLIST: &[&str] = &["field", "f", "f_len", "out", "out_cap", "out_len"];

/// Defines `f(field, f, out) -> count` that writes a factor list.
macro_rules! factors {
    ($name:ident, $path:path, $doc:literal) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(
            module: &Bound<'_, PyModule>,
            field: &Bound<'_, PyAny>,
            f: &Bound<'_, PyAny>,
            out: &Bound<'_, PyAny>,
        ) -> PyResult<usize> {
            let field = field_of(module, field, FLIST)?;
            let f = slice_of(f, u32_arg)?;
            let mut o = vec![Factor::EMPTY; out.len()?];
            let count = module
                .py()
                .detach(|| $path(field, &f, &mut o))
                .map_err(|e| fault(module, &e, FLIST))?;
            write_factors(out, &o)?;
            Ok(count)
        }
    };
}
factors!(
    squarefree_factorization,
    sqfree::squarefree_factorization,
    "Square-free factorization of `f` over GF(p)."
);
factors!(
    distinct_degree_factorization,
    sqfree::distinct_degree_factorization,
    "Distinct-degree factorization of a square-free `f` over GF(p)."
);
factors!(
    factor,
    fac::factor,
    "Complete factorization of `f` over GF(p)."
);

/// Equal-degree factorization of `f` into irreducible factors of degree `d`.
#[pyfunction]
#[pyo3(pass_module)]
fn equal_degree_factorization(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    f: &Bound<'_, PyAny>,
    d: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    const P: &[&str] = &["field", "f", "f_len", "d", "out", "out_cap", "out_len"];
    let field = field_of(module, field, P)?;
    let (f, d) = (slice_of(f, u32_arg)?, usize_arg(d)?);
    let mut o = vec![Factor::EMPTY; out.len()?];
    let count = module
        .py()
        .detach(|| fac::equal_degree_factorization(field, &f, d, &mut o))
        .map_err(|e| fault(module, &e, P))?;
    write_factors(out, &o)?;
    Ok(count)
}

// ---- source module `weights` ----

/// Weight distribution of the code with generator matrix `generator`, written to `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn weight_distribution(
    module: &Bound<'_, PyModule>,
    field: &Bound<'_, PyAny>,
    n: &Bound<'_, PyAny>,
    k: &Bound<'_, PyAny>,
    generator: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    const P: &[&str] = &[
        "field",
        "n",
        "k",
        "generator",
        "generator_len",
        "out",
        "out_cap",
    ];
    let field = field_of(module, field, P)?;
    let (n, k, g) = (usize_arg(n)?, usize_arg(k)?, slice_of(generator, u32_arg)?);
    let mut o = vec![0u64; out.len()?];
    module
        .py()
        .detach(|| weights::weight_distribution(field, n, k, &g, &mut o))
        .map_err(|e| fault(module, &e, P))?;
    write(out, o)
}

/// Krawtchouk polynomial value `K_j(x)`.
#[pyfunction]
#[pyo3(pass_module)]
fn krawtchouk(
    module: &Bound<'_, PyModule>,
    q: &Bound<'_, PyAny>,
    n: &Bound<'_, PyAny>,
    j: &Bound<'_, PyAny>,
    x: &Bound<'_, PyAny>,
) -> PyResult<i128> {
    let (q, n, j, x) = (u32_arg(q)?, u32_arg(n)?, u32_arg(j)?, u32_arg(x)?);
    module
        .py()
        .detach(|| weights::krawtchouk(q, n, j, x))
        .map_err(|e| fault(module, &e, &["q", "n", "j", "x", "out"]))
}

/// The `MacWilliams` transform of the weight distribution `a`, written to `out`.
#[pyfunction]
#[pyo3(pass_module)]
fn macwilliams(
    module: &Bound<'_, PyModule>,
    q: &Bound<'_, PyAny>,
    n: &Bound<'_, PyAny>,
    k: &Bound<'_, PyAny>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<()> {
    const P: &[&str] = &["q", "n", "k", "a", "a_len", "out", "out_cap"];
    let (q, n, k, a) = (
        u32_arg(q)?,
        usize_arg(n)?,
        u32_arg(k)?,
        slice_of(a, u64_arg)?,
    );
    let mut o = vec![0u64; out.len()?];
    module
        .py()
        .detach(|| weights::macwilliams(q, n, k, &a, &mut o))
        .map_err(|e| fault(module, &e, P))?;
    write(out, o)
}

/// Adds every function of this file to the module.
pub(crate) fn add_all(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(hamming_encode, module)?)?;
    module.add_function(wrap_pyfunction!(hamming_syndrome, module)?)?;
    module.add_function(wrap_pyfunction!(hamming_decode, module)?)?;
    module.add_function(wrap_pyfunction!(extended_hamming_encode, module)?)?;
    module.add_function(wrap_pyfunction!(extended_hamming_decode, module)?)?;
    module.add_function(wrap_pyfunction!(is_irreducible, module)?)?;
    module.add_function(wrap_pyfunction!(order_of_x, module)?)?;
    module.add_function(wrap_pyfunction!(is_primitive, module)?)?;
    module.add_function(wrap_pyfunction!(first_irreducible, module)?)?;
    module.add_function(wrap_pyfunction!(first_primitive, module)?)?;
    module.add_function(wrap_pyfunction!(count_irreducible, module)?)?;
    module.add_function(wrap_pyfunction!(count_primitive, module)?)?;
    module.add_function(wrap_pyfunction!(rm_dimension, module)?)?;
    module.add_function(wrap_pyfunction!(rm_generator, module)?)?;
    module.add_function(wrap_pyfunction!(rm_encode, module)?)?;
    module.add_function(wrap_pyfunction!(rm_decode, module)?)?;
    module.add_function(wrap_pyfunction!(rm1_decode_ml, module)?)?;
    module.add_function(wrap_pyfunction!(rm1_decode_soft, module)?)?;
    module.add_function(wrap_pyfunction!(rs_generator, module)?)?;
    module.add_function(wrap_pyfunction!(rs_encode, module)?)?;
    module.add_function(wrap_pyfunction!(rs_syndromes, module)?)?;
    module.add_function(wrap_pyfunction!(rs_decode, module)?)?;
    module.add_function(wrap_pyfunction!(rs_decode_erasures, module)?)?;
    module.add_function(wrap_pyfunction!(squarefree_factorization, module)?)?;
    module.add_function(wrap_pyfunction!(distinct_degree_factorization, module)?)?;
    module.add_function(wrap_pyfunction!(equal_degree_factorization, module)?)?;
    module.add_function(wrap_pyfunction!(factor, module)?)?;
    module.add_function(wrap_pyfunction!(weight_distribution, module)?)?;
    module.add_function(wrap_pyfunction!(krawtchouk, module)?)?;
    module.add_function(wrap_pyfunction!(macwilliams, module)?)?;
    Ok(())
}
