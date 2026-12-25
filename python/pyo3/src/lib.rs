// Copyright (c) 2026 Kevin J. Rice
//! The pyo3 extension module `pyrmathfinitefieldscodes._native_pyo3`.
//!
//! It holds the exception classes of the ctypes layer (`python/pyrmathfinitefieldscodes/_errors.py`)
//! with the same names, bases, fields and C status numbers, and maps each core [`Error`] to the
//! class that the ctypes layer raises for the same C status.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_finite_fields_codes::Error;

mod codes;
mod functions;
mod keep;

/// The Python base exception class of one error kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Base {
    /// `ValueError`.
    Value,
    /// `ArithmeticError`.
    Arithmetic,
    /// `RuntimeError`.
    Runtime,
}

/// One error kind: the C status number (low byte), the C kind name, the class name and its base.
#[derive(Clone, Copy, Debug)]
struct Kind {
    /// The C status number of the kind (the low byte of a C status).
    status: i32,
    /// The name that `rm_finitefieldscodes_error_kind_name` returns.
    c_name: &'static str,
    /// The class name in the ctypes layer.
    class: &'static str,
    /// The second base of the class (the first is `FiniteFieldsCodesError`).
    base: Base,
}

/// The error kinds in C status order, as in `python/pyrmathfinitefieldscodes/_errors.py`.
const KINDS: [Kind; 9] = [
    Kind {
        status: 1,
        c_name: "invalid_input",
        class: "InvalidInputError",
        base: Base::Value,
    },
    Kind {
        status: 2,
        c_name: "buffer_too_small",
        class: "BufferTooSmallError",
        base: Base::Value,
    },
    Kind {
        status: 3,
        c_name: "no_inverse",
        class: "NoInverseError",
        base: Base::Arithmetic,
    },
    Kind {
        status: 4,
        c_name: "no_value",
        class: "NoValueError",
        base: Base::Arithmetic,
    },
    Kind {
        status: 5,
        c_name: "overflow",
        class: "NumericOverflowError",
        base: Base::Arithmetic,
    },
    Kind {
        status: 6,
        c_name: "decoding_failure",
        class: "DecodingFailureError",
        base: Base::Arithmetic,
    },
    Kind {
        status: 7,
        c_name: "null_pointer",
        class: "NullPointerError",
        base: Base::Value,
    },
    Kind {
        status: 8,
        c_name: "panic",
        class: "PanicError",
        base: Base::Runtime,
    },
    Kind {
        status: 9,
        c_name: "unknown_error",
        class: "UnknownError",
        base: Base::Runtime,
    },
];

/// The name of the module, as Python sees it.
const MODULE: &str = "pyrmathfinitefieldscodes._native_pyo3";

/// Returns the C status, the field name and the reason of a core error, as the C layer
/// (`capi/src/lib.rs`, `fault_of`) gives them with no parameter position.
fn status_of(e: &Error) -> (i32, &'static str, String) {
    match *e {
        Error::InvalidInput { name, reason } => (1, name, reason.to_owned()),
        Error::BufferTooSmall { name, needed } => (2, name, format!("{needed} entries needed")),
        Error::NoInverse => (3, "", "no inverse".to_owned()),
        Error::NoValue { reason } => (4, "", reason.to_owned()),
        Error::Overflow { reason } => (5, "", reason.to_owned()),
        Error::DecodingFailure => (6, "", "no codeword within the correction radius".to_owned()),
        _ => (9, "", "unknown error".to_owned()),
    }
}

/// Returns the kind of a C status, or `None` for status 0 or an unknown low byte.
fn kind_of(status: i32) -> Option<&'static Kind> {
    KINDS.iter().find(|k| k.status == status & 255)
}

/// Returns the class of the kind `kind` from the module.
fn class_of<'py>(module: &Bound<'py, PyModule>, kind: &Kind) -> PyResult<Bound<'py, PyType>> {
    Ok(module.getattr(kind.class)?.cast_into::<PyType>()?)
}

/// Builds the exception instance of a nonzero C status with its field name and reason.
pub(crate) fn build<'py>(
    module: &Bound<'py, PyModule>,
    status: i32,
    name: &str,
    reason: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let Some(kind) = kind_of(status) else {
        return Err(PyValueError::new_err(format!(
            "status {status} is not an error status"
        )));
    };
    let class = class_of(module, kind)?;
    let error = class.call1((format!("{}: {name}: {reason}", kind.c_name),))?;
    error.setattr("status", status)?;
    error.setattr("kind", kind.status)?;
    error.setattr("kind_name", kind.c_name)?;
    error.setattr("name", name)?;
    error.setattr("reason", reason)?;
    let position = status >> 8;
    error.setattr(
        "position",
        if position == 0 {
            None
        } else {
            Some(position - 1)
        },
    )?;
    Ok(error)
}

