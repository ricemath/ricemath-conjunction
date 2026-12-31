// Copyright (c) 2026 Kevin J. Rice
//! The `PyO3` module `pyrmathconjunction._native_pyo3`.
//!
//! It defines the exception classes of `python/pyrmathconjunction/_errors.py` with the same names, base
//! classes, fields and status kinds, and maps each core [`Error`] to the class that the ctypes layer
//! raises for the same C status.

mod keep;

use pyo3::IntoPyObjectExt;
use pyo3::buffer::PyBuffer;
use pyo3::exceptions::{PyArithmeticError, PyException, PyRuntimeError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyFloat, PyTuple, PyType};
use ricemath_conjunction::{
    Approach, Cov3, Encounter, Error, Frame, PcMax, Principal2, State, alfano, approach, chan,
    distance3, encounter, foster, gauss2, normal, screen, square,
};
use ricemath_conjunction_capi::{
    RM_CONJUNCTION_INVALID_INPUT, RM_CONJUNCTION_NO_CONVERGENCE, RM_CONJUNCTION_NO_VALUE,
    RM_CONJUNCTION_NULL_POINTER, RM_CONJUNCTION_OK, RM_CONJUNCTION_PANIC,
    RM_CONJUNCTION_UNAVAILABLE, RM_CONJUNCTION_UNKNOWN_ERROR, error_code,
};

/// The full name of this module.
const MODULE: &str = "pyrmathconjunction._native_pyo3";

/// The name of the base class.
const BASE: &str = "ConjunctionError";

