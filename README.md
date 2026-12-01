# ricemath-conjunction

Conjunction geometry and the probability of collision in Rust for `f32` and `f64`: the closest approach of
two objects on straight lines and the encounter frame; the encounter plane with the combined position
covariance; the principal axes, the Mahalanobis distance and the small-radius probability of collision; the
two-dimensional probability of collision of a hard-body disk by Foster's numerical integration, the Chan
series and the equal-area square; the maximum small-radius probability over a covariance scale factor
(after Alfano); and two screening filters. The inputs are states and covariances that the caller gives:
there is no orbit propagation. `no_std`, no allocation, no unsafe code, results bit-identical on every
platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API (the `Float` trait, the error type, the state, covariance and
encounter structs, small vector helpers), the closest approach and the encounter frame, the 2 x 2
covariance forms with the small-radius probability, the normal mass of an interval, the oracle fixtures of
every planned function and the gate. The SkyBuild factory writes the other functions row by row
(`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits and a second, independent mpmath route,
against numpy or scipy in float64, and by properties (an orthonormal frame, invariance under a shift or a
swap of the objects, scaling laws, symmetries, limits). Each tolerance is a small multiple of the rounding
unit times the condition scale of the row; the textbook forms fail it where their cancellation is larger
than the condition of the problem (the minor eigenvalue of a thin covariance, the `erf` difference in the
tails or for a short interval; `PLAN.md` lists the cases). There is no comparison with another conjunction
tool yet.

```rust
use ricemath_conjunction::{Encounter, State, closest_approach, pc_small_radius};

let s1 = State { r: [0.0_f64, 0.0, 0.0], v: [0.0, 0.0, 0.0] };
let s2 = State { r: [10.0, 3.0, 0.0], v: [-2.0, 0.0, 0.0] };
let a = closest_approach(s1, s2).unwrap(); // t = 5, miss = 3, speed = 2
let e = Encounter { xm: a.miss, zm: 0.0, sxx: 4.0, sxz: 0.0, szz: 1.0 };
let pc = pc_small_radius(e, 0.01).unwrap(); // about 8.1e-6
```

The crate is unit-neutral: give all lengths in one unit `L` and all times in one unit `t`; a speed is then
in `L / t` and a variance in `L^2`. Angles are in radians.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
