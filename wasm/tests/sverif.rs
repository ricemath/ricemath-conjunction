//! RTN covariance transport must agree with the C argument-position contract.
use ricemath_conjunction_wasm::{Fault, Num, call};

fn covariance_positions<T: Num>() -> Result<(), Box<dyn core::error::Error>> {
    for component in [12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23] {
        for bad in [f64::NAN, f64::INFINITY, -1.0] {
            if bad.is_sign_negative() && ![12, 15, 17, 18, 21, 23].contains(&component) {
                continue;
            }
            let mut args = [
                2.0, 0.0, 0.0, 0.0, 1.0, 0.0, 3.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0,
                0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0,
            ];
            *args.get_mut(component).ok_or("invalid component index")? = bad;
            let mut output = vec![123.0];
            let Err(Fault::Core(fault)) = call::<T>(27, &args, &mut output) else {
                return Err(format!("expected a covariance error at {component}").into());
            };
            let detail = fault.detail();
            assert_eq!(detail.code, if component < 18 { 769 } else { 1025 });
            // SAFETY: fault details contain a fully initialized NUL-terminated field.
            let field = unsafe { core::ffi::CStr::from_ptr(detail.field.as_ptr()) };
            assert_eq!(field.to_str()?, "c");
            assert_eq!(output, Vec::<f64>::new());
        }
    }
    Ok(())
}

#[test]
fn rtn_covariance_positions_f64() -> Result<(), Box<dyn core::error::Error>> {
    covariance_positions::<f64>()
}

#[test]
fn rtn_covariance_positions_f32() -> Result<(), Box<dyn core::error::Error>> {
    covariance_positions::<f32>()
}
