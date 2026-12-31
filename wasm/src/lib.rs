//! WebAssembly module with a plain C ABI for conjunction geometry (no import, no wasm-bindgen).
//!
//! The host writes the argument list (f64 values) into the module memory, calls a numbered
//! function and reads the result list. The `f32` call rounds each argument to `f32` first.
//! Lengths use L and times use t, as in the core crate.

use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_conjunction::uncertain::{
    Propagated, Unavailable, Uncertain, UncertainError, WarningKind,
};
use ricemath_conjunction::uncertain_geometry::{self as geometry, Multi};
use ricemath_conjunction::{
    Approach, Cov3, Encounter, Float, Frame, PcMax, Principal2, State, alfano, approach, chan,
    distance3, encounter, foster, gauss2, monte_carlo, normal, screen, square,
};
use ricemath_conjunction_capi::{
    RmConjunctionErrorDetail, fault_of, rm_conjunction_error_kind_name, rm_conjunction_version,
};

/// The status of a call with a wrong argument count, an unknown number or a list that is too long.
pub const RM_CONJUNCTION_WASM_BAD_CALL: i32 = 100;
/// The longest argument list, in values.
pub const MAX_VALUES: usize = 16_777_216;
/// The names of the functions; the index is the function number. Numbers 0 to 16 are the
/// `capi/` exports in their source order; numbers 17 to 33 are the core functions that have no
/// C export yet, in the order of the rows of the chain.
pub const FUNCTION_NAMES: [&CStr; 34] = [
    c"closest_approach",
    c"encounter_frame",
    c"rtn_frame",
    c"cov_rtn_to_inertial",
    c"cov_inertial_to_rtn",
    c"encounter_plane",
    c"principal_2d",
    c"mahalanobis_2d",
    c"pc_small_radius",
    c"normal_interval",
    c"normal_centred",
    c"pc_foster",
    c"pc_chan",
    c"pc_equal_area_square",
    c"pc_max_small_radius",
    c"apsis_gap",
    c"encounter_duration",
    c"pc_orientation_bounds",
    c"pc_max_major_axis",
    c"pc_max_orientation_scale",
    c"pc_small_radius_scaled",
    c"pc_dilution_scales",
    c"normal_upper_tail",
    c"normal_upper_quantile",
    c"normal_quantile",
    c"ellipsoid_entry_exit",
    c"ellipsoid_duration",
    c"encounter_plane_rtn",
    c"relative_state_rtn",
    c"miss_vector_rtn",
    c"pc_monte_carlo",
    c"mahalanobis_3d",
    c"mahalanobis_3d_combined",
    c"mahalanobis_3d_tail",
];
const E: &[&str] = &["e", "r", "out"];
const SS: &[&str] = &["s1", "s2", "out"];
const S: &[&str] = &["s", "out"];
const SC: &[&str] = &["s", "c", "out"];
const V: &[&str] = &["dr", "dv", "axes", "out"];
// The names of the inputs of each function, for the position in an error code.
const PARAMS: [&[&str]; 34] = [
    SS,
    SS,
    S,
    SC,
    SC,
    &["s1", "s2", "c1", "c2", "out"],
    &["sxx", "sxy", "syy", "out"],
    &["e", "out"],
    E,
    &["lo", "hi", "out"],
    &["centre", "half", "out"],
    E,
    E,
    E,
    E,
    &["a1", "e1", "a2", "e2", "out"],
    &["miss", "speed", "d", "out"],
    E,
    E,
    E,
    &["e", "r", "k", "out"],
    &["e", "r", "threshold", "out"],
    &["x", "out"],
    &["q", "out"],
    &["p", "out"],
    V,
    V,
    &["s1", "s2", "c1_rtn", "c2_rtn", "out"],
    SS,
    SS,
    &["relative", "covariance", "r", "alpha", "normals", "out"],
    &["r1", "r2", "c1", "c2", "out"],
    &["r", "c", "out"],
    &["d", "out"],
];

/// A failure of one call.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call is wrong: the reason is a fixed text.
    BadCall(&'static str),
    /// The core function returned an error.
    Core(ricemath_conjunction_capi::Fault),
    /// An uncertain call failed: the code, the field and the reason text.
    Uncertain(i32, &'static str, &'static str),
}

/// A float that takes an `f64` argument of the list.
pub trait Num: Float {
    /// Round the value to this type (to nearest, ties to even).
    fn narrow(x: f64) -> Self;
}
impl Num for f64 {
    fn narrow(x: f64) -> Self {
        x
    }
}
impl Num for f32 {
    fn narrow(x: f64) -> Self {
        let bits = x.to_bits();
        let sign = u32::try_from(bits >> 63).unwrap_or(0) << 31;
        let (biased, frac) = ((bits >> 52) & 0x7ff, bits & ((1 << 52) - 1));
        let e = i64::try_from(biased).unwrap_or(0) - 1023;
        if biased == 0x7ff && frac != 0 {
            return f32::NAN;
        }
        if biased == 0x7ff || e >= 128 {
            return f32::from_bits(sign | 0x7f80_0000);
        }
        let shift = if e >= -126 { 29 } else { 29 + (-126 - e) };
        if biased == 0 || shift >= 54 {
            return f32::from_bits(sign);
        }
        let shift = u32::try_from(shift).unwrap_or(63);
        let m = frac | (1 << 52);
        let (mut q, rem, half) = (m >> shift, m & ((1 << shift) - 1), 1_u64 << (shift - 1));
        if rem > half || (rem == half && q & 1 == 1) {
            q += 1;
        }
        let q = u32::try_from(q).unwrap_or(0);
        let top = u32::try_from(e + 127).unwrap_or(0);
        f32::from_bits(
            sign | if e >= -126 {
                (top << 23) + q - (1 << 23)
            } else {
                q
            },
        )
    }
}

