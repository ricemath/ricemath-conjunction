# Batch benchmarks

This page shows the time of the batch functions. The numbers are nanoseconds per element (lower is better).
Each number is the median of 7 runs.

- Processor family: x86-64 with AVX2 (kernel `avx2`).
- Compiler: rustc 1.100.1, release profile.
- Type: `f64`.

Command to repeat the measurement:

```
cargo bench --features simd --bench batch
```

Columns: "loop" is a loop over the scalar function. "batch scalar" is the batch function with the scalar
kernel. "batch SIMD" is the batch function with the SIMD kernel.

| function | elements | loop (ns/element) | batch scalar (ns/element) | batch SIMD (ns/element) |
| --- | --- | --- | --- | --- |
| apsis_gap_batch | 64 | 30.79 | 27.07 | 18.30 |
| apsis_gap_batch | 1000 | 37.00 | 28.56 | 18.35 |
| apsis_gap_batch | 100000 | 36.04 | 33.01 | 15.19 |
| encounter_duration_batch | 64 | 24.67 | 22.47 | 21.28 |
| encounter_duration_batch | 1000 | 24.46 | 22.01 | 20.97 |
| encounter_duration_batch | 100000 | 15.47 | 15.45 | 22.91 |

## Reading the table

- `apsis_gap_batch` gains from SIMD: about 1.5 times at 64 and 1,000 elements, and about 2.2 times at
  100,000 elements, compared with the batch with the scalar kernel.
- `encounter_duration_batch` gains little. At 64 and 1,000 elements the gain is about 5 percent.
  At 100,000 elements the SIMD kernel is slower than the scalar kernel. This function calls library math
  for each lane, so the SIMD kernel has less to gain than we expected.
- Results do not change. Each lane has the same bits as the scalar function.
- The numbers change with the machine and the load. Run the command on your own system.

## Plain scalar calls

This table shows the time per call of the three most used scalar functions, measured on the head before
any change for uncertain numbers. The numbers are nanoseconds per call (lower is better). Each number is
the median of 7 samples. A sample is the mean time of many calls in a loop. The inputs pass through
`black_box`. The type is `f64`. The compiler and the processor family are the same as above.

Command to repeat the measurement:

```
cargo bench --bench plain_calls
```

| function | ns per call |
| --- | --- |
| pc_foster | 13089.71 |
| pc_chan | 1036.58 |
| closest_approach | 57.72 |

Inputs: `pc_foster` and `pc_chan` use an encounter with miss 0.5 and 0.2, a radius of 0.05, and the
variances 0.04, 0.005 and 0.09. `closest_approach` uses two states in low Earth orbit with a relative
distance of about 1.5 length units. A later change must keep these numbers for a caller who does not use
uncertainty.
