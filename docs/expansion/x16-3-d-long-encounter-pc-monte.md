# x16: 3-D / long-encounter Pc and Monte Carlo Pc

Status 2026-12-22: Rust caller-draw Monte Carlo is implemented under the owner's
CONJ-MONTE-CARLO-RS authorization. The earlier exclusion applied to release 0.1.

## Rust signatures

```rust
pub fn pc_monte_carlo<T: Float>(
    relative: State<T>,
    covariance: [[T; 6]; 6],
    r: T,
    normals: &[T],
    alpha: T,
) -> Result<MonteCarlo<T>, Error>

pub struct MonteCarlo<T> {
    pub hits: usize,
    pub samples: usize,
    pub pc: T,
    pub interval: [T; 2],
}
```

Both items live in `ricemath_conjunction::monte_carlo`; the function is module-qualified,
like the other post-release expansion functions. They support `f32` and `f64` with
no allocation, no RNG, no new dependency and no change to existing functions.

The mean is the relative state at a common epoch. The symmetric covariance is ordered
`rx ry rz vx vy vz`; blocks have units `L^2`, `L^2/t` and `L^2/t^2`. Exact zero pivots
are allowed only with zero residuals. Near-singular inputs can fail floating-point
Cholesky elimination; the implementation never adds jitter or changes the covariance.
The caller gives six finite independent standard normals for every sample. Every sample
uses the minimum distance along the straight relative path over all real time;
strictly less than the positive combined radius is a hit. Stationary samples use their
position distance. Counts are `usize`, with sample count at most `2^24` for `f32` or
`2^53` for `f64` so it converts exactly. Invalid inputs identify the argument; a
nonfinite arithmetic result returns `NoValue` without partial counts.

`alpha` is a two-sided failure probability in `(0,1)`. The binomial interval uses the
derived exponential tail bound, with half width `sqrt(log(2/alpha)/(2n))` clipped to
`[0,1]`. It is conservative and requires IID normal draws for its statistical meaning.
There is no fitted constant. Deterministic inputs give repeatable counts, without a
coverage claim. The module explains sample requirements for rare collision events.

## Validation

`tests/monte_carlo.rs` replays exact rational closest-time minima and 60-digit mpmath
confidence endpoints from `tools/oracle/gen_monte_carlo.py`, independently cross-checked
with numpy projection. The generated file is `tests/data/monte_carlo.tsv`; the fixture
checker verifies its data and generator hashes without requiring oracle dependencies.
The same cases test both float types with a fixed 64-eps absolute bound and exact counts.
Properties include known counts, repeatability, strict boundary exclusion, correlated
state errors, deterministic velocity, stationary samples, invalid inputs and containment
of the existing Foster disk probability for a short encounter.

## Language bindings

The C library and Java expose both precisions. The Excel XLL exposes double precision,
with numeric ranges for the relative state, covariance and caller draws. Their tests
read `tests/data/monte_carlo.tsv` in place and check invalid inputs. Other language
bindings remain pending.

## Left out

- Curved or propagated long-encounter paths: the authorized model is straight relative motion.
- A separate instantaneous 3-D volume-probability API: this task samples path collisions.
- Built-in random-number generation: draws belong to the caller, preserving the dependency rule.
- Tighter binomial intervals and adaptive stopping: the implemented bound is derived without
  source constants and requires no iterative special function or state between calls.
- wasm, Python, Go, Ada, Perl, MATLAB/Octave, the Office.js add-in and other language
  bindings remain work for the language expansion.