fn take<const N: usize, T: Copy>(r: &mut &[T]) -> Result<[T; N], Fault> {
    let (head, tail) = r
        .split_first_chunk::<N>()
        .ok_or(Fault::BadCall("too few values"))?;
    *r = tail;
    Ok(*head)
}
fn a_val<T: Copy>(r: &mut &[T]) -> Result<T, Fault> {
    take::<1, T>(r).map(|[x]| x)
}
fn a_v3<T: Copy>(r: &mut &[T]) -> Result<[T; 3], Fault> {
    take(r)
}
fn a_enc<T: Copy>(r: &mut &[T]) -> Result<Encounter<T>, Fault> {
    take(r).map(|[xm, zm, sxx, sxz, szz]| Encounter {
        xm,
        zm,
        sxx,
        sxz,
        szz,
    })
}
fn a_st<T: Copy>(r: &mut &[T]) -> Result<State<T>, Fault> {
    take(r).map(|[a, b, c, d, e, f]| State {
        r: [a, b, c],
        v: [d, e, f],
    })
}
fn a_cov<T: Copy>(r: &mut &[T]) -> Result<Cov3<T>, Fault> {
    take(r).map(|[xx, xy, xz, yy, yz, zz]| Cov3 {
        xx,
        xy,
        xz,
        yy,
        yz,
        zz,
    })
}
fn w<T: Float>(v: &[T]) -> Vec<f64> {
    v.iter().map(|x| x.to_f64()).collect()
}
fn o_val<T: Float>(x: T) -> Vec<f64> {
    w(&[x])
}
fn o_arr<T: Float, const N: usize>(x: [T; N]) -> Vec<f64> {
    w(&x)
}
fn o_pc<T: Float>(p: PcMax<T>) -> Vec<f64> {
    w(&[p.pc, p.k])
}
fn o_app<T: Float>(a: Approach<T>) -> Vec<f64> {
    w(&[a.t, a.miss, a.speed])
}
fn o_frame<T: Float>(f: Frame<T>) -> Vec<f64> {
    w(&[f.x, f.y, f.z].concat())
}
fn o_enc<T: Float>(e: Encounter<T>) -> Vec<f64> {
    w(&[e.xm, e.zm, e.sxx, e.sxz, e.szz])
}
fn o_pri<T: Float>(p: Principal2<T>) -> Vec<f64> {
    w(&[p.var_major, p.var_minor, p.angle])
}
fn o_st<T: Float>(s: State<T>) -> Vec<f64> {
    w(&[s.r, s.v].concat())
}
fn o_cov<T: Float>(c: Cov3<T>) -> Vec<f64> {
    w(&[c.xx, c.xy, c.xz, c.yy, c.yz, c.zz])
}

// Read the arguments (the probe checks the count first), call the core, flatten the result.
macro_rules! run {
    ($r:ident, $p:ident, $f:path => $o:ident; $($a:ident),+) => {{
        let mut probe: &[_] = *$r;
        $( $a(&mut probe)?; )+
        if !probe.is_empty() {
            return Err(Fault::BadCall("too many values"));
        }
        $f($($a($r)?),+).map($o).map_err(|e| Fault::Core(fault_of(&e, $p)))
    }};
}

fn call_first<T: Num>(function: u32, r: &mut &[T], p: &[&str]) -> Result<Vec<f64>, Fault> {
    match function {
        0 => run!(r, p, approach::closest_approach => o_app; a_st, a_st),
        1 => run!(r, p, approach::encounter_frame => o_frame; a_st, a_st),
        2 => run!(r, p, approach::rtn_frame => o_frame; a_st),
        3 => run!(r, p, approach::cov_rtn_to_inertial => o_cov; a_st, a_cov),
        4 => run!(r, p, approach::cov_inertial_to_rtn => o_cov; a_st, a_cov),
        5 => run!(r, p, encounter::encounter_plane => o_enc; a_st, a_st, a_cov, a_cov),
        6 => run!(r, p, gauss2::principal_2d => o_pri; a_val, a_val, a_val),
        7 => run!(r, p, gauss2::mahalanobis_2d => o_val; a_enc),
        8 => run!(r, p, gauss2::pc_small_radius => o_val; a_enc, a_val),
        9 => run!(r, p, normal::normal_interval => o_val; a_val, a_val),
        10 => run!(r, p, normal::normal_centred => o_val; a_val, a_val),
        11 => run!(r, p, foster::pc_foster => o_val; a_enc, a_val),
        12 => run!(r, p, chan::pc_chan => o_val; a_enc, a_val),
        13 => run!(r, p, square::pc_equal_area_square => o_val; a_enc, a_val),
        14 => run!(r, p, alfano::pc_max_small_radius => o_pc; a_enc, a_val),
        15 => run!(r, p, screen::apsis_gap => o_val; a_val, a_val, a_val, a_val),
        16 => run!(r, p, screen::encounter_duration => o_val; a_val, a_val, a_val),
        _ => call_second(function, r, p),
    }
}

// Nested covariance rotation retains field "c"; the transport also retains its argument.
fn rtn_encounter<T: Num>(r: &mut &[T], params: &[&str]) -> Result<Vec<f64>, Fault> {
    if r.len() != 24 {
        return Err(Fault::BadCall(if r.len() < 24 {
            "too few values"
        } else {
            "too many values"
        }));
    }
    let (s1, s2, c1, c2) = (a_st(r)?, a_st(r)?, a_cov(r)?, a_cov(r)?);
    approach::encounter_plane_rtn(s1, s2, c1, c2)
        .map(o_enc)
        .map_err(|error| {
            let names = if matches!(
                error,
                ricemath_conjunction::Error::InvalidInput { name: "c", .. }
            ) {
                let first = [c1.xx, c1.xy, c1.xz, c1.yy, c1.yz, c1.zz]
                    .into_iter()
                    .all(Float::is_finite)
                    && [c1.xx, c1.yy, c1.zz].into_iter().all(|v| v >= T::ZERO);
                if first {
                    &["s1", "s2", "c1_rtn", "c", "out"]
                } else {
                    &["s1", "s2", "c", "c2_rtn", "out"]
                }
            } else {
                params
            };
            Fault::Core(fault_of(&error, names))
        })
}

