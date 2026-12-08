//! probe
use ricemath_conjunction::normal::normal_upper_quantile;
#[test]
fn probe() {
    for q in [0.25_f32, 0.75] {
        let x = normal_upper_quantile(q).unwrap();
        println!("f32 {q} {x:e} {:08x}", x.to_bits());
    }
    for q in [0.25_f64, 0.75] {
        let x = normal_upper_quantile(q).unwrap();
        println!("f64 {q} {x:e} {:016x}", x.to_bits());
    }
}
