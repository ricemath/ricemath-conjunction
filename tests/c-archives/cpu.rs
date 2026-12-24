//! Says whether this processor has a given x86-64 level.
//!
//! Usage: `cpu <level>`. The level is `baseline`, `x86-64-v3` or `x86-64-v4`.
//! Exit code 0 means the processor has the level, 1 means it does not, 2 means a bad argument.
//! The word `baseline` is always true. Build with `rustc --edition 2021 -O tests/c-archives/cpu.rs`.

#[cfg(target_arch = "x86_64")]
fn has_v3() -> bool {
    std::arch::is_x86_feature_detected!("avx")
        && std::arch::is_x86_feature_detected!("avx2")
        && std::arch::is_x86_feature_detected!("bmi1")
        && std::arch::is_x86_feature_detected!("bmi2")
        && std::arch::is_x86_feature_detected!("f16c")
        && std::arch::is_x86_feature_detected!("fma")
        && std::arch::is_x86_feature_detected!("lzcnt")
        && std::arch::is_x86_feature_detected!("movbe")
}

#[cfg(target_arch = "x86_64")]
fn has_v4() -> bool {
    has_v3()
        && std::arch::is_x86_feature_detected!("avx512f")
        && std::arch::is_x86_feature_detected!("avx512bw")
        && std::arch::is_x86_feature_detected!("avx512cd")
        && std::arch::is_x86_feature_detected!("avx512dq")
        && std::arch::is_x86_feature_detected!("avx512vl")
}

#[cfg(not(target_arch = "x86_64"))]
fn has_v3() -> bool {
    false
}

#[cfg(not(target_arch = "x86_64"))]
fn has_v4() -> bool {
    false
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    let has = match level.as_str() {
        "baseline" => true,
        "x86-64-v3" => has_v3(),
        "x86-64-v4" => has_v4(),
        _ => {
            eprintln!("usage: cpu baseline|x86-64-v3|x86-64-v4");
            std::process::exit(2);
        }
    };
    println!("{level}: {}", if has { "yes" } else { "no" });
    std::process::exit(if has { 0 } else { 1 });
}
