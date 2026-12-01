# Compute standard normal interval probability

Compute dimensionless standard normal interval probability (Gaussian mass) from lower and upper bounds with `normal_interval`, or from a centre and half width with `normal_centred`, all in standard-deviation coordinates.
Use the centred form when a short interval is already specified by its centre and width; use bounds for intervals with infinite endpoints.

## Compute and print interval masses

These inputs are standardized coordinates, with no physical units.
For a physical normal variable, first subtract its mean and divide by its positive standard deviation; divide the physical half width by that deviation as well.
The block propagates errors with `?`.

```rust
use ricemath_conjunction::{normal_centred, normal_interval};
use std::io::Write;
let bounded = normal_interval(-1.0_f64, 1.0)?;
let centred = normal_centred(0.0_f64, 1.0)?;
let upper_half = normal_interval(0.0_f64, f64::INFINITY)?;
writeln!(std::io::stdout(), "mass: bounds={bounded}, centred={centred}, upper half={upper_half}")?;
assert_eq!(bounded.to_bits(), centred.to_bits());
assert_eq!(upper_half.to_bits(), 0.5_f64.to_bits());
assert_eq!(normal_centred(0.0_f64, 0.0)?.to_bits(), 0.0_f64.to_bits());
Ok(())
```

## Supply valid inputs and handle errors

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `lo` | Standard deviations, dimensionless | Any non-NaN value, including infinity | `InvalidInput`: `lo` |
| `hi` | Standard deviations, dimensionless | Non-NaN and `hi >= lo`, including infinity | `InvalidInput`: `hi` |
| `centre` | Standard deviations, dimensionless | Finite | `InvalidInput`: `centre` |
| `half` | Standard deviations, dimensionless | Finite, nonnegative | `InvalidInput`: `half` |

Correct the named argument before retrying. Equal bounds and zero half width return zero.
The functions document `NoValue` for a nonfinite result, which does not occur for valid inputs.
The non-exhaustive `Error` enum also requires a fallback arm if you match variants instead of propagating them.

## Interpret accuracy and avoid pitfalls

[Validation report](../validation-report.json) `worst` is absolute error / (`EPSILON * scale`); [PLAN](../../PLAN.md) defines the condition scale and fixture bounds.

| Function | f64 worst | f32 worst | Fixture factor k |
|---|---|---|---|
| `normal_interval` | 0.7193 | 0.3787 | 32 |
| `normal_centred` | 0.6420 | 0.8101 | 32 |

These fixture measurements are not relative-error guarantees, ULP counts, or bounds for every interval.
Do not pass metres directly or pass the full width as `half`. Infinite bounds are accepted only by `normal_interval`.
The spec includes tails to 40 and intervals of length `1e-10`; these are test cases, not a supported-range cutoff.
Forming `centre - half` and `centre + half` can lose a short interval, especially in `f32`. Pass centre and half width directly when available.
Very small tail masses can underflow in the chosen type; `f64` retains a wider range than `f32`.

## Related

[Compute disk or square Pc](collision-probability-foster-chan-square.md) · [Inspect covariance and standardized distance](covariance-principal-axes-and-mahalanobis-distance.md).
See the [normal spec](../../spec/normal.yaml); `pc_foster` uses centred chord masses and `pc_equal_area_square` multiplies two centred masses ([function index](../../README.md#find-a-function-by-its-inputs-and-result)).
