//! Public convergence-failure witnesses and detail recovery for both C precisions.
use ricemath_conjunction_capi as c;

macro_rules! convergence {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            let encounter = c::RmConjunctionEncounter::<$t> {
                xm: 1500.0,
                zm: 0.0,
                sxx: 1.0,
                sxz: 0.0,
                szz: 1.0,
            };
            let mut out: $t = 41.0;
            let marker = out.to_bits();
            let mut detail = c::fault_of(
                &ricemath_conjunction::Error::NoValue { reason: "dirty" },
                &[],
            )
            .detail();
            // SAFETY: encounter, output and detail are live, aligned and disjoint.
            let code =
                // SAFETY: all pointers are live, aligned and disjoint.
                unsafe { c::$call(&raw const encounter, 0.1, &raw mut out, &raw mut detail) };
            assert_eq!(code, c::RM_CONJUNCTION_NO_CONVERGENCE);
            assert_eq!(detail.code, code);
            assert_eq!(out.to_bits(), marker);
            assert_eq!(detail.set, 0);
            assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
            assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
            assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
            assert!(detail.field.iter().all(|v| *v == 0));
            // SAFETY: detail.reason is initialized and NUL terminated by the C call.
            let reason = unsafe { core::ffi::CStr::from_ptr(detail.reason.as_ptr()) };
            assert_eq!(reason, c"the Chan Poisson mixture");
            // SAFETY: null detail requests no details; other pointers remain valid.
            assert_eq!(
                // SAFETY: inputs and outputs are live, aligned and disjoint; null detail is allowed.
                unsafe {
                    c::$call(
                        &raw const encounter,
                        0.1,
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                },
                code
            );
            assert_eq!(out.to_bits(), marker);
            let valid = c::RmConjunctionEncounter {
                xm: 1.0,
                ..encounter
            };
            // SAFETY: valid, output and detail are live, aligned and disjoint.
            assert_eq!(
                // SAFETY: inputs and outputs are live, aligned and disjoint; null detail is allowed.
                unsafe { c::$call(&raw const valid, 0.1, &raw mut out, &raw mut detail) },
                c::RM_CONJUNCTION_OK
            );
            assert!(out > 0.0 && out < 1.0);
            assert_eq!(detail.code, 0);
            assert!(detail.field.iter().chain(&detail.reason).all(|v| *v == 0));
        }
    };
}
convergence!(public_chan_convergence_f64, f64, rm_conjunction_pc_chan);
convergence!(public_chan_convergence_f32, f32, rm_conjunction_pc_chan_f32);

macro_rules! screen_extremes {
    ($test:ident, $t:ty, $call:ident) => {
        #[test]
        fn $test() {
            for d in [<$t>::MIN_POSITIVE, <$t>::from_bits(1), <$t>::MAX] {
                let mut out: $t = 41.0;
                // SAFETY: out is live and aligned; null detail requests no details.
                let code = unsafe { c::$call(0.0, d, d, &raw mut out, core::ptr::null_mut()) };
                assert_eq!(code, c::RM_CONJUNCTION_OK);
                assert_eq!(out.to_bits(), <$t>::from(2_u16).to_bits());
            }
        }
    };
}
screen_extremes!(
    public_screen_extremes_f64,
    f64,
    rm_conjunction_encounter_duration
);
screen_extremes!(
    public_screen_extremes_f32,
    f32,
    rm_conjunction_encounter_duration_f32
);