fn call_second<T: Num>(function: u32, r: &mut &[T], p: &[&str]) -> Result<Vec<f64>, Fault> {
    match function {
        17 => run!(r, p, alfano::pc_orientation_bounds => o_arr; a_enc, a_val),
        18 => run!(r, p, alfano::pc_max_major_axis => o_pc; a_enc, a_val),
        19 => run!(r, p, alfano::pc_max_orientation_scale => o_pc; a_enc, a_val),
        20 => run!(r, p, alfano::pc_small_radius_scaled => o_val; a_enc, a_val, a_val),
        21 => run!(r, p, alfano::pc_dilution_scales => o_arr; a_enc, a_val, a_val),
        22 => run!(r, p, normal::normal_upper_tail => o_val; a_val),
        23 => run!(r, p, normal::normal_upper_quantile => o_val; a_val),
        24 => run!(r, p, normal::normal_quantile => o_val; a_val),
        25 => run!(r, p, screen::ellipsoid_entry_exit => o_arr; a_v3, a_v3, a_v3),
        26 => run!(r, p, screen::ellipsoid_duration => o_val; a_v3, a_v3, a_v3),
        27 => rtn_encounter(r, p),
        28 => run!(r, p, approach::relative_state_rtn => o_st; a_st, a_st),
        29 => run!(r, p, approach::miss_vector_rtn => o_arr; a_st, a_st),
        30 => monte_carlo_args(r).and_then(|(s, c, x, alpha, draws)| {
            monte_carlo::pc_monte_carlo(s, c, x, draws, alpha)
                .map(o_mc)
                .map_err(|e| Fault::Core(fault_of(&e, p)))
        }),
        31 => run!(r, p, distance3::mahalanobis_3d => o_val; a_v3, a_v3, a_cov, a_cov),
        32 => run!(r, p, distance3::mahalanobis_3d_combined => o_val; a_v3, a_cov),
        33 => run!(r, p, distance3::mahalanobis_3d_tail => o_val; a_val),
        _ => Err(Fault::BadCall("unknown function number")),
    }
}

type McArgs<'a, T> = (State<T>, [[T; 6]; 6], T, T, &'a [T]);
// The list is the state (6), the covariance (36, row-major), r, alpha, then the draws (six per sample).
fn monte_carlo_args<'a, T: Float>(r: &mut &'a [T]) -> Result<McArgs<'a, T>, Fault> {
    let s = a_st(r)?;
    let flat = take::<36, T>(r)?;
    let mut c = [[T::ZERO; 6]; 6];
    for (cell, v) in c.iter_mut().flatten().zip(flat) {
        *cell = v;
    }
    let (x, alpha) = (a_val(r)?, a_val(r)?);
    let draws = core::mem::take(r);
    Ok((s, c, x, alpha, draws))
}
fn o_mc<T: Float>(m: monte_carlo::MonteCarlo<T>) -> Vec<f64> {
    let count = |n: usize| u32::try_from(n).map_or(f64::NAN, f64::from);
    let mut v = vec![count(m.hits), count(m.samples)];
    v.extend(w(&[m.pc, m.interval[0], m.interval[1]]));
    v
}

/// Call function number `function` with `args` (rounded to `T`); the result values go to `out`.
/// A result struct gives its fields in field order. The list `out` is empty after a failure.
///
/// # Errors
/// `Fault::BadCall` for a wrong count, an unknown number or more than `MAX_VALUES` values;
/// `Fault::Core` for an error of the core function.
pub fn call<T: Num>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("too many values"));
    }
    let list: Vec<T> = args.iter().map(|&x| T::narrow(x)).collect();
    let index = usize::try_from(function).unwrap_or(usize::MAX);
    let params = PARAMS
        .get(index)
        .ok_or(Fault::BadCall("unknown function number"))?;
    *out = call_first(function, &mut list.as_slice(), params)?;
    Ok(())
}

struct Module {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmConjunctionErrorDetail,
}
const fn blank(code: i32) -> RmConjunctionErrorDetail {
    RmConjunctionErrorDetail {
        code,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
std::thread_local! {
    static MODULE: RefCell<Module> =
        const { RefCell::new(Module { args: Vec::new(), result: Vec::new(), detail: blank(0) }) };
}
fn address<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}
fn with<R>(f: impl FnOnce(&mut Module) -> R) -> R {
    MODULE.with(|m| f(&mut m.borrow_mut()))
}

fn run_call<T: Num>(function: u32) -> i32 {
    run_with(|args, result| call::<T>(function, args, result))
}

fn run_with(f: impl FnOnce(&[f64], &mut Vec<f64>) -> Result<(), Fault>) -> i32 {
    with(|m| {
        m.detail = match f(&m.args, &mut m.result) {
            Ok(()) => blank(0),
            Err(Fault::Core(f)) => f.detail(),
            Err(Fault::Uncertain(code, field, reason)) => {
                let mut d = blank(code);
                for (to, b) in d.field.iter_mut().zip(field.bytes().take(31)) {
                    *to = c_char::from_ne_bytes([b]);
                }
                for (to, b) in d.reason.iter_mut().zip(reason.bytes().take(127)) {
                    *to = c_char::from_ne_bytes([b]);
                }
                d
            }
            Err(Fault::BadCall(why)) => {
                let mut d = blank(RM_CONJUNCTION_WASM_BAD_CALL);
                for (to, b) in d.reason.iter_mut().zip(why.bytes()) {
                    *to = c_char::from_ne_bytes([b]);
                }
                d
            }
        };
        m.detail.code
    })
}

// ---- Uncertain calls -------------------------------------------------------------------------

/// The status of an output with no finite linear uncertainty (as in the C library).
const UNAVAILABLE: i32 = 7;
/// Values written per output field before its gradient: value, `std_dev`, note kind, note position.
pub const U_HEAD: usize = 4;

type Field<const N: usize> = Result<Propagated<f64, N>, Unavailable>;

fn position(names: &[&str], wanted: &str) -> usize {
    names.iter().position(|n| *n == wanted).map_or(0, |p| p + 1)
}
fn position_in_text(names: &[&str], text: &str) -> usize {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .map(|w| position(names, w))
        .find(|p| *p > 0)
        .unwrap_or(0)
}
fn uncertain_fault(e: &UncertainError, names: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { .. } => Fault::Uncertain(
            1 + 256 * 2,
            "std_dev",
            "std_dev is negative, infinite or NaN",
        ),
        UncertainError::BadCorrelation { reason } => {
            Fault::Uncertain(1 + 256 * 3, "correlation", reason)
        }
        UncertainError::Unavailable(u) => Fault::Uncertain(UNAVAILABLE, "", u.reason),
        UncertainError::Plain(p) => Fault::Core(fault_of(p, names)),
        _ => Fault::Uncertain(6, "", ""),
    }
}

