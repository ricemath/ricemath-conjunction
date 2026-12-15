//! Benchmark of the batch functions: a loop over the scalar function, the batch with the scalar kernel
//! and the batch with the SIMD kernel. No dependency. Run: `cargo bench --features simd --bench batch`.
use core::hint::black_box;
use ricemath_conjunction::{
    Error, apsis_gap, apsis_gap_batch, batch_kernel, encounter_duration, encounter_duration_batch,
};
use std::io::Write;
use std::time::Instant;

const SIZES: [usize; 3] = [64, 1_000, 100_000];

type Lanes = Vec<Result<f64, Error>>;

/// Median time in nanoseconds per element of `run`, which handles `n` elements.
fn per_element(n: usize, mut run: impl FnMut()) -> f64 {
    let reps = (2_000_000 / n).max(3);
    let mut samples = [0.0_f64; 7];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..reps {
            run();
        }
        let total = start.elapsed().as_secs_f64() * 1e9;
        *sample = total
            / f64::from(u32::try_from(reps).unwrap_or(u32::MAX))
            / f64::from(u32::try_from(n).unwrap_or(u32::MAX));
    }
    samples.sort_by(f64::total_cmp);
    samples.get(3).copied().unwrap_or(0.0)
}

/// Deterministic inputs in `[lo, hi)` from a linear congruential sequence.
fn series(n: usize, lo: f64, hi: f64, seed: u64) -> Vec<f64> {
    let mut state = seed;
    (0..n)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let unit = f64::from(u32::try_from(state >> 40).unwrap_or(0)) / 16_777_216.0;
            lo + (hi - lo) * unit
        })
        .collect()
}

/// Time the batch call with the scalar kernel, then with the SIMD kernel.
fn timed(n: usize, loop_ns: f64, call: &dyn Fn(&mut Lanes)) -> [f64; 3] {
    let mut res: Lanes = vec![Ok(0.0); n];
    #[cfg(feature = "simd")]
    ricemath_conjunction::batch::batch_force_scalar(true);
    let scalar_ns = per_element(n, || call(black_box(&mut res)));
    #[cfg(feature = "simd")]
    ricemath_conjunction::batch::batch_force_scalar(false);
    let simd_ns = per_element(n, || call(black_box(&mut res)));
    [loop_ns, scalar_ns, simd_ns]
}

fn row(out: &mut impl Write, name: &str, n: usize, times: [f64; 3]) {
    let [loop_ns, scalar_ns, simd_ns] = times;
    let _ = writeln!(
        out,
        "| {name} | {n} | {loop_ns:.2} | {scalar_ns:.2} | {simd_ns:.2} |"
    );
}

fn main() {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let _ = writeln!(out, "kernel: {}", batch_kernel());
    let _ = writeln!(
        out,
        "| function | elements | loop (ns/element) | batch scalar (ns/element) | batch SIMD (ns/element) |"
    );
    let _ = writeln!(out, "| --- | --- | --- | --- | --- |");
    for n in SIZES {
        let a1 = series(n, 6_800.0, 42_000.0, 1);
        let e1 = series(n, 0.0, 0.7, 2);
        let a2 = series(n, 6_800.0, 42_000.0, 3);
        let e2 = series(n, 0.0, 0.7, 4);
        let mut res: Lanes = vec![Ok(0.0); n];
        let loop_ns = per_element(n, || {
            for ((((r, &a), &b), &c), &d) in res.iter_mut().zip(&a1).zip(&e1).zip(&a2).zip(&e2) {
                *r = apsis_gap(black_box(a), black_box(b), black_box(c), black_box(d));
            }
            black_box(&mut res);
        });
        let times = timed(n, loop_ns, &|res| {
            let _ = apsis_gap_batch(&a1, &e1, &a2, &e2, res);
        });
        row(&mut out, "apsis_gap_batch", n, times);

        let miss = series(n, 0.0, 5.0, 5);
        let speed = series(n, 1.0, 15.0, 6);
        let d = series(n, 6.0, 12.0, 7);
        let loop_ns = per_element(n, || {
            for (((r, &m), &s), &x) in res.iter_mut().zip(&miss).zip(&speed).zip(&d) {
                *r = encounter_duration(black_box(m), black_box(s), black_box(x));
            }
            black_box(&mut res);
        });
        let times = timed(n, loop_ns, &|res| {
            let _ = encounter_duration_batch(&miss, &speed, &d, res);
        });
        row(&mut out, "encounter_duration_batch", n, times);
    }
}