/// Raises the exception of a nonzero C status, as `check` of the ctypes layer does.
#[pyfunction]
#[pyo3(pass_module, signature = (status, name = "", reason = ""))]
fn raise_status(
    module: &Bound<'_, PyModule>,
    status: i32,
    name: &str,
    reason: &str,
) -> PyResult<()> {
    if status == 0 {
        return Ok(());
    }
    Err(PyErr::from_value(build(module, status, name, reason)?))
}

/// Returns a sample core error of the variant `variant`
/// (`InvalidInput`, `BufferTooSmall`, `NoInverse`, `NoValue`, `Overflow`, `DecodingFailure`).
fn sample(variant: &str) -> PyResult<Error> {
    Ok(match variant {
        "InvalidInput" => Error::InvalidInput {
            name: "p",
            reason: "not prime",
        },
        "BufferTooSmall" => Error::BufferTooSmall {
            name: "out",
            needed: 4,
        },
        "NoInverse" => Error::NoInverse,
        "NoValue" => Error::NoValue { reason: "no bound" },
        "Overflow" => Error::Overflow {
            reason: "too large",
        },
        "DecodingFailure" => Error::DecodingFailure,
        _ => {
            return Err(PyValueError::new_err(format!(
                "unknown core error variant {variant}"
            )));
        }
    })
}

/// Raises the exception that a sample core error of the variant `variant` maps to.
#[pyfunction]
#[pyo3(pass_module)]
fn raise_core_error(module: &Bound<'_, PyModule>, variant: &str) -> PyResult<()> {
    let (status, name, reason) = status_of(&sample(variant)?);
    Err(PyErr::from_value(build(module, status, name, &reason)?))
}

/// Returns the C status of a sample core error of the variant `variant`.
#[pyfunction]
fn core_error_status(variant: &str) -> PyResult<i32> {
    Ok(status_of(&sample(variant)?).0)
}

/// Makes the class `name` with the bases `bases` and the docstring `doc`, in the module.
fn make_class<'py>(
    module: &Bound<'py, PyModule>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let py = module.py();
    let namespace = PyDict::new(py);
    namespace.set_item("__doc__", doc)?;
    namespace.set_item("__module__", MODULE)?;
    let class = py.get_type::<PyType>().call1((name, bases, namespace))?;
    module.add(name, &class)?;
    Ok(class)
}

/// The module initializer: adds the exception classes and the functions.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let exception = py.get_type::<pyo3::exceptions::PyException>();
    let root = make_class(
        module,
        "FiniteFieldsCodesError",
        &PyTuple::new(py, [exception])?,
        "A native failure with its status, position and caller-owned detail.",
    )?;
    let mut errors = Vec::with_capacity(KINDS.len());
    for kind in &KINDS {
        let base = match kind.base {
            Base::Value => py.get_type::<PyValueError>(),
            Base::Arithmetic => py.get_type::<pyo3::exceptions::PyArithmeticError>(),
            Base::Runtime => py.get_type::<pyo3::exceptions::PyRuntimeError>(),
        };
        let label = kind
            .class
            .trim_end_matches("Error")
            .replace("NumericOverflow", "Overflow");
        let bases = PyTuple::new(py, [root.clone(), base.into_any()])?;
        let class = make_class(
            module,
            kind.class,
            &bases,
            &format!("Native {label} failure."),
        )?;
        class.setattr("status_kind", kind.status)?;
        errors.push(class);
    }
    module.add("ERRORS", PyTuple::new(py, errors)?)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core_error, module)?)?;
    module.add_function(wrap_pyfunction!(core_error_status, module)?)?;
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    functions::add_all(module)?;
    codes::add_all(module)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Error, KINDS, kind_of, status_of};

    #[test]
    fn statuses_follow_the_c_layer() {
        let cases = [
            (
                Error::InvalidInput {
                    name: "p",
                    reason: "r",
                },
                1,
            ),
            (
                Error::BufferTooSmall {
                    name: "out",
                    needed: 2,
                },
                2,
            ),
            (Error::NoInverse, 3),
            (Error::NoValue { reason: "r" }, 4),
            (Error::Overflow { reason: "r" }, 5),
            (Error::DecodingFailure, 6),
        ];
        for (e, status) in cases {
            assert_eq!(status_of(&e).0, status);
        }
    }

    #[test]
    fn kinds_cover_every_status_once() {
        for (i, kind) in KINDS.iter().enumerate() {
            assert_eq!(usize::try_from(kind.status).ok(), Some(i + 1));
            assert_eq!(
                kind_of(kind.status | (3 << 8)).map(|k| k.class),
                Some(kind.class)
            );
        }
        assert!(kind_of(0).is_none());
        assert!(kind_of(10).is_none());
    }
}
