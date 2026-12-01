# Maximize small-radius collision probability over covariance scale

Compute the dimensionless maximum small-radius collision probability (maximum Pc) after S. Alfano and its standard-deviation scale factor with `pc_max_small_radius`, using miss coordinates and radius in one length unit and covariance in squared lengths.
This varies covariance size while keeping the miss point, radius, covariance shape, and orientation fixed.

## Compute the maximum and its covariance scale

Here miss coordinates and hard-body radius are metres; covariance entries are square metres.
`pc_small_radius` evaluates the density-times-disk-area approximation at the supplied covariance.
`pc_max_small_radius` returns `PcMax { pc, k }`: the largest value of that approximation over covariance `k² C` and the scale where it occurs.
The block propagates errors with `?` and checks the zero-miss case explicitly.

```rust
use ricemath_conjunction::{Encounter, Error, pc_max_small_radius, pc_small_radius};
use std::io::Write;
let e = Encounter {
    xm: 3.0_f64,
    zm: 0.0,
    sxx: 4.0,
    sxz: 0.0,
    szz: 1.0,
};
let r = 0.01; // Hard-body disk radius in metres.
let supplied = pc_small_radius(e, r)?;
let maximum = pc_max_small_radius(e, r)?;
writeln!(std::io::stdout(), "small-radius Pc={supplied}; maximum={}, scale k={}", maximum.pc, maximum.k)?;
assert!(maximum.pc >= supplied && maximum.k > 0.0);
let zero_miss = Encounter { xm: 0.0, zm: 0.0, ..e };
assert!(matches!(pc_max_small_radius(zero_miss, r), Err(Error::NoValue { .. })));
Ok(())
```

## Supply valid inputs and handle errors

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `e.xm`, `e.zm` | L | Finite | `InvalidInput`: field name |
| `e.sxx`, `e.szz` | L² | Finite, strictly positive | `InvalidInput`: field name |
| `e.sxz` | L² | Finite; `sxx*szz - sxz² > 0` | `InvalidInput`: `sxz` |
| `r` | L | Finite, strictly positive | `InvalidInput`: `r` |

The encounter is checked before the radius. Correct the named field before retrying.
`NoValue` means zero Mahalanobis distance, which has no finite maximizing scale, or a nonfinite computed `pc` or `k`.
Handle zero miss separately rather than substituting a maximum. The non-exhaustive `Error` enum needs a fallback arm when matching variants.

## Interpret accuracy and avoid pitfalls

[PLAN](../../PLAN.md), design point C12, gives `k = d / sqrt(2)` for Mahalanobis distance `d`.
Multiply covariance entries by `k²`, not `k`; `k` scales standard deviations.
Both `pc` and `k` are dimensionless. Keep length units consistent and pass variances, not deviations.

[Validation report](../validation-report.json) `worst` is absolute error / (`EPSILON * scale`), using the condition scale and fixture bounds in PLAN.

| Function | f64 worst | f32 worst | Fixture factor k |
|---|---|---|---|
| `pc_max_small_radius` | 0.3771 | 0.2734 | 64 |
| `pc_small_radius` | 0.1519 | 0.1158 | 64 |

The fixture factor in this table is an error-bound multiplier, distinct from the returned covariance scale.
These fixture measurements are neither relative-error guarantees nor ULP counts and do not bound every input.
The small-radius approximation and its maximum can exceed one outside the small-radius regime.
This is not a maximum of the Foster disk integral or a search over covariance shape or orientation.
Use `pc_foster` for disk Pc at a fixed covariance; it does not turn this approximation into an exact disk maximum.
Thin covariances can lose a positive determinant when rounded to `f32`; choose `f64` when that distinction matters.

## Related

[Compute disk or square Pc](collision-probability-foster-chan-square.md) · [Find Mahalanobis distance](covariance-principal-axes-and-mahalanobis-distance.md) · [Guide index](index.md).
See the [Alfano spec](../../spec/alfano.yaml) and [small-radius spec](../../spec/gauss2.yaml).
The Alfano citation records `read: none` and locator `missing`; no literature accuracy claim is implied.
