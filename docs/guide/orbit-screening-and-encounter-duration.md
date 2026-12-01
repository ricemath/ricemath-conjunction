# Screen orbit radial gaps and encounter duration

Compute an elliptic-orbit radial gap (apsis filter) in length units with `apsis_gap`, or time inside a screening sphere on a straight relative path with `encounter_duration`.
Use the gap to screen disjoint radial shells and the duration to measure the encounter window around closest approach.

## Compute radial separation and time inside a sphere

The orbit example uses metres for semimajor axes and dimensionless eccentricities.
The duration example uses metres for miss distance and sphere radius, metres per second for relative speed, and returns seconds.
Use `closest_approach` to obtain the miss distance and relative speed from states at a common epoch.
The block propagates errors with `?` and checks tangent and outside paths.

```rust
use ricemath_conjunction::{apsis_gap, encounter_duration};
use std::io::Write;
let gap = apsis_gap(7_000_000.0_f64, 0.0, 7_100_000.0, 0.0)?;
let duration = encounter_duration(3.0_f64, 2.0, 5.0)?;
writeln!(std::io::stdout(), "radial gap={gap} m; time inside sphere={duration} s")?;
assert!(gap > 0.0);
assert_eq!(duration.to_bits(), 4.0_f64.to_bits());
assert_eq!(encounter_duration(5.0_f64, 2.0, 5.0)?.to_bits(), 0.0_f64.to_bits());
assert_eq!(encounter_duration(6.0_f64, 2.0, 5.0)?.to_bits(), 0.0_f64.to_bits());
Ok(())
```

## Supply valid inputs and handle errors

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `a1`, `a2` | L | Finite, strictly positive semimajor axes | `InvalidInput`: argument name |
| `e1`, `e2` | Dimensionless | Finite, `0 <= e < 1` | `InvalidInput`: argument name |
| `miss` | L | Finite, nonnegative | `InvalidInput`: `miss` |
| `speed` | L/t | Finite, strictly positive relative speed | `InvalidInput`: `speed` |
| `d` | L | Finite, strictly positive screening-sphere radius | `InvalidInput`: `d` |

Checks follow argument order. Correct the named argument before retrying.
`NoValue` reports a nonfinite computed result; check magnitudes and the float type.
Zero speed is invalid even for an outside path. A tangent or outside path (`miss >= d`) with valid inputs returns zero.
The non-exhaustive `Error` enum needs a fallback arm when matching variants.

## Interpret accuracy and avoid pitfalls

[PLAN](../../PLAN.md), design point C14, defines periapsis `q = a(1-e)` and apoapsis `Q = a(1+e)`.
The signed gap is `max(q1, q2) - min(Q1, Q2)`.
A positive gap means disjoint radial ranges; a gap greater than a chosen screening distance excludes an encounter within that distance.
A nonpositive gap does not establish collision: radial overlap alone says nothing about simultaneous position.
The apsis filter accepts elliptic orbits, not parabolic or hyperbolic eccentricities.

[Validation report](../validation-report.json) `worst` is absolute error / (`EPSILON * scale`), with condition-scaled fixture bounds defined in PLAN.

| Function | f64 worst | f32 worst | Fixture factor k |
|---|---|---|---|
| `apsis_gap` | 0.3390 | 0.2905 | 32 |
| `encounter_duration` | 0.0000 | 0.1343 | 32 |

These measurements describe the fixture cases; they are neither relative-error guarantees nor ULP counts and do not bound every input.
In particular, the zero f64 measurement for duration is not an exactness guarantee for other inputs.
Duration assumes straight relative motion and covers the full passage around closest approach, not the time remaining from the supplied epoch.
Pass relative speed, not an individual object's speed, and pass sphere radius, not diameter.
The screening radius is a search threshold; it need not equal the hard-body radius used for Pc.
Keep all lengths in the same unit and use a consistent time unit for speed.

## Related

[Obtain miss distance and relative speed](closest-approach-and-encounter-plane.md) · [Compute collision probability](collision-probability-foster-chan-square.md) · [Guide index](index.md).
See the [screening spec](../../spec/screen.yaml) for the defining relations and validation routes.
