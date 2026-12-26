# Copyright (c) 2026 Kevin J. Rice
"""Load the C library and describe its structs and prototypes with ctypes."""

import ctypes
import importlib.util
import os
import sys
from pathlib import Path

MONTE_CARLO_DOC = """Estimate collision probability from supplied standard normal draws.

    relative: State in L and L/t. covariance: 36 row-major entries ordered
    (rx, ry, rz, vx, vy, vz), with blocks in L^2, L^2/t and L^2/t^2.
    r: positive radius in L. normals: nonempty flat sequence, six finite
    dimensionless standard normal values per sample. alpha: dimensionless
    failure probability strictly between zero and one. No RNG is used.
    Returns MonteCarlo(hits, samples, pc, lo, hi); counts are integers and
    probability and conservative confidence bounds are dimensionless.
    Independent draws are required for the coverage guarantee.
    Raises InvalidInputError naming relative, covariance, r, normals or alpha;
    NoValueError reports unrepresentable arithmetic. Wrong covariance length
    raises ValueError before entering native code.
    """

ENV = "RICEMATH_CONJUNCTION_LIB"
ROOT = Path(__file__).resolve().parents[2]

# Struct kinds: field name and array length (None for a scalar), in C order.
STRUCTS = {
    "state": (("r", 3), ("v", 3)),
    "cov3": tuple((n, None) for n in ("xx", "xy", "xz", "yy", "yz", "zz")),
    "approach": tuple((n, None) for n in ("t", "miss", "speed")),
    "frame": (("x", 3), ("y", 3), ("z", 3)),
    "encounter": tuple((n, None) for n in ("xm", "zm", "sxx", "sxz", "szz")),
    "principal2": tuple((n, None) for n in ("var_major", "var_minor", "angle")),
    "pc_max": (("pc", None), ("k", None)),
    "pair": (("lo", None), ("hi", None)),
    "monte_carlo": tuple((n, None) for n in ("hits", "samples", "pc", "lo", "hi")),
    "vec3": tuple((n, None) for n in ("x", "y", "z")),
}

# Every C function in the export order of capi/src/lib.rs: "name: inputs -> result".
PROTOTYPES = tuple(
    (name, tuple(ins.split()), out)
    for name, ins, out in (
        (line.split(":")[0], *line.split(":")[1].split("->"))
        for line in (
            "closest_approach: state state -> approach",
            "encounter_frame: state state -> frame",
            "rtn_frame: state -> frame",
            "cov_rtn_to_inertial: state cov3 -> cov3",
            "cov_inertial_to_rtn: state cov3 -> cov3",
            "encounter_plane: state state cov3 cov3 -> encounter",
            "principal_2d: value value value -> principal2",
            "mahalanobis_2d: encounter -> value",
            "pc_small_radius: encounter value -> value",
            "normal_interval: value value -> value",
            "normal_centred: value value -> value",
            "pc_foster: encounter value -> value",
            "pc_chan: encounter value -> value",
            "pc_equal_area_square: encounter value -> value",
            "pc_max_small_radius: encounter value -> pc_max",
            "apsis_gap: value value value value -> value",
            "encounter_duration: value value value -> value",
            "pc_orientation_bounds: encounter value -> pair",
            "pc_max_major_axis: encounter value -> pc_max",
            "pc_max_orientation_scale: encounter value -> pc_max",
            "pc_small_radius_scaled: encounter value value -> value",
            "pc_dilution_scales: encounter value value -> pair",
            "normal_upper_tail: value -> value",
            "normal_upper_quantile: value -> value",
            "normal_quantile: value -> value",
            "ellipsoid_entry_exit: vec3 vec3 vec3 -> pair",
            "ellipsoid_duration: vec3 vec3 vec3 -> value",
            "encounter_plane_rtn: state state cov3 cov3 -> encounter",
            "relative_state_rtn: state state -> state",
            "miss_vector_rtn: state state -> vec3",
            "mahalanobis_3d: vec3 vec3 cov3 cov3 -> value",
            "mahalanobis_3d_combined: vec3 cov3 -> value",
            "mahalanobis_3d_tail: value -> value",
            "pc_monte_carlo: state matrix6 value normals value -> monte_carlo",
        )
    )
)
PROTOTYPES = tuple((n, i, o.strip()) for n, i, o in PROTOTYPES)
FIXED = ("rm_conjunction_error_kind", "rm_conjunction_error_kind_name", "rm_conjunction_version")


