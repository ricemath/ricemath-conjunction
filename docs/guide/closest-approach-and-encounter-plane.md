# Find closest approach and project the encounter plane

Compute time of closest approach (TCA), miss distance, relative speed, and encounter-plane covariance from two spacecraft states on straight relative paths; results use time, length, speed, and squared-length units.
Use `closest_approach` for geometry, `encounter_frame` for axes, and `encounter_plane` to prepare independent objects' position covariances for collision probability.

## Compute geometry and projected covariance

Here positions are metres, velocities metres per second, and covariances square metres.
The states and covariances share one inertial frame and epoch. The block propagates errors with `?`.

```rust
use ricemath_conjunction::{Cov3, State, closest_approach, encounter_frame, encounter_plane};
use std::io::Write;
let s1 = State {
    r: [0.0_f64, 0.0, 0.0],
    v: [0.0, 0.0, 0.0],
};
let s2 = State {
    r: [10.0, 3.0, 0.0],
    v: [-2.0, 0.0, 0.0],
};
let c = Cov3 {
    xx: 1.0,
    xy: 0.0,
    xz: 0.0,
    yy: 1.0,
    yz: 0.0,
    zz: 1.0,
};
let a = closest_approach(s1, s2)?;
let f = encounter_frame(s1, s2)?;
let e = encounter_plane(s1, s2, c, c)?;
writeln!(std::io::stdout(), "TCA={} s, miss={} m, speed={} m/s", a.t, a.miss, a.speed)?;
writeln!(std::io::stdout(), "frame={f:?}; encounter (m, m²)={e:?}")?;
assert_eq!((a.t, a.miss, a.speed), (5.0, 3.0, 2.0));
assert_eq!((e.xm, e.zm, e.sxx, e.sxz, e.szz), (3.0, 0.0, 2.0, 0.0, 2.0));
Ok(())
```

## Supply valid inputs and handle errors

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `s1.r`, `s2.r` | L | All components finite | `InvalidInput`: `s1` or `s2` |
| `s1.v`, `s2.v` | L/t | All components finite | `InvalidInput`: `s1` or `s2` |
| `c1`, `c2` | L² | Finite entries, nonnegative diagonal and two-by-two principal minors | `InvalidInput`: `c1` or `c2` |

Correct the named input before retrying. Equal velocities give `NoValue`; there is no single closest time.
Nonfinite computed values also give `NoValue`; check magnitudes and the chosen float type.

## Interpret accuracy and avoid pitfalls

[Validation report](../validation-report.json) `worst` values are absolute error / (`EPSILON * scale`), with condition-scaled fixture bounds from [PLAN](../../PLAN.md).

| Function | f64 worst | f32 worst | Fixture factor k |
|---|---|---|---|
| `closest_approach` | 0.3360 | 0.3591 | 32 |
| `encounter_frame` | 0.4766 | 0.5060 | 64 |
| `encounter_plane` | 0.5579 | 0.2515 | 128 |

These are fixture measurements, neither relative-error guarantees nor ULP counts, and do not bound every input.
A negative TCA means closest approach was before the epoch. This short-encounter model does not propagate orbits.
The encounter plane uses `x,z`; `y` follows relative velocity. Zero miss uses a deterministic fallback frame.
Zero covariances are accepted by projection, but Pc needs a positive definite projection.
Keep lengths consistent and pass variances, not standard deviations. Prefer `f64` for thin covariances or small relative differences; `f32` can round distinct inputs together.

## Related

[Compute disk Pc](collision-probability-foster-chan-square.md) · [Inspect covariance](covariance-principal-axes-and-mahalanobis-distance.md).
See [approach spec](../../spec/approach.yaml) and [projection spec](../../spec/encounter.yaml); `encounter_duration` takes the returned miss and speed ([function index](../../README.md#find-a-function-by-its-inputs-and-result)).
