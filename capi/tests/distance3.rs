//! C exports of the three-dimensional miss distance, checked on the reference rows in place.
use core::ffi::CStr;
use ricemath_conjunction_capi::*;

const F64_ROWS: &str = include_str!("../../tests/data/distance3.tsv");
const F32_ROWS: &str = include_str!("../../tests/data/distance3_f32.tsv");

fn detail() -> RmConjunctionErrorDetail {
    RmConjunctionErrorDetail {
        code: 0,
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

macro_rules! replay {
    ($name:ident, $t:ty, $data:expr, $dist:ident, $comb:ident, $tail:ident, $eps:expr) => {
        /// Given the reference rows, when each row is sent to the C export, then the result is in
        /// the bound of the Rust test, and an invalid row gives code 1 with the input name.
        #[test]
        fn $name() {
            let mut seen = 0;
            for line in $data.lines().filter(|l| !l.starts_with('#')) {
                let mut cells = line.split('\t');
                let func = cells.next().unwrap();
                if func != "mahalanobis_3d" && func != "mahalanobis_3d_tail" {
                    continue;
                }
                for cell in cells {
                    let (input, result) = cell.split_once('|').unwrap();
                    let a: Vec<$t> = input.split(' ').map(|s| s.parse().unwrap()).collect();
                    let mut f = result.split(' ');
                    let (error, o, scale) =
                        (f.next().unwrap(), f.next().unwrap(), f.next().unwrap());
                    let mut out: $t = 0.0;
                    let mut d = detail();
                    let v = |i: usize| RmConjunctionVec3 {
                        x: a[i],
                        y: a[i + 1],
                        z: a[i + 2],
                    };
                    let c = |i: usize| RmConjunctionCov3 {
                        xx: a[i],
                        xy: a[i + 1],
                        xz: a[i + 2],
                        yy: a[i + 3],
                        yz: a[i + 4],
                        zz: a[i + 5],
                    };
                    // SAFETY: all pointers are to live local values; detail is a local struct.
                    let code = unsafe {
                        if func == "mahalanobis_3d_tail" {
                            $tail(a[0], &mut out, &mut d)
                        } else {
                            let (r1, r2, c1, c2) = (v(0), v(3), c(6), c(12));
                            let code = $dist(&r1, &r2, &c1, &c2, &mut out, &mut d);
                            if code == 0 {
                                let sum = RmConjunctionCov3 {
                                    xx: c1.xx + c2.xx,
                                    xy: c1.xy + c2.xy,
                                    xz: c1.xz + c2.xz,
                                    yy: c1.yy + c2.yy,
                                    yz: c1.yz + c2.yz,
                                    zz: c1.zz + c2.zz,
                                };
                                let r = RmConjunctionVec3 {
                                    x: r2.x - r1.x,
                                    y: r2.y - r1.y,
                                    z: r2.z - r1.z,
                                };
                                let mut o2: $t = 0.0;
                                assert_eq!($comb(&r, &sum, &mut o2, &mut d), 0);
                            }
                            code
                        }
                    };
                    seen += 1;
                    if error != "-" {
                        assert_eq!(code & 255, 1, "{cell}");
                        let name = error.strip_prefix("InvalidInput:").unwrap();
                        // SAFETY: the library wrote a NUL-terminated name into the local detail.
                        let field = unsafe { CStr::from_ptr(d.field.as_ptr()) }
                            .to_str()
                            .unwrap();
                        assert_eq!(field, name, "{cell}");
                        continue;
                    }
                    assert_eq!(code, 0, "{cell}");
                    let (o, scale): (f64, f64) = (o.parse().unwrap(), scale.parse().unwrap());
                    let bound = 64.0 * $eps * scale * o.abs() + f64::from(<$t>::MIN_POSITIVE);
                    assert!((f64::from(out) - o).abs() <= bound, "{cell}: {out} {o}");
                }
            }
            assert!(seen >= 100);
        }
    };
}
replay!(
    f64_rows,
    f64,
    F64_ROWS,
    rm_conjunction_mahalanobis_3d,
    rm_conjunction_mahalanobis_3d_combined,
    rm_conjunction_mahalanobis_3d_tail,
    f64::EPSILON
);
replay!(
    f32_rows,
    f32,
    F32_ROWS,
    rm_conjunction_mahalanobis_3d_f32,
    rm_conjunction_mahalanobis_3d_combined_f32,
    rm_conjunction_mahalanobis_3d_tail_f32,
    f64::from(f32::EPSILON)
);

/// Given a null input pointer, when the tail export runs, then the code is a null-pointer error.
#[test]
fn null_out_is_an_error() {
    // SAFETY: a null out pointer is allowed to be passed; it is checked first.
    let code = unsafe {
        rm_conjunction_mahalanobis_3d_tail(2.0, core::ptr::null_mut(), core::ptr::null_mut())
    };
    assert_eq!(code & 255, 4);
    let mut p = 0.0;
    // SAFETY: p is a live local value and detail is null.
    let code =
        unsafe { rm_conjunction_mahalanobis_3d_tail(2.0, &raw mut p, core::ptr::null_mut()) };
    assert_eq!(code, 0);
    assert!((p - 0.261_464_129_949_111).abs() < 1e-14);
}
