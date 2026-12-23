//! Benchmark of the time per call of three scalar functions. No dependency.
//! Run: `cargo bench --bench plain_calls`.
use core::hint::black_box;
use ricemath_conjunction::{Encounter, State, closest_approach, pc_chan, pc_foster};
use std::io::Write;
use std::time::Instant;

/// Median time in nanoseconds per call of `run`, over 7 samples of `reps` calls each.
fn per_call(reps: u32, mut run: impl FnMut()) -> f64 {
    let mut samples = [0.0_f64; 7];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..reps {
            run();
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(reps);
    }
    samples.sort_by(f64::total_cmp);
    samples.get(3).copied().unwrap_or(0.0)
}

fn main() {
    let e = Encounter {
        xm: 0.5_f64,
        zm: 0.2,
        sxx: 0.04,
        sxz: 0.005,
        szz: 0.09,
    };
    let s1 = State {
        r: [7000.0_f64, 100.0, 50.0],
        v: [0.5, 7.4, 0.3],
    };
    let s2 = State {
        r: [7000.5_f64, 101.0, 50.5],
        v: [0.1, -7.4, 0.5],
    };
    let mut out = std::io::stdout().lock();
    let rows = [
        (
            "pc_foster",
            per_call(20_000, || {
                black_box(pc_foster(black_box(e), black_box(0.05)).ok());
            }),
        ),
        (
            "pc_chan",
            per_call(200_000, || {
                black_box(pc_chan(black_box(e), black_box(0.05)).ok());
            }),
        ),
        (
            "closest_approach",
            per_call(1_000_000, || {
                black_box(closest_approach(black_box(s1), black_box(s2)).ok());
            }),
        ),
    ];
    for (name, ns) in rows {
        writeln!(out, "| {name} | {ns:.2} |").unwrap_or(());
    }
}
