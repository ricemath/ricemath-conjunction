# Find covariance principal axes and Mahalanobis distance

Compute the principal axes (covariance eigenvalues in squared-length units and orientation in radians) and the dimensionless Mahalanobis miss distance in standard deviations for an encounter-plane Gaussian.
Use `principal_2d` to inspect the covariance ellipse and `mahalanobis_2d` to account for its shape when measuring the miss.

## Compute ellipse variances and normalized miss distance

Here the miss coordinates are metres and covariance entries are square metres.
`Encounter` uses `x,z`; pass its `sxz` as the `sxy` argument of the general two-axis `principal_2d` function.
The block propagates errors with `?`.

```rust
use ricemath_conjunction::{Encounter, mahalanobis_2d, principal_2d};
use std::io::Write;
let e = Encounter {
    xm: 3.0_f64,
    zm: 0.0,
    sxx: 4.0,
    sxz: 0.0,
    szz: 1.0,
};
let axes = principal_2d(e.sxx, e.sxz, e.szz)?;
let d = mahalanobis_2d(e)?;
writeln!(std::io::stdout(), "axes (m², rad)={axes:?}; Mahalanobis distance={d}")?;
assert!(axes.var_major >= axes.var_minor && axes.var_minor > 0.0);
assert!(d > 0.0 && d.is_finite());
Ok(())
```

## Supply valid inputs and handle errors

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `principal_2d`: `sxx`, `syy` | L² | Finite, nonnegative | `InvalidInput`: field name |
| `principal_2d`: `sxy` | L² | Finite; `sxy² <= sxx*syy` | `InvalidInput`: `sxy` |
| `mahalanobis_2d`: `e.xm`, `e.zm` | L | Finite | `InvalidInput`: field name |
| `mahalanobis_2d`: `e.sxx`, `e.szz` | L² | Finite, strictly positive | `InvalidInput`: field name |
| `mahalanobis_2d`: `e.sxz` | L² | Finite; `sxx*szz - sxz² > 0` | `InvalidInput`: `sxz` |

Correct the field named by `InvalidInput`; do not replace a singular covariance with a fabricated positive variance.
`NoValue` means a computed result is outside the float type's finite range; inspect magnitudes and consider `f64`.

## Interpret accuracy and avoid pitfalls

[Validation report](../validation-report.json) `worst` is absolute error / (`EPSILON * scale`), with condition-scaled fixture bounds from [PLAN](../../PLAN.md).

| Function | f64 worst | f32 worst | Fixture factor k |
|---|---|---|---|
| `principal_2d` | 0.4578 | 0.2339 | 32 |
| `mahalanobis_2d` | 0.2889 | 0.1636 | 64 |

These are fixture measurements, not relative errors, ULP counts, or guarantees for every covariance.
Eigenvalues are variances, not standard deviations; angle is in `(-pi/2, pi/2]` from the first axis toward the second.
Mahalanobis output is distance, not squared distance or metres. Zero miss returns zero.
`principal_2d` accepts singular and zero matrices; Mahalanobis distance and Pc require positive definite covariance.
The spec includes thin ellipses and near-singular correlation. Even the stable minor-eigenvalue form cannot recover information lost when `f32` rounds inputs; use `f64` for such cases.

## Related

[Project states and covariances](closest-approach-and-encounter-plane.md) · [Compute disk Pc](collision-probability-foster-chan-square.md) · [Standard normal intervals](normal-interval-probability.md).
See the [Gaussian spec](../../spec/gauss2.yaml); `pc_small_radius` uses this covariance and miss distance ([function index](../../README.md#find-a-function-by-its-inputs-and-result)).