/// Run one uncertain call. `args` hold N values, N deviations and optionally N*N correlations.
/// The result holds, for each output field, `U_HEAD` numbers and then the N gradient entries.
fn propagate<const N: usize, const M: usize>(
    args: &[f64],
    names: [&'static str; N],
    f: impl FnOnce([f64; N], [f64; N], Option<[[f64; N]; N]>) -> Result<[Field<N>; M], UncertainError>,
) -> Result<Vec<f64>, Fault> {
    let matrix = args.len() == 2 * N + N * N;
    if args.len() != 2 * N && !matrix {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let at = |i: usize| args.get(i).copied().unwrap_or(f64::NAN);
    let values: [f64; N] = core::array::from_fn(at);
    let devs: [f64; N] = core::array::from_fn(|i| at(N + i));
    let corr =
        matrix.then(|| core::array::from_fn(|i| core::array::from_fn(|j| at(2 * N + i * N + j))));
    let fields = f(values, devs, corr).map_err(|e| uncertain_fault(&e, &names))?;
    if fields.iter().all(Result::is_err) {
        let reason = fields
            .iter()
            .find_map(|x| x.as_ref().err())
            .map_or("", |u| u.reason);
        return Err(uncertain_fault(
            &UncertainError::Unavailable(Unavailable { reason }),
            &names,
        ));
    }
    let mut out = Vec::with_capacity(M * (U_HEAD + N));
    for field in &fields {
        match field {
            Ok(p) => {
                let (kind, at) = p.output.warning.map_or((0.0, 0), |w| match w.kind {
                    WarningKind::NearLimit => (1.0, position(&names, w.input)),
                    _ => (1.0, 0),
                });
                out.extend([
                    p.output.value,
                    p.output.std_dev,
                    kind,
                    f64::from(u32::try_from(at).unwrap_or(0)),
                ]);
                out.extend(p.gradient);
            }
            Err(u) => {
                let at = position_in_text(&names, u.reason);
                out.extend([
                    f64::NAN,
                    f64::NAN,
                    2.0,
                    f64::from(u32::try_from(at).unwrap_or(0)),
                ]);
                out.extend([f64::NAN; N]);
            }
        }
    }
    Ok(out)
}

fn one<const N: usize>(
    r: Result<Propagated<f64, N>, UncertainError>,
) -> Result<[Field<N>; 1], UncertainError> {
    r.map(|p| [Ok(p)])
}
fn pair_of<const N: usize>(
    r: Result<alfano::PairPropagated<f64, N>, UncertainError>,
) -> Result<[Field<N>; 2], UncertainError> {
    r.map(|p| [p.lo, p.hi])
}
fn pc_max_of(
    r: Result<alfano::PcMaxPropagated<f64>, UncertainError>,
) -> Result<[Field<6>; 2], UncertainError> {
    r.map(|p| [p.pc, p.k])
}

fn multi_of<const N: usize, const M: usize>(
    r: Result<Multi<f64, N, M>, UncertainError>,
) -> Result<[Field<N>; M], UncertainError> {
    r.map(|m| {
        core::array::from_fn(|i| {
            Ok(Propagated {
                output: Uncertain {
                    value: m.value.get(i).copied().unwrap_or(f64::NAN),
                    std_dev: m.std_dev.get(i).copied().unwrap_or(f64::NAN),
                    warning: m.warning,
                },
                gradient: m.jacobian.get(i).copied().unwrap_or([f64::NAN; N]),
            })
        })
    })
}

const STATE2: [&str; 12] = [
    "r1x", "r1y", "r1z", "v1x", "v1y", "v1z", "r2x", "r2y", "r2z", "v2x", "v2y", "v2z",
];
const STATE1: [&str; 6] = ["rx", "ry", "rz", "vx", "vy", "vz"];
const STATE_COV: [&str; 12] = [
    "rx", "ry", "rz", "vx", "vy", "vz", "xx", "xy", "xz", "yy", "yz", "zz",
];
const PLANE: [&str; 24] = [
    "r1x", "r1y", "r1z", "v1x", "v1y", "v1z", "r2x", "r2y", "r2z", "v2x", "v2y", "v2z", "c1xx",
    "c1xy", "c1xz", "c1yy", "c1yz", "c1zz", "c2xx", "c2xy", "c2xz", "c2yy", "c2yz", "c2zz",
];
const ENC5: [&str; 5] = ["xm", "zm", "sxx", "sxz", "szz"];
const ELL: [&str; 9] = [
    "dr_x", "dr_y", "dr_z", "dv_x", "dv_y", "dv_z", "a", "b", "c",
];

const ENC: [&str; 6] = ["xm", "zm", "sxx", "sxz", "szz", "r"];
const ENC_K: [&str; 7] = ["xm", "zm", "sxx", "sxz", "szz", "r", "k"];
const ENC_T: [&str; 7] = ["xm", "zm", "sxx", "sxz", "szz", "r", "threshold"];

/// Number of inputs and of output fields of an uncertain function, or `None` when it has none.
#[must_use]
pub const fn uncertain_shape(function: u32) -> Option<(usize, usize)> {
    match function {
        0 | 29 => Some((12, 3)),
        1 => Some((12, 9)),
        2 => Some((6, 9)),
        3 | 4 | 28 => Some((12, 6)),
        5 | 27 => Some((24, 5)),
        7 => Some((5, 1)),
        25 => Some((9, 2)),
        26 => Some((9, 1)),
        6 => Some((3, 3)),
        8 | 11..=13 => Some((6, 1)),
        9 | 10 => Some((2, 1)),
        14 | 17..=19 => Some((6, 2)),
        15 => Some((4, 1)),
        16 => Some((3, 1)),
        20 => Some((7, 1)),
        21 => Some((7, 2)),
        22..=24 => Some((1, 1)),
        _ => None,
    }
}

/// The uncertain forms of the geometry functions; `None` for another function number.
fn call_u_geometry(function: u32, args: &[f64]) -> Option<Result<Vec<f64>, Fault>> {
    Some(match function {
        0 => propagate(args, STATE2, |v, s, c| {
            multi_of(geometry::closest_approach_propagate(v, s, c))
        }),
        1 => propagate(args, STATE2, |v, s, c| {
            multi_of(geometry::encounter_frame_propagate(v, s, c))
        }),
        2 => propagate(args, STATE1, |v, s, c| {
            multi_of(geometry::rtn_frame_propagate(v, s, c))
        }),
        3 => propagate(args, STATE_COV, |v, s, c| {
            multi_of(geometry::cov_rtn_to_inertial_propagate(v, s, c))
        }),
        4 => propagate(args, STATE_COV, |v, s, c| {
            multi_of(geometry::cov_inertial_to_rtn_propagate(v, s, c))
        }),
        5 => propagate(args, PLANE, |v, s, c| {
            multi_of(geometry::encounter_plane_propagate(v, s, c))
        }),
        7 => propagate(args, ENC5, |v, s, c| {
            multi_of(geometry::mahalanobis_2d_propagate(v, s, c))
        }),
        25 => propagate(args, ELL, |v, s, c| {
            multi_of(geometry::ellipsoid_entry_exit_propagate(v, s, c))
        }),
        26 => propagate(args, ELL, |v, s, c| {
            multi_of(geometry::ellipsoid_duration_propagate(v, s, c))
        }),
        27 => propagate(args, PLANE, |v, s, c| {
            multi_of(geometry::encounter_plane_rtn_propagate(v, s, c))
        }),
        28 => propagate(args, STATE2, |v, s, c| {
            multi_of(geometry::relative_state_rtn_propagate(v, s, c))
        }),
        29 => propagate(args, STATE2, |v, s, c| {
            multi_of(geometry::miss_vector_rtn_propagate(v, s, c))
        }),
        _ => return None,
    })
}

/// Call the uncertain form of function number `function` (f64 only); see `propagate`.
///
/// # Errors
/// `Fault::BadCall` for a function with no uncertain form or a wrong count; `Fault::Core` or
/// `Fault::Uncertain` for an error of the core function.
pub fn call_u(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("too many values"));
    }
    let r = match call_u_geometry(function, args) {
        Some(done) => done,
        None => match function {
            6 => propagate(args, ["sxx", "sxy", "syy"], |v, s, c| {
                gauss2::principal_2d_propagate(v, s, c).map(|p| [p.var_major, p.var_minor, p.angle])
            }),
            8 => propagate(args, ENC, |v, s, c| {
                one(gauss2::pc_small_radius_propagate(v, s, c))
            }),
            9 => propagate(args, ["lo", "hi"], |v, s, c| {
                one(normal::normal_interval_propagate(v, s, c))
            }),
            10 => propagate(args, ["centre", "half"], |v, s, c| {
                one(normal::normal_centred_propagate(v, s, c))
            }),
            11 => propagate(args, ENC, |v, s, c| {
                one(foster::pc_foster_propagate(v, s, c))
            }),
            12 => propagate(args, ENC, |v, s, c| one(chan::pc_chan_propagate(v, s, c))),
            13 => propagate(args, ENC, |v, s, c| {
                one(square::pc_equal_area_square_propagate(v, s, c))
            }),
            14 => propagate(args, ENC, |v, s, c| {
                pc_max_of(alfano::pc_max_small_radius_propagate(v, s, c))
            }),
            15 => propagate(args, ["a1", "e1", "a2", "e2"], |v, s, c| {
                one(screen::apsis_gap_propagate(v, s, c))
            }),
            16 => propagate(args, ["miss", "speed", "d"], |v, s, c| {
                one(screen::encounter_duration_propagate(v, s, c))
            }),
            17 => propagate(args, ENC, |v, s, c| {
                pair_of(alfano::pc_orientation_bounds_propagate(v, s, c))
            }),
            18 => propagate(args, ENC, |v, s, c| {
                pc_max_of(alfano::pc_max_major_axis_propagate(v, s, c))
            }),
            19 => propagate(args, ENC, |v, s, c| {
                pc_max_of(alfano::pc_max_orientation_scale_propagate(v, s, c))
            }),
            20 => propagate(args, ENC_K, |v, s, c| {
                one(alfano::pc_small_radius_scaled_propagate(v, s, c))
            }),
            21 => propagate(args, ENC_T, |v, s, c| {
                pair_of(alfano::pc_dilution_scales_propagate(v, s, c))
            }),
            22 => propagate(args, ["x"], |v, s, c| {
                one(normal::normal_upper_tail_propagate(v, s, c))
            }),
            23 => propagate(args, ["q"], |v, s, c| {
                one(normal::normal_upper_quantile_propagate(v, s, c))
            }),
            24 => propagate(args, ["p"], |v, s, c| {
                one(normal::normal_quantile_propagate(v, s, c))
            }),
            _ => Err(Fault::BadCall("function has no uncertain form")),
        },
    }?;
    *out = r;
    Ok(())
}

