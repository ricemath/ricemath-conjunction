// Copyright (c) 2026 Kevin J. Rice
//! The `PyO3` module `pyrmconjunction._native_pyo3`.
//!
//! It defines the exception classes of `python/pyrmconjunction/_errors.py` with the same names, base
//! classes, fields and status kinds, and maps each core [`Error`] to the class that the ctypes layer
//! raises for the same C status.

use pyo3::exceptions::{PyArithmeticError, PyException, PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_conjunction::Error;
use ricemath_conjunction_capi::{
    RM_CONJUNCTION_INVALID_INPUT, RM_CONJUNCTION_NO_CONVERGENCE, RM_CONJUNCTION_NO_VALUE,
    RM_CONJUNCTION_NULL_POINTER, RM_CONJUNCTION_OK, RM_CONJUNCTION_PANIC,
    RM_CONJUNCTION_UNKNOWN_ERROR, error_code,
};

/// The full name of this module.
const MODULE: &str = "pyrmconjunction._native_pyo3";

/// The name of the base class.
const BASE: &str = "ConjunctionError";

/// Each subclass: its name, its second (builtin) base, its status kind, and its doc line.
/// `UnknownError` has kind 6 and is also the class of every kind without an own class.
const CLASSES: [(&str, Builtin, i32, &str); 6] = [
    (
        "InvalidInputError",
        Builtin::Value,
        RM_CONJUNCTION_INVALID_INPUT,
        "An input is invalid.",
    ),
    (
        "NoValueError",
        Builtin::Arithmetic,
        RM_CONJUNCTION_NO_VALUE,
        "The inputs have no value for the function.",
    ),
    (
        "NoConvergenceError",
        Builtin::Arithmetic,
        RM_CONJUNCTION_NO_CONVERGENCE,
        "A numeric method did not converge.",
    ),
    (
        "NullPointerError",
        Builtin::Value,
        RM_CONJUNCTION_NULL_POINTER,
        "A pointer is null.",
    ),
    (
        "PanicError",
        Builtin::Runtime,
        RM_CONJUNCTION_PANIC,
        "The library had an internal error.",
    ),
    (
        "UnknownError",
        Builtin::Runtime,
        RM_CONJUNCTION_UNKNOWN_ERROR,
        "The status kind is not known.",
    ),
];

/// The numeric detail fields; this module has no numeric details, so each is `None`.
const NUMBERS: [&str; 5] = [
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
];

/// The builtin exception that a subclass also derives from.
#[derive(Clone, Copy, Debug)]
enum Builtin {
    /// `ValueError`.
    Value,
    /// `ArithmeticError`.
    Arithmetic,
    /// `RuntimeError`.
    Runtime,
}

impl Builtin {
    fn class(self, py: Python<'_>) -> Bound<'_, PyType> {
        match self {
            Self::Value => py.get_type::<PyValueError>(),
            Self::Arithmetic => py.get_type::<PyArithmeticError>(),
            Self::Runtime => py.get_type::<PyRuntimeError>(),
        }
    }
}

/// The base class and the six subclasses, made once per interpreter.
static TYPES: PyOnceLock<Py<PyTuple>> = PyOnceLock::new();

/// Make one class with `type(name, bases, {"__module__": ..., "__doc__": ...})`.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: Bound<'py, PyTuple>,
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item("__doc__", doc)?;
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// The base class followed by the classes of `CLASSES`, in that order.
fn types(py: Python<'_>) -> PyResult<&Bound<'_, PyTuple>> {
    TYPES
        .get_or_try_init(py, || {
            let exception = py.get_type::<PyException>();
            let base = make_class(
                py,
                BASE,
                PyTuple::new(py, [exception])?,
                "A failed call; the fields come from the status code and the detail.",
            )?;
            let mut all = vec![base.clone()];
            for (name, builtin, _, doc) in CLASSES {
                let bases = PyTuple::new(py, [base.clone(), builtin.class(py).into_any()])?;
                all.push(make_class(py, name, bases, doc)?);
            }
            Ok(PyTuple::new(py, all)?.unbind())
        })
        .map(|t| t.bind(py))
}

/// The status kind (low byte) of a full status code.
const fn kind_of(status: i32) -> i32 {
    status & 255
}

/// The kind name of a full status code, as the C library names it.
const fn kind_name(status: i32) -> &'static str {
    match kind_of(status) {
        RM_CONJUNCTION_OK => "ok",
        RM_CONJUNCTION_INVALID_INPUT => "invalid_input",
        RM_CONJUNCTION_NO_VALUE => "no_value",
        RM_CONJUNCTION_NO_CONVERGENCE => "no_convergence",
        RM_CONJUNCTION_NULL_POINTER => "null_pointer",
        RM_CONJUNCTION_PANIC => "panic",
        RM_CONJUNCTION_UNKNOWN_ERROR => "unknown_error",
        _ => "unknown",
    }
}

/// The class of a status: the class of its kind, or `UnknownError` (as the ctypes layer does).
fn class_of(py: Python<'_>, status: i32) -> PyResult<Bound<'_, PyAny>> {
    let all = types(py)?;
    let kind = kind_of(status);
    let at = CLASSES
        .iter()
        .position(|(_, _, k, _)| *k == kind && kind != RM_CONJUNCTION_UNKNOWN_ERROR)
        .unwrap_or(CLASSES.len() - 1);
    all.get_item(at + 1)
}

/// The exception for a full C status with its field name and reason, with the same fields and
/// message as the ctypes layer gives for that status.
fn status_error(py: Python<'_>, status: i32, field: &str, reason: &str) -> PyResult<PyErr> {
    let name = kind_name(status);
    let value = class_of(py, status)?.call1((format!("{name}: {field}: {reason}"),))?;
    value.setattr("status", status)?;
    value.setattr("kind", kind_of(status))?;
    value.setattr("kind_name", name)?;
    value.setattr("name", field)?;
    value.setattr("reason", reason)?;
    let position = status >> 8;
    value.setattr("position", (position != 0).then(|| position - 1))?;
    for number in NUMBERS {
        value.setattr(number, py.None())?;
    }
    Ok(PyErr::from_value(value))
}

/// Map a core error to the exception the ctypes layer raises for the same C status. `params` are
/// the C parameter names, used to find the argument position of an invalid input.
///
/// # Errors
///
/// Returns the error of Python if it cannot make the classes or the exception value.
pub fn core_error(py: Python<'_>, e: &Error, params: &[&str]) -> PyResult<PyErr> {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    status_error(py, error_code(e, params), field, reason)
}

/// The fixed core errors of `_raise_core_example`, with the C parameter names to locate inputs.
const EXAMPLES: [(&str, Error, &[&str]); 4] = [
    (
        "invalid_input",
        Error::InvalidInput {
            name: "r",
            reason: "must be greater than 0",
        },
        &["s1", "r"],
    ),
    (
        "invalid_input_unplaced",
        Error::InvalidInput {
            name: "lo",
            reason: "must be finite",
        },
        &[],
    ),
    (
        "no_value",
        Error::NoValue {
            reason: "the relative velocity is zero",
        },
        &[],
    ),
    (
        "no_convergence",
        Error::NoConvergence {
            reason: "the series did not converge",
        },
        &[],
    ),
];

/// Raise the exception of a full C status with its field name and reason.
#[pyfunction]
#[pyo3(name = "_raise_status")]
fn raise_status(py: Python<'_>, status: i32, field: &str, reason: &str) -> PyResult<()> {
    Err(status_error(py, status, field, reason)?)
}

/// Raise the exception of one fixed core error; return the names of the examples if `which` is
/// not one of them.
#[pyfunction]
#[pyo3(name = "_raise_core_example")]
fn raise_core_example(py: Python<'_>, which: &str) -> PyResult<Vec<&'static str>> {
    match EXAMPLES.iter().find(|(name, _, _)| *name == which) {
        Some((_, e, params)) => Err(core_error(py, e, params)?),
        None => Ok(EXAMPLES.iter().map(|(name, _, _)| *name).collect()),
    }
}

/// The module `pyrmconjunction._native_pyo3`.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let all = types(py)?;
    m.add(BASE, all.get_item(0)?)?;
    for (at, (name, _, _, _)) in CLASSES.iter().enumerate() {
        m.add(*name, all.get_item(at + 1)?)?;
    }
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core_example, m)?)?;
    Ok(())
}
