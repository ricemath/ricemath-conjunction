//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments (a struct argument field by field, in the order of its
//! fields), and computes nothing before they pass. The first input that fails is the name in the
//! error. A row module writes a check that is not here with [`invalid`], for example
//! `if !(miss.is_finite() && miss >= T::ZERO) { return Err(invalid("miss", "must be finite and at
//! least 0")); }`.

use core::fmt;

use crate::float::Float;
use crate::types::{Encounter, State};

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: `NaN`, infinite, or outside its domain (for example a hard-body
    /// radius that is not greater than 0, or a covariance that is not positive definite).
    InvalidInput {
        /// The name of the argument (for example `"r"`, `"lo"`), of the struct argument (`"s1"`,
        /// `"c2"`), or of the field of an [`Encounter`] (`"xm"`, `"sxz"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example the time
    /// of closest approach of two states with the same velocity, or a result above the largest
    /// value of the type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
    /// An iteration did not meet its stop rule within its step limit.
    NoConvergence {
        /// Which iteration.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error of the input `name`: [`Error::InvalidInput`] with `reason`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error of valid inputs without a value: [`Error::NoValue`] with `reason`.
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that `v` is finite and greater than 0 (a radius, a speed, a variance).
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Checks that `v` is finite and at least 0.
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and at least 0"))
    }
}

/// Checks the six parts of a state: all finite (the name is `"s1"` or `"s2"`).
pub(crate) fn check_state<T: Float>(name: &'static str, s: &State<T>) -> Result<(), Error> {
    let [rx, ry, rz] = s.r;
    let [vx, vy, vz] = s.v;
    for v in [rx, ry, rz, vx, vy, vz] {
        check_finite(name, v)?;
    }
    Ok(())
}

/// Checks an [`Encounter`] in the order of its fields: `xm` and `zm` finite; `sxx` finite and
/// greater than 0; `sxz` finite; `szz` finite and greater than 0; then the determinant
/// `sxx szz - sxz sxz` (in this operation order, in `T`) greater than 0, else the name `"sxz"`
/// (the covariance is not positive definite).
pub(crate) fn check_encounter<T: Float>(e: &Encounter<T>) -> Result<(), Error> {
    check_finite("xm", e.xm)?;
    check_finite("zm", e.zm)?;
    check_positive("sxx", e.sxx)?;
    check_finite("sxz", e.sxz)?;
    check_positive("szz", e.szz)?;
    if e.sxx * e.szz - e.sxz * e.sxz > T::ZERO {
        Ok(())
    } else {
        Err(invalid("sxz", "the covariance must be positive definite"))
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (design point C3: a result above
/// the largest value of the type).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(no_value("the result is not a finite value of the type"))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_encounter, check_finite, check_non_negative, check_positive, check_state,
        invalid, no_value, value,
    };
    use crate::types::{Encounter, State};

    #[test]
    fn scalar_checks() {
        assert_eq!(check_finite("m", -1e300_f64), Ok(()));
        assert!(matches!(
            check_finite("m", f32::NAN),
            Err(Error::InvalidInput { name: "m", .. })
        ));
        assert_eq!(check_positive("r", f64::MIN_POSITIVE), Ok(()));
        for bad in [0.0_f64, -1.0, f64::NAN, f64::INFINITY] {
            assert!(check_positive("r", bad).is_err());
        }
        assert_eq!(check_non_negative("d", 0.0_f32), Ok(()));
        for bad in [-1e-30_f32, f32::NAN, f32::INFINITY] {
            assert!(check_non_negative("d", bad).is_err());
        }
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
        assert_eq!(
            invalid("a", "b"),
            Error::InvalidInput {
                name: "a",
                reason: "b"
            }
        );
        assert_eq!(no_value("c"), Error::NoValue { reason: "c" });
    }

    #[test]
    fn struct_checks() {
        let s = State {
            r: [1.0_f64, 2.0, 3.0],
            v: [0.0, f64::NAN, 0.0],
        };
        assert!(matches!(
            check_state("s2", &s),
            Err(Error::InvalidInput { name: "s2", .. })
        ));
        let good = State {
            r: [1.0_f64, 2.0, 3.0],
            v: [0.0, 1.0, 0.0],
        };
        assert_eq!(check_state("s1", &good), Ok(()));
        let e = Encounter {
            xm: 1.0_f64,
            zm: 0.0,
            sxx: 1.0,
            sxz: 0.5,
            szz: 1.0,
        };
        assert_eq!(check_encounter(&e), Ok(()));
        let singular = Encounter { sxz: 1.0, ..e };
        assert!(matches!(
            check_encounter(&singular),
            Err(Error::InvalidInput { name: "sxz", .. })
        ));
        let bad_x = Encounter {
            xm: f64::NAN,
            ..singular
        };
        assert!(matches!(
            check_encounter(&bad_x),
            Err(Error::InvalidInput { name: "xm", .. })
        ));
        let bad_z = Encounter { szz: 0.0, ..e };
        assert!(matches!(
            check_encounter(&bad_z),
            Err(Error::InvalidInput { name: "szz", .. })
        ));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "r",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input r: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