/// Call the uncertain form of function number `function`. The argument list is the values, the
/// standard deviations and optionally the correlation matrix (row-major). Returns 0, a status of
/// the C library (7: no output available) or 100. The result list: `U_HEAD` numbers and the
/// gradient for each output field.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_conjunction_wasm_call_u(function: u32) -> i32 {
    run_with(|args, result| call_u(function, args, result))
}

/// Make room for `count` argument values and return the address of the first (0 when
/// `count` is above 16777216). The values are zero; the host writes f64 values there.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_conjunction_wasm_args(count: u32) -> u32 {
    let n = usize::try_from(count).unwrap_or(usize::MAX);
    if n > MAX_VALUES {
        return 0;
    }
    with(|m| {
        m.args.clear();
        m.args.resize(n, 0.0);
        address(m.args.as_ptr())
    })
}
/// Call function number `function` in f64. Returns 0, the C code of a core error, or 100.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_conjunction_wasm_call(function: u32) -> i32 {
    run_call::<f64>(function)
}
/// As `rm_conjunction_wasm_call`, with each argument rounded to f32 first.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_conjunction_wasm_call_f32(function: u32) -> i32 {
    run_call::<f32>(function)
}
/// The address of the result list (f64 values) of the last call.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_conjunction_wasm_result_ptr() -> u32 {
    with(|m| address(m.result.as_ptr()))
}
/// The number of f64 values in the result list of the last call.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_conjunction_wasm_result_len() -> u32 {
    with(|m| u32::try_from(m.result.len()).unwrap_or(0))
}
/// The address of the detail struct (208 bytes, the layout of the C library) of the last call.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_conjunction_wasm_error_ptr() -> u32 {
    with(|m| address(&raw const m.detail))
}
/// The number of functions.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_conjunction_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}
/// The address of the NUL-terminated name of a function, or 0 for an unknown number.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_conjunction_wasm_function_name(function: u32) -> u32 {
    let index = usize::try_from(function).unwrap_or(usize::MAX);
    FUNCTION_NAMES.get(index).map_or(0, |n| address(n.as_ptr()))
}
/// The address of the NUL-terminated name of a status (`bad_call` for 100).
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_conjunction_wasm_status_name(status: i32) -> u32 {
    if status == RM_CONJUNCTION_WASM_BAD_CALL {
        return address(c"bad_call".as_ptr());
    }
    if status == UNAVAILABLE {
        return address(c"unavailable".as_ptr());
    }
    address(rm_conjunction_error_kind_name(status))
}
/// The address of the NUL-terminated crate version.
#[must_use]
#[unsafe(no_mangle)]
pub extern "C" fn rm_conjunction_wasm_version() -> u32 {
    address(rm_conjunction_version())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_conjunction::Error;

    fn f<T: Num>(n: u16) -> T {
        T::from(n)
    }
    fn sv<T: Num>(a: [u16; 6]) -> State<T> {
        State {
            r: [f(a[0]), f(a[1]), f(a[2])],
            v: [f(a[3]), f(a[4]), f(a[5])],
        }
    }
    fn cv<T: Num>(a: [u16; 6]) -> Cov3<T> {
        Cov3 {
            xx: f(a[0]),
            xy: f(a[1]),
            xz: f(a[2]),
            yy: f(a[3]),
            yz: f(a[4]),
            zz: f(a[5]),
        }
    }
    fn flat<T: Num>(parts: &[&[u16]]) -> Vec<f64> {
        parts
            .concat()
            .into_iter()
            .map(|n| f::<T>(n).to_f64())
            .collect()
    }
    fn ok<T: Float, const N: usize>(r: Result<[T; N], Error>) -> Vec<f64> {
        w(&r.unwrap())
    }
    fn one<T: Float>(r: Result<T, Error>) -> Vec<f64> {
        w(&[r.unwrap()])
    }
    fn bits(v: &[f64]) -> Vec<u64> {
        v.iter().map(|x| x.to_bits()).collect()
    }

    // Each function: the argument data and the result of the core called directly.
    fn geometry_cases<T: Num>() -> Vec<(u32, Vec<f64>, Vec<f64>)> {
        let (s1, s2) = ([7000, 0, 0, 0, 8, 0], [7000, 10, 5, 1, 8, 2]);
        let (c1, c2) = ([4, 1, 0, 3, 0, 2], [5, 0, 1, 4, 0, 3]);
        let (t1, t2) = (sv::<T>(s1), sv::<T>(s2));
        let frame = |g: Frame<T>| w(&[g.x, g.y, g.z].concat());
        let enc = |g: Encounter<T>| w(&[g.xm, g.zm, g.sxx, g.sxz, g.szz]);
        let cov = |g: Cov3<T>| w(&[g.xx, g.xy, g.xz, g.yy, g.yz, g.zz]);
        let (se, hs) = (flat::<T>(&[&s1]), flat::<T>(&[&s1, &s2]));
        let sc = [se.clone(), flat::<T>(&[&c1])].concat();
        let ap = approach::closest_approach(t1, t2).unwrap();
        vec![
            (0, hs.clone(), w(&[ap.t, ap.miss, ap.speed])),
            (
                1,
                hs.clone(),
                frame(approach::encounter_frame(t1, t2).unwrap()),
            ),
            (2, se.clone(), frame(approach::rtn_frame(t1).unwrap())),
            (
                3,
                sc.clone(),
                cov(approach::cov_rtn_to_inertial(t1, cv(c1)).unwrap()),
            ),
            (
                4,
                sc,
                cov(approach::cov_inertial_to_rtn(t1, cv(c1)).unwrap()),
            ),
            (
                5,
                [hs.clone(), flat::<T>(&[&c1, &c2])].concat(),
                enc(encounter::encounter_plane(t1, t2, cv(c1), cv(c2)).unwrap()),
            ),
            (
                27,
                [hs.clone(), flat::<T>(&[&c1, &c2])].concat(),
                enc(approach::encounter_plane_rtn(t1, t2, cv(c1), cv(c2)).unwrap()),
            ),
            (
                28,
                hs.clone(),
                w(&[approach::relative_state_rtn(t1, t2).unwrap()]
                    .map(|s| [s.r, s.v].concat())
                    .concat()),
            ),
            (29, hs, ok(approach::miss_vector_rtn(t1, t2))),
        ]
    }
    fn probability_cases<T: Num>() -> Vec<(u32, Vec<f64>, Vec<f64>)> {
        let ea = [3, 1, 4, 1, 3];
        let e = Encounter {
            xm: f(3),
            zm: f(1),
            sxx: f(4),
            sxz: f(1),
            szz: f(3),
        };
        let (r, k) = (T::ONE, T::TWO);
        let (a, c) = (f::<T>(1), f::<T>(3));
        let pc = |g: PcMax<T>| w(&[g.pc, g.k]);
        vec![
            (6, flat::<T>(&[&[4, 1, 3]]), {
                let p = gauss2::principal_2d(f::<T>(4), a, c).unwrap();
                w(&[p.var_major, p.var_minor, p.angle])
            }),
            (7, flat::<T>(&[&ea]), one(gauss2::mahalanobis_2d(e))),
            (
                8,
                flat::<T>(&[&ea, &[1]]),
                one(gauss2::pc_small_radius(e, r)),
            ),
            (11, flat::<T>(&[&ea, &[1]]), one(foster::pc_foster(e, r))),
            (12, flat::<T>(&[&ea, &[1]]), one(chan::pc_chan(e, r))),
            (
                13,
                flat::<T>(&[&ea, &[1]]),
                one(square::pc_equal_area_square(e, r)),
            ),
            (
                14,
                flat::<T>(&[&ea, &[1]]),
                pc(alfano::pc_max_small_radius(e, r).unwrap()),
            ),
            (
                17,
                flat::<T>(&[&ea, &[1]]),
                ok(alfano::pc_orientation_bounds(e, r)),
            ),
            (
                18,
                flat::<T>(&[&ea, &[1]]),
                pc(alfano::pc_max_major_axis(e, r).unwrap()),
            ),
            (
                19,
                flat::<T>(&[&ea, &[1]]),
                pc(alfano::pc_max_orientation_scale(e, r).unwrap()),
            ),
            (
                20,
                flat::<T>(&[&ea, &[1, 2]]),
                one(alfano::pc_small_radius_scaled(e, r, k)),
            ),
            (
                21,
                [flat::<T>(&[&ea, &[1]]), vec![(T::ONE / f(1000)).to_f64()]].concat(),
                ok(alfano::pc_dilution_scales(e, r, T::ONE / f(1000))),
            ),
        ]
    }
    fn normal_screen_cases<T: Num>() -> Vec<(u32, Vec<f64>, Vec<f64>)> {
        let (a, b, c) = (f::<T>(1), f::<T>(2), f::<T>(3));
        let (x, y, z) = ([a, b, c], [c, b, a], [f::<T>(5), f::<T>(6), f::<T>(7)]);
        vec![
            (9, flat::<T>(&[&[1, 2]]), one(normal::normal_interval(a, b))),
            (10, flat::<T>(&[&[1, 2]]), one(normal::normal_centred(a, b))),
            (
                15,
                vec![7000.0, 0.5, 8000.0, 0.25],
                one(screen::apsis_gap(
                    f(7000),
                    T::HALF,
                    f(8000),
                    T::HALF / T::TWO,
                )),
            ),
            (
                16,
                flat::<T>(&[&[1, 2, 3]]),
                one(screen::encounter_duration(a, b, c)),
            ),
            (22, flat::<T>(&[&[1]]), one(normal::normal_upper_tail(a))),
            (
                23,
                vec![T::HALF.to_f64() / 2.0],
                one(normal::normal_upper_quantile(T::HALF / T::TWO)),
            ),
            (
                24,
                vec![T::HALF.to_f64() / 2.0],
                one(normal::normal_quantile(T::HALF / T::TWO)),
            ),
            (
                25,
                flat::<T>(&[&[1, 2, 3, 3, 2, 1, 5, 6, 7]]),
                ok(screen::ellipsoid_entry_exit(x, y, z)),
            ),
            (
                26,
                flat::<T>(&[&[1, 2, 3, 3, 2, 1, 5, 6, 7]]),
                one(screen::ellipsoid_duration(x, y, z)),
            ),
        ]
    }
    fn monte_carlo_case<T: Num>() -> (u32, Vec<f64>, Vec<f64>) {
        let (s, mut c) = (
            State {
                r: [T::ZERO; 3],
                v: [T::ZERO, T::ONE, T::ZERO],
            },
            [[T::ZERO; 6]; 6],
        );
        for (i, row) in c.iter_mut().enumerate().take(3) {
            row[i] = T::ONE;
        }
        let draws: Vec<T> = [0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0]
            .map(f::<T>)
            .to_vec();
        let alpha = T::ONE / f(20);
        let mut args = w(&[s.r, s.v].concat());
        args.extend(w(&c.concat()));
        args.extend(w(&[T::ONE, alpha]));
        args.extend(w(&draws));
        let m = monte_carlo::pc_monte_carlo(s, c, T::ONE, &draws, alpha).unwrap();
        (30, args, o_mc(m))
    }
    fn distance3_cases<T: Num>() -> Vec<(u32, Vec<f64>, Vec<f64>)> {
        let (r1, r2) = ([f::<T>(1), f(2), f(3)], [f::<T>(2), f(4), f(5)]);
        let (c1, c2) = (cv::<T>([4, 1, 0, 3, 0, 2]), cv::<T>([1, 0, 0, 1, 0, 1]));
        let d = f::<T>(2);
        let mut a = w(&[r1, r2].concat());
        a.extend(o_cov(c1));
        a.extend(o_cov(c2));
        let mut b = w(&r1);
        b.extend(o_cov(c1));
        vec![
            (31, a, one(distance3::mahalanobis_3d(r1, r2, c1, c2))),
            (32, b, one(distance3::mahalanobis_3d_combined(r1, c1))),
            (33, w(&[d]), one(distance3::mahalanobis_3d_tail(d))),
        ]
    }
    fn all_match<T: Num>() {
        let table = [
            geometry_cases::<T>(),
            probability_cases::<T>(),
            normal_screen_cases::<T>(),
        ]
        .concat();
        let mut table = table;
        table.push(monte_carlo_case::<T>());
        table.extend(distance3_cases::<T>());
        assert_eq!(table.len(), FUNCTION_NAMES.len());
        for (n, args, want) in table {
            let mut out = vec![9.0];
            call::<T>(n, &args, &mut out).unwrap();
            assert_eq!(bits(&out), bits(&want), "function {n}");
            assert_ne!(want, Vec::<f64>::new());
        }
    }
    #[test]
    fn f64_calls_give_core_bits() {
        all_match::<f64>();
    }
    #[test]
    fn f32_calls_give_core_bits() {
        all_match::<f32>();
    }
    #[test]
    fn narrow_matches_hardware_rounding() {
        for x in [
            0.1,
            -0.1,
            1e-40,
            1e-46,
            3.4e38,
            3.5e38,
            16_777_217.0,
            1.0 + 2.0_f64.powi(-24),
        ] {
            assert_eq!(
                <f32 as Num>::narrow(x).to_bits(),
                narrow_ref(x).to_bits(),
                "{x}"
            );
        }
    }
    fn narrow_ref(x: f64) -> f32 {
        format!("{x:.800e}").parse().unwrap()
    }

    fn status<T: Num>(n: u32, args: &[f64]) -> (Result<(), Fault>, Vec<f64>) {
        let mut out = vec![1.0];
        (call::<T>(n, args, &mut out), out)
    }
    #[test]
    fn core_errors_give_c_codes() {
        let detail = |n, args: &[f64]| match status::<f64>(n, args).0 {
            Err(Fault::Core(c)) => c.detail(),
            other => panic!("{other:?}"),
        };
        let text = |d: &RmConjunctionErrorDetail| {
            d.field
                .iter()
                .take_while(|c| **c != 0)
                .map(|c| char::from(c.to_ne_bytes()[0]))
                .collect::<String>()
        };
        let d = detail(8, &[3.0, 1.0, 4.0, 1.0, 3.0, 0.0]); // gauss2: r = 0
        assert_eq!((d.code, text(&d).as_str()), (513, "r"));
        let d = detail(24, &[2.0]); // normal: p outside (0, 1)
        assert_eq!((d.code, text(&d).as_str()), (257, "p"));
        let d = detail(20, &[3.0, 1.0, 4.0, 1.0, 3.0, 1.0, 0.0]); // alfano: k = 0
        assert_eq!((d.code, text(&d).as_str()), (769, "k"));
        let d = detail(18, &[0.0, 0.0, 4.0, 1.0, 3.0, 1.0]); // alfano: no maximum
        assert_eq!(d.code, 2);
        let d = detail(33, &[-1.0]); // distance3: tail of a negative d
        assert_eq!((d.code, text(&d).as_str()), (257, "d"));
        let d = detail(2, &[f64::NAN, 0.0, 0.0, 0.0, 1.0, 0.0]); // approach: NaN state
        assert_eq!((d.code, text(&d).as_str()), (257, "s"));
    }
    #[test]
    fn wrong_calls_give_bad_call_and_empty_result() {
        for (n, args) in [
            (7, vec![1.0; 4]),
            (7, vec![1.0; 6]),
            (34, vec![]),
            (99, vec![1.0]),
            (22, vec![]),
        ] {
            let (r, out) = status::<f64>(n, &args);
            assert!(matches!(r, Err(Fault::BadCall(_))), "function {n}");
            assert_eq!(out, Vec::<f64>::new());
        }
        let long = vec![0.0; MAX_VALUES + 1];
        assert!(matches!(status::<f32>(22, &long).0, Err(Fault::BadCall(_))));
    }
    #[test]
    fn exports_report_status() {
        let _ = rm_conjunction_wasm_args(4);
        assert_eq!(rm_conjunction_wasm_call(7), RM_CONJUNCTION_WASM_BAD_CALL);
        assert_eq!(rm_conjunction_wasm_result_len(), 0);
        assert_eq!(rm_conjunction_wasm_args(1), rm_conjunction_wasm_args(1));
        assert_eq!(rm_conjunction_wasm_call_f32(22), 0);
        assert_eq!(rm_conjunction_wasm_result_len(), 1);
        assert_eq!(rm_conjunction_wasm_function_count(), 34);
        assert_eq!(rm_conjunction_wasm_function_name(34), 0);
    }
    #[test]
    fn function_names_follow_c_exports() {
        let src = include_str!("../../capi/src/lib.rs");
        let lines: Vec<&str> = src.lines().filter(|l| l.starts_with("export! {")).collect();
        // pc_monte_carlo has a hand-written export, not an export! line. The C library exports the
        // three-dimensional distance functions, so every other name has a line, in order.
        let mut lines = lines.into_iter();
        for name in FUNCTION_NAMES
            .iter()
            .filter(|n| n.to_str() != Ok("pc_monte_carlo"))
        {
            let want = format!("rm_conjunction_{},", name.to_str().unwrap());
            assert!(lines.any(|l| l.contains(&want)), "{want}");
        }
    }
}