class LibraryNotFoundError(OSError):
    """The C library file is in neither of the two places that are searched."""


class Detail(ctypes.Structure):
    """Mirror of rm_conjunction_error_detail."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


def _struct(kind: str, scalar: type) -> type:
    fields = tuple(
        (
            n,
            ctypes.c_uint64
            if kind == "monte_carlo" and n in {"hits", "samples"}
            else scalar
            if k is None
            else scalar * k,
        )
        for n, k in STRUCTS[kind]
    )
    return type(f"C_{kind}", (ctypes.Structure,), {"_fields_": fields})


# C types by (kind, is_f32); "value" is the scalar itself.
CTYPES = {
    (kind, f32): (scalar if kind == "value" else _struct(kind, scalar))
    for f32, scalar in ((False, ctypes.c_double), (True, ctypes.c_float))
    for kind in ("value", *STRUCTS)
}


def _library_name() -> str:
    if sys.platform == "win32":
        return "ricemath_conjunction_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_conjunction_capi.dylib"
    return "libricemath_conjunction_capi.so"


def _library_path() -> Path:
    return ROOT / "target" / "release" / _library_name()


def _bundled_path() -> Path:
    return Path(__file__).resolve().parent / "_lib" / _library_name()


def _module_path() -> Path | None:
    """Return the file of the pyo3 module, found without an import; it exports the C functions."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    if spec is None or not spec.origin:
        return None
    return Path(spec.origin)


def load() -> ctypes.CDLL:
    """Return the C library with every prototype set."""
    given = os.environ.get(ENV)
    bundled = _bundled_path()
    default = _library_path()
    module = _module_path()
    if given:
        path = Path(given)
    elif bundled.is_file():
        path = bundled
    elif default.is_file():
        path = default
    elif module is not None:
        path = module
    else:
        path = default
    if not path.is_file():
        message = (
            f"C library not found: {ENV}={given!r}; installed wheel: {bundled}; "
            f"checkout: {default}; pyo3 module file: {module}"
        )
        raise LibraryNotFoundError(message)
    lib = ctypes.CDLL(str(path))
    for name, inputs, result in PROTOTYPES:
        for f32 in (False, True):
            function = getattr(lib, f"rm_conjunction_{name}{'_f32' if f32 else ''}")
            args = [
                ctypes.POINTER(CTYPES["value", f32])
                if kind in {"matrix6", "normals"}
                else CTYPES[kind, f32]
                if kind == "value"
                else ctypes.POINTER(CTYPES[kind, f32])
                for kind in inputs
            ]
            if name == "pc_monte_carlo":
                args.insert(4, ctypes.c_uint64)
            args += [ctypes.POINTER(CTYPES[result, f32]), ctypes.POINTER(Detail)]
            function.argtypes = args
            function.restype = ctypes.c_int32
    lib.rm_conjunction_error_kind.argtypes = [ctypes.c_int32]
    lib.rm_conjunction_error_kind.restype = ctypes.c_int32
    lib.rm_conjunction_error_kind_name.argtypes = [ctypes.c_int32]
    lib.rm_conjunction_error_kind_name.restype = ctypes.c_char_p
    lib.rm_conjunction_version.argtypes = []
    lib.rm_conjunction_version.restype = ctypes.c_char_p
    return lib


def __getattr__(name: str) -> object:
    """Load the C library on first use of LIB, so that the pyo3 route never needs it."""
    if name == "LIB":
        lib = load()
        globals()["LIB"] = lib
        return lib
    message = f"module {__name__!r} has no attribute {name!r}"
    raise AttributeError(message)