/// Each subclass: its name, its second (builtin) base, its status kind, and its doc line.
/// `UnknownError` has kind 6 and is also the class of every kind without an own class.
const CLASSES: [(&str, Builtin, i32, &str); 7] = [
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
        "UnavailableError",
        Builtin::Arithmetic,
        RM_CONJUNCTION_UNAVAILABLE,
        "No output has a finite linear uncertainty; the detail names the output and the reason.",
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
        RM_CONJUNCTION_UNAVAILABLE => "unavailable",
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

/// The fixed core errors of `raise_core_example`, with the C parameter names to locate inputs.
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
#[pyo3(name = "raise_status")]
fn raise_status(py: Python<'_>, status: i32, field: &str, reason: &str) -> PyResult<()> {
    Err(status_error(py, status, field, reason)?)
}

/// Raise the exception of one fixed core error; return the names of the examples if `which` is
/// not one of them.
#[pyfunction]
#[pyo3(name = "raise_core_example")]
fn raise_core_example(py: Python<'_>, which: &str) -> PyResult<Vec<&'static str>> {
    match EXAMPLES.iter().find(|(name, _, _)| *name == which) {
        Some((_, e, params)) => Err(core_error(py, e, params)?),
        None => Ok(EXAMPLES.iter().map(|(name, _, _)| *name).collect()),
    }
}

/// A float type of the core functions: `f64` for the plain form, `f32` for the `_f32` form.
trait Real: Copy + Send + for<'a, 'py> FromPyObject<'a, 'py> {
    /// The value as a Python float.
    fn to_f64(self) -> f64;
}

impl Real for f64 {
    fn to_f64(self) -> f64 {
        self
    }
}

impl Real for f32 {
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
}

/// The value stored as a C `double` or `float`: the extraction of `PyO3` narrows to `f32` with the
/// same cast that ctypes uses for a C float.
fn narrow<T: Real>(py: Python<'_>, x: f64) -> PyResult<T> {
    PyFloat::new(py, x)
        .extract::<T>()
        .map_err(|_| PyTypeError::new_err("cannot store the value"))
}

/// A scalar input: `float(obj)`, as the ctypes layer converts it.
fn value(obj: &Bound<'_, PyAny>) -> PyResult<f64> {
    obj.py().get_type::<PyFloat>().call1((obj,))?.extract()
}

/// The items of a struct input as the ctypes layer takes them: `dataclasses.astuple(obj)` for a
/// dataclass instance, else `tuple(obj)`.
fn items<'py>(obj: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyTuple>> {
    let py = obj.py();
    let dataclasses = py.import("dataclasses")?;
    let is_instance = dataclasses
        .call_method1("is_dataclass", (obj,))?
        .is_truthy()?
        && !obj.is_instance_of::<PyType>();
    let tuple = if is_instance {
        dataclasses.call_method1("astuple", (obj,))?
    } else {
        py.get_type::<PyTuple>().call1((obj,))?
    };
    Ok(tuple.cast_into::<PyTuple>()?)
}

/// The values of a one-dimensional buffer of C doubles or floats, or `None` if `obj` is no such
/// buffer. A buffer may be non-contiguous; `to_vec` copies it in index order.
fn buffer(obj: &Bound<'_, PyAny>) -> PyResult<Option<Vec<f64>>> {
    let py = obj.py();
    if let Some(b) = PyBuffer::<f64>::get(obj)
        .ok()
        .filter(|b| b.dimensions() == 1)
    {
        return b.to_vec(py).map(Some);
    }
    if let Some(b) = PyBuffer::<f32>::get(obj)
        .ok()
        .filter(|b| b.dimensions() == 1)
    {
        return Ok(Some(b.to_vec(py)?.into_iter().map(f64::from).collect()));
    }
    Ok(None)
}

/// A struct input of `N` scalar fields: too many items raise `TypeError`, missing items are 0, as
/// a ctypes struct does. Buffers of C doubles or floats are read through the buffer protocol.
fn flat<const N: usize>(obj: &Bound<'_, PyAny>) -> PyResult<[f64; N]> {
    let values = if let Some(v) = buffer(obj)? {
        v
    } else {
        let items = items(obj)?;
        if items.len() > N {
            return Err(PyTypeError::new_err("too many initializers"));
        }
        items
            .iter()
            .map(|x| x.extract::<f64>())
            .collect::<PyResult<Vec<f64>>>()?
    };
    if values.len() > N {
        return Err(PyTypeError::new_err("too many initializers"));
    }
    let mut out = [0.0; N];
    for (slot, x) in out.iter_mut().zip(values) {
        *slot = x;
    }
    Ok(out)
}

/// A state input: two tuples of at most three numbers, as a ctypes state struct takes them.
fn state(obj: &Bound<'_, PyAny>) -> PyResult<[[f64; 3]; 2]> {
    let items = items(obj)?;
    if items.len() > 2 {
        return Err(PyTypeError::new_err("too many initializers"));
    }
    let mut out = [[0.0; 3]; 2];
    for (slot, item) in out.iter_mut().zip(items.iter()) {
        let Ok(vector) = item.cast::<PyTuple>() else {
            let name = item.get_type().name()?;
            return Err(PyTypeError::new_err(format!(
                "expected a tuple of 3 numbers, got {name}"
            )));
        };
        if vector.len() > 3 {
            return Err(PyRuntimeError::new_err(
                "(array of 3) IndexError: invalid index",
            ));
        }
        for (s, x) in slot.iter_mut().zip(vector.iter()) {
            *s = x
                .extract::<f64>()
                .map_err(|e| PyRuntimeError::new_err(format!("(array of 3) {e}")))?;
        }
    }
    Ok(out)
}

/// Convert a Python input to a core input of one float type.
trait Input: Sized + Send {
    /// Read `obj` as the ctypes layer reads it.
    fn read(obj: &Bound<'_, PyAny>) -> PyResult<Self>;
}

/// Convert a core result to a Python value: a float, or a tuple equal to `dataclasses.astuple` of
/// the ctypes result.
trait Output {
    /// The Rust form of the Python value.
    type Out;
    /// Convert the result.
    fn out(self) -> Self::Out;
}

/// Three values as a tuple of Python floats.
fn t3<T: Real>(a: [T; 3]) -> (f64, f64, f64) {
    let [x, y, z] = a.map(Real::to_f64);
    (x, y, z)
}

/// Convert an array of `f64` to the float type `T`.
fn cast<T: Real + Default, const N: usize>(py: Python<'_>, a: [f64; N]) -> PyResult<[T; N]> {
    let mut out = [T::default(); N];
    for (slot, x) in out.iter_mut().zip(a) {
        *slot = narrow(py, x)?;
    }
    Ok(out)
}

/// The `Input` and `Output` conversions of one float type.
macro_rules! conversions {
    ($t:ty) => {
        impl Input for $t {
            fn read(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
                narrow(obj.py(), value(obj)?)
            }
        }
        impl Input for Vec<$t> {
            fn read(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
                items(obj)?
                    .iter()
                    .map(|x| narrow(obj.py(), value(&x)?))
                    .collect()
            }
        }
        impl Input for [[$t; 6]; 6] {
            fn read(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
                let values = <Vec<$t> as Input>::read(obj)?;
                if values.len() != 36 {
                    return Err(PyValueError::new_err(
                        "covariance must contain exactly 36 row-major values",
                    ));
                }
                let mut out = [[0.0; 6]; 6];
                for (slot, x) in out.iter_mut().flatten().zip(values) {
                    *slot = x;
                }
                Ok(out)
            }
        }
        impl Output for ricemath_conjunction::monte_carlo::MonteCarlo<$t> {
            type Out = (usize, usize, f64, f64, f64);
            fn out(self) -> Self::Out {
                let [lo, hi] = self.interval;
                (
                    self.hits,
                    self.samples,
                    self.pc.to_f64(),
                    lo.to_f64(),
                    hi.to_f64(),
                )
            }
        }
        impl Input for State<$t> {
            fn read(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
                let [r, v] = state(obj)?;
                Ok(Self {
                    r: cast(obj.py(), r)?,
                    v: cast(obj.py(), v)?,
                })
            }
        }
        impl Input for Cov3<$t> {
            fn read(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
                let [xx, xy, xz, yy, yz, zz] = cast(obj.py(), flat::<6>(obj)?)?;
                Ok(Self {
                    xx,
                    xy,
                    xz,
                    yy,
                    yz,
                    zz,
                })
            }
        }
        impl Input for Encounter<$t> {
            fn read(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
                let [xm, zm, sxx, sxz, szz] = cast(obj.py(), flat::<5>(obj)?)?;
                Ok(Self {
                    xm,
                    zm,
                    sxx,
                    sxz,
                    szz,
                })
            }
        }
        impl Input for [$t; 3] {
            fn read(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
                cast(obj.py(), flat::<3>(obj)?)
            }
        }
        impl Output for $t {
            type Out = f64;
            fn out(self) -> f64 {
                self.to_f64()
            }
        }
        impl Output for [$t; 2] {
            type Out = (f64, f64);
            fn out(self) -> (f64, f64) {
                let [lo, hi] = self.map(Real::to_f64);
                (lo, hi)
            }
        }
        impl Output for [$t; 3] {
            type Out = (f64, f64, f64);
            fn out(self) -> (f64, f64, f64) {
                t3(self)
            }
        }
        impl Output for State<$t> {
            type Out = ((f64, f64, f64), (f64, f64, f64));
            fn out(self) -> Self::Out {
                (t3(self.r), t3(self.v))
            }
        }
        impl Output for Frame<$t> {
            type Out = ((f64, f64, f64), (f64, f64, f64), (f64, f64, f64));
            fn out(self) -> Self::Out {
                (t3(self.x), t3(self.y), t3(self.z))
            }
        }
        impl Output for Approach<$t> {
            type Out = (f64, f64, f64);
            fn out(self) -> Self::Out {
                t3([self.t, self.miss, self.speed])
            }
        }
        impl Output for Principal2<$t> {
            type Out = (f64, f64, f64);
            fn out(self) -> Self::Out {
                t3([self.var_major, self.var_minor, self.angle])
            }
        }
        impl Output for PcMax<$t> {
            type Out = (f64, f64);
            fn out(self) -> Self::Out {
                [self.pc, self.k].out()
            }
        }
        impl Output for Cov3<$t> {
            type Out = (f64, f64, f64, f64, f64, f64);
            fn out(self) -> Self::Out {
                let (xx, xy, xz) = t3([self.xx, self.xy, self.xz]);
                let (yy, yz, zz) = t3([self.yy, self.yz, self.zz]);
                (xx, xy, xz, yy, yz, zz)
            }
        }
        impl Output for Encounter<$t> {
            type Out = (f64, f64, f64, f64, f64);
            fn out(self) -> Self::Out {
                let (xm, zm, sxx) = t3([self.xm, self.zm, self.sxx]);
                (xm, zm, sxx, self.sxz.to_f64(), self.szz.to_f64())
            }
        }
    };
}

conversions!(f64);
conversions!(f32);

/// One Python function: read the inputs, run the core function without the GIL, map an error to
/// the class the ctypes layer raises for the same C status.
macro_rules! function {
    ($name:ident, $t:ty, approach::encounter_plane_rtn, $s1:ident, $s2:ident, $c1:ident, $c2:ident) => {
        #[doc = "RTN encounter with the owning covariance argument retained in error details."]
        #[pyfunction]
        #[pyo3(signature = ($s1, $s2, $c1, $c2))]
        fn $name(
            py: Python<'_>,
            $s1: &Bound<'_, PyAny>,
            $s2: &Bound<'_, PyAny>,
            $c1: &Bound<'_, PyAny>,
            $c2: &Bound<'_, PyAny>,
        ) -> PyResult<Py<PyAny>> {
            let $s1 = Input::read($s1)?;
            let $s2 = Input::read($s2)?;
            let $c1: Cov3<$t> = Input::read($c1)?;
            let $c2 = Input::read($c2)?;
            // The nested rotation reports field c; preserve that field and locate its owner.
            let first_valid = [$c1.xx, $c1.xy, $c1.xz, $c1.yy, $c1.yz, $c1.zz]
                .into_iter()
                .all(ricemath_conjunction::Float::is_finite)
                && [$c1.xx, $c1.yy, $c1.zz].into_iter().all(|v| v >= 0.0);
            match py.detach(|| approach::encounter_plane_rtn::<$t>($s1, $s2, $c1, $c2)) {
                Ok(result) => result.out().into_py_any(py),
                Err(e) => {
                    let params: &[&str] = if matches!(e, Error::InvalidInput { name: "c", .. }) {
                        if first_valid {
                            &["s1", "s2", "c1_rtn", "c", "out"]
                        } else {
                            &["s1", "s2", "c", "c2_rtn", "out"]
                        }
                    } else {
                        &["s1", "s2", "c1_rtn", "c2_rtn", "out"]
                    };
                    Err(core_error(py, &e, params)?)
                }
            }
        }
    };
    ($name:ident, $t:ty, $module:ident :: $core:ident, $($arg:ident),+) => {
        #[doc = concat!("`", stringify!($module), "::", stringify!($core), "` for `", stringify!($t), "`, as the ctypes function `", stringify!($name), "`.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),+))]
        fn $name(py: Python<'_>, $($arg: &Bound<'_, PyAny>),+) -> PyResult<Py<PyAny>> {
            $(let $arg = Input::read($arg)?;)+
            match py.detach(|| $module::$core::<$t>($($arg),+)) {
                Ok(result) => result.out().into_py_any(py),
                Err(e) => {
                    let params: &[&str] = if stringify!($core) == "pc_monte_carlo" {
                        &["relative", "covariance", "r", "normals", "normals_len", "alpha", "out"]
                    } else {
                        &[$(stringify!($arg),)+ "out"]
                    };
                    Err(core_error(py, &e, params)?)
                },
            }
        }
    };
}

/// Every public function, grouped by source module: the f64 and the f32 form of each, and the
/// function that adds them all to the module.
macro_rules! functions {
    ($($module:ident { $($wide:ident, $narrow:ident ($($arg:ident),+);)+ })+) => {
        $($(
            function!($wide, f64, $module::$wide, $($arg),+);
            function!($narrow, f32, $module::$wide, $($arg),+);
        )+)+

        /// Add every public function to the module.
        fn add_functions(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $($(
                m.add_function(wrap_pyfunction!($wide, m)?)?;
                m.add_function(wrap_pyfunction!($narrow, m)?)?;
            )+)+
            Ok(())
        }
    };
}

/// Accept owned draws so the wrapper can release the Python lock during sampling.
mod sampling {
    use ricemath_conjunction::{
        Error, Float, State,
        monte_carlo::{self, MonteCarlo},
    };

    pub(super) fn pc_monte_carlo<T: Float>(
        relative: State<T>,
        covariance: [[T; 6]; 6],
        r: T,
        normals: Vec<T>,
        alpha: T,
    ) -> Result<MonteCarlo<T>, Error> {
        let normals = normals.into_boxed_slice();
        monte_carlo::pc_monte_carlo(relative, covariance, r, &normals, alpha)
    }
}

functions! {
    sampling {
        pc_monte_carlo, pc_monte_carlo_f32 (relative, covariance, r, normals, alpha);
    }
    approach {
        closest_approach, closest_approach_f32 (s1, s2);
        encounter_frame, encounter_frame_f32 (s1, s2);
        rtn_frame, rtn_frame_f32 (s);
        cov_rtn_to_inertial, cov_rtn_to_inertial_f32 (s, c);
        cov_inertial_to_rtn, cov_inertial_to_rtn_f32 (s, c);
        encounter_plane_rtn, encounter_plane_rtn_f32 (s1, s2, c1_rtn, c2_rtn);
        relative_state_rtn, relative_state_rtn_f32 (s1, s2);
        miss_vector_rtn, miss_vector_rtn_f32 (s1, s2);
    }
    encounter {
        encounter_plane, encounter_plane_f32 (s1, s2, c1, c2);
    }
    gauss2 {
        principal_2d, principal_2d_f32 (sxx, sxy, syy);
        mahalanobis_2d, mahalanobis_2d_f32 (e);
        pc_small_radius, pc_small_radius_f32 (e, r);
    }
    normal {
        normal_interval, normal_interval_f32 (lo, hi);
        normal_centred, normal_centred_f32 (centre, half);
        normal_upper_tail, normal_upper_tail_f32 (x);
        normal_upper_quantile, normal_upper_quantile_f32 (q);
        normal_quantile, normal_quantile_f32 (p);
    }
    distance3 {
        mahalanobis_3d, mahalanobis_3d_f32 (r1, r2, c1, c2);
        mahalanobis_3d_combined, mahalanobis_3d_combined_f32 (r, c);
        mahalanobis_3d_tail, mahalanobis_3d_tail_f32 (d);
    }
    foster {
        pc_foster, pc_foster_f32 (e, r);
    }
    chan {
        pc_chan, pc_chan_f32 (e, r);
    }
    square {
        pc_equal_area_square, pc_equal_area_square_f32 (e, r);
    }
    alfano {
        pc_max_small_radius, pc_max_small_radius_f32 (e, r);
        pc_orientation_bounds, pc_orientation_bounds_f32 (e, r);
        pc_max_major_axis, pc_max_major_axis_f32 (e, r);
        pc_max_orientation_scale, pc_max_orientation_scale_f32 (e, r);
        pc_small_radius_scaled, pc_small_radius_scaled_f32 (e, r, k);
        pc_dilution_scales, pc_dilution_scales_f32 (e, r, threshold);
    }
    screen {
        apsis_gap, apsis_gap_f32 (a1, e1, a2, e2);
        encounter_duration, encounter_duration_f32 (miss, speed, d);
        ellipsoid_entry_exit, ellipsoid_entry_exit_f32 (dr, dv, axes);
        ellipsoid_duration, ellipsoid_duration_f32 (dr, dv, axes);
    }
}

/// The module `pyrmathconjunction._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let all = types(py)?;
    m.add(BASE, all.get_item(0)?)?;
    for (at, (name, _, _, _)) in CLASSES.iter().enumerate() {
        m.add(*name, all.get_item(at + 1)?)?;
    }
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core_example, m)?)?;
    add_functions(m)
}
