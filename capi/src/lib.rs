#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{offset_of, size_of}, ptr};

    macro_rules! invoke {
        ($f:ident($($a:expr),* $(,)?)) => {{
            // SAFETY: arguments are live, aligned objects or intentional nulls handled by the ABI.
            unsafe { $f($($a),*) }
        }};
    }
    macro_rules! suite {
        ($test:ident, $t:ty, $closest:ident, $encounter:ident, $rtn:ident, $to:ident, $from:ident, $n:expr) => {
            #[test]
            fn $test() -> Result<(), Error> {
                let a1 = RmConjunctionState::<$t> { r: [0.0; 3], v: [0.0; 3] };
                let a2 = RmConjunctionState { r: [10.0, 3.0, 0.0], v: [-2.0, 0.0, 0.0] };
                let s = RmConjunctionState { r: [7000.0, 0.0, 0.0], v: [0.0, 7.5, 0.0] };
                let k = RmConjunctionCov3 { xx: 1.0, xy: 0.0, xz: 0.0, yy: 2.0, yz: 0.0, zz: 3.0 };
                let bad = RmConjunctionState { r: [<$t>::NAN, 0.0, 0.0], ..a1 };
                let marker = RmConjunctionApproach { t: 41.0, miss: 42.0, speed: 43.0 };
                let mut out = marker;
                assert_eq!(invoke!($closest(&a1, &a2, &mut out)), 0);
                let expected = approach::closest_approach(a1.into(), a2.into())?;
                assert_eq!([out.t, out.miss, out.speed].map(<$t>::to_bits), [expected.t, expected.miss, expected.speed].map(<$t>::to_bits));
                assert_eq!([out.t, out.miss, out.speed].map(<$t>::to_bits), [5.0 as $t, 3.0, 2.0].map(<$t>::to_bits));
                out = marker;
                for (x, y, code) in [(&a1, &a1, 2), (&bad, &a2, 257), (&a1, &bad, 513), (ptr::null(), &a2, 260), (ptr::null(), ptr::null(), 260), (&a1, ptr::null(), 516)] {
                    assert_eq!(invoke!($closest(x, y, &mut out)), code);
                    assert_eq!([out.t, out.miss, out.speed].map(<$t>::to_bits), [marker.t, marker.miss, marker.speed].map(<$t>::to_bits));
                }
                assert_eq!(invoke!($closest(&a1, &a2, ptr::null_mut())), 772);
                let fm = RmConjunctionFrame { x: [41.0; 3], y: [42.0; 3], z: [43.0; 3] };
                let mut frame = fm;
                assert_eq!(invoke!($encounter(&a1, &a2, &mut frame)), 0);
                let expected = approach::encounter_frame(a1.into(), a2.into())?;
                for (a, b) in [(frame.x, expected.x), (frame.y, expected.y), (frame.z, expected.z)] { assert_eq!(a.map(<$t>::to_bits), b.map(<$t>::to_bits)); }
                frame = fm;
                for (x, y, code) in [(&a1, &a1, 2), (&bad, &a2, 257), (&a1, &bad, 513), (ptr::null(), &a2, 260), (ptr::null(), ptr::null(), 260), (&a1, ptr::null(), 516)] {
                    assert_eq!(invoke!($encounter(x, y, &mut frame)), code);
                    for (a, b) in [(frame.x, fm.x), (frame.y, fm.y), (frame.z, fm.z)] { assert_eq!(a.map(<$t>::to_bits), b.map(<$t>::to_bits)); }
                }
                assert_eq!(invoke!($encounter(&a1, &a2, ptr::null_mut())), 772);
                assert_eq!(invoke!($rtn(&s, &mut frame)), 0);
                let expected = approach::rtn_frame(s.into())?;
                for (a, b) in [(frame.x, expected.x), (frame.y, expected.y), (frame.z, expected.z)] { assert_eq!(a.map(<$t>::to_bits), b.map(<$t>::to_bits)); }
                frame = fm;
                for (x, code) in [(&a1, 2), (&bad, 257), (ptr::null(), 260)] {
                    assert_eq!(invoke!($rtn(x, &mut frame)), code);
                    for (a, b) in [(frame.x, fm.x), (frame.y, fm.y), (frame.z, fm.z)] { assert_eq!(a.map(<$t>::to_bits), b.map(<$t>::to_bits)); }
                }
                assert_eq!(invoke!($rtn(ptr::null(), ptr::null_mut())), 260);
                assert_eq!(invoke!($rtn(&s, ptr::null_mut())), 516);
                let km = RmConjunctionCov3 { xx: 41.0, xy: 42.0, xz: 43.0, yy: 44.0, yz: 45.0, zz: 46.0 };
                for (f, core_f) in [($to as unsafe extern "C" fn(_, _, _) -> _, approach::cov_rtn_to_inertial::<$t> as fn(_, _) -> _), ($from, approach::cov_inertial_to_rtn::<$t>)] {
                    let mut cov = km;
                    assert_eq!(invoke!(f(&s, &k, &mut cov)), 0);
                    let e = core_f(s.into(), k.into())?;
                    assert_eq!([cov.xx, cov.xy, cov.xz, cov.yy, cov.yz, cov.zz].map(<$t>::to_bits), [e.xx, e.xy, e.xz, e.yy, e.yz, e.zz].map(<$t>::to_bits));
                    cov = km;
                    let negative = RmConjunctionCov3 { xx: -1.0, ..k };
                    for (x, c, code) in [(&a1, &k, 2), (&bad, &k, 257), (&s, &negative, 513), (ptr::null(), &k, 260), (ptr::null(), ptr::null(), 260), (&s, ptr::null(), 516)] {
                        assert_eq!(invoke!(f(x, c, &mut cov)), code);
                        assert_eq!([cov.xx, cov.xy, cov.xz, cov.yy, cov.yz, cov.zz].map(<$t>::to_bits), [km.xx, km.xy, km.xz, km.yy, km.yz, km.zz].map(<$t>::to_bits));
                    }
                    assert_eq!(invoke!(f(&s, &k, ptr::null_mut())), 772);
                }
                assert_eq!(size_of::<RmConjunctionState<$t>>(), 6 * $n);
                assert_eq!(offset_of!(RmConjunctionState<$t>, v), 3 * $n);
                assert_eq!(size_of::<RmConjunctionCov3<$t>>(), 6 * $n);
                assert_eq!(offset_of!(RmConjunctionCov3<$t>, zz), 5 * $n);
                assert_eq!(size_of::<RmConjunctionApproach<$t>>(), 3 * $n);
                assert_eq!(size_of::<RmConjunctionFrame<$t>>(), 9 * $n);
                Ok(())
            }
        };
    }
    suite!(double, f64, rm_conjunction_closest_approach, rm_conjunction_encounter_frame, rm_conjunction_rtn_frame, rm_conjunction_cov_rtn_to_inertial, rm_conjunction_cov_inertial_to_rtn, 8);
    suite!(single, f32, rm_conjunction_closest_approach_f32, rm_conjunction_encounter_frame_f32, rm_conjunction_rtn_frame_f32, rm_conjunction_cov_rtn_to_inertial_f32, rm_conjunction_cov_inertial_to_rtn_f32, 4);

    #[test]
    fn status_and_version() {
        for (code, name) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"), (3, c"no_convergence"), (4, c"null_pointer"), (5, c"panic"), (6, c"unknown_error"), (99, c"unknown"), (513, c"invalid_input")] {
            assert_eq!(rm_conjunction_error_kind(code), code & 255);
            // SAFETY: the function returns a static NUL-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_conjunction_error_kind_name(code)) }, name);
        }
        // SAFETY: the version is a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_conjunction_version()) }.to_bytes(), ricemath_conjunction::VERSION.as_bytes());
        assert_eq!(error_code(&Error::NoConvergence { reason: "test" }, &[]), 3);
        assert_eq!(error_code(&Error::InvalidInput { name: "missing", reason: "test" }, &["s"]), 1);
    }

    #[cfg(feature = "std")]
    #[test]
    fn panic_preserves_output() {
        let mut marker = 41;
        // SAFETY: marker is a live writable output, and the null flags match the parameter.
        let code = unsafe { call(&["out"], &[false], &mut marker, || -> Result<i32, Error> { std::panic::resume_unwind(std::boxed::Box::new(())) }) };
        assert_eq!(code, 5);
        assert_eq!(marker, 41);
    }
}
