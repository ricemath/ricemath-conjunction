//! RTN covariance transport must agree with the C argument-position contract.
use ricemath_conjunction_wasm::{Fault, Num, call};

fn covariance_positions<T: Num>() {
    for component in [12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23] {
        for bad in [f64::NAN, f64::INFINITY, -1.0] {
            if bad.is_sign_negative() && ![12, 15, 17, 18, 21, 23].contains(&component) {
                continue;
            }
            let mut args = [
                2.0, 0.0, 0.0, 0.0, 1.0, 0.0,
                3.0, 1.0, 0.0, 0.0, 0.0, 1.0,
                1.0, 0.0, 0.0, 1.0, 0.0, 1.0,
                1.0, 0.0, 0.0, 1.0, 0.0, 1.0,
            ];
            args[component] = bad;
            let mut output = vec![123.0];
            let Err(Fault::Core(fault)) = call::<T>(27, &args, &mut output) else {
                panic!("expected a covariance error at {component}");
            };
            let detail = fault.detail();
            assert_eq!(detail.code, if component < 18 { 769 } else { 1025 });
            // SAFETY: fault details contain a fully initialized NUL-terminated field.
            let field = unsafe { core::ffi::CStr::from_ptr(detail.field.as_ptr()) };
            assert_eq!(field.to_str().unwrap(), "c");
            assert!(output.is_empty());
        }
    }
}

#[test]
fn rtn_covariance_positions_f64() {
    covariance_positions::<f64>();
}

#[test]
fn rtn_covariance_positions_f32() {
    covariance_positions::<f32>();
}
