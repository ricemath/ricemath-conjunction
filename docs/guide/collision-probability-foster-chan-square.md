# Compute collision probability with Foster, Chan, or an equal-area square

Compute dimensionless spacecraft collision probability (Pc) from an encounter-plane Gaussian and a hard-body radius using J. L. Foster's disk integration, F. K. Chan's equal-area isotropic series, or an equal-area square estimate.
Choose `pc_foster` to retain covariance anisotropy in the disk integral; `pc_chan` approximates that covariance by an isotropic model, while `pc_equal_area_square` changes the integration region.

## Compute and print the three probabilities

The miss coordinates and disk radius below are metres; covariance entries are square metres.
Start with `encounter_plane` if you have states and position covariances. The block propagates errors with `?`.

```rust
use ricemath_conjunction::{Encounter, pc_chan, pc_equal_area_square, pc_foster};
use std::io::Write;
let e = Encounter {
    xm: 3.0_f64,
    zm: 0.0,
    sxx: 4.0,
    sxz: 0.0,
    szz: 1.0,
};
let r = 0.01; // Hard-body disk radius in metres.
let foster = pc_foster(e, r)?;
let chan = pc_chan(e, r)?;
let square = pc_equal_area_square(e, r)?;
writeln!(std::io::stdout(), "Pc: Foster={foster}, Chan={chan}, square={square}")?;
for p in [foster, chan, square] {
    assert!((0.0..=1.0).contains(&p));
}
Ok(())
```

## Supply valid inputs and handle errors

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `e.xm`, `e.zm` | L | Finite | `InvalidInput`: field name |
| `e.sxx`, `e.szz` | L² | Finite, strictly positive | `InvalidInput`: field name |
| `e.sxz` | L² | Finite; `sxx*szz - sxz² > 0` | `InvalidInput`: `sxz` |
| `r` | L | Finite, strictly positive | `InvalidInput`: `r` |

Correct `InvalidInput` before retrying. Internal normal-mass checks can also report `centre` or `half`.
`NoValue` reports a nonfinite computed value or, for Foster/square, a zero minor deviation: inspect scale and conditioning.
`NoConvergence` reports an iteration limit in Foster or Chan; return that failure to the caller rather than substituting zero or silently switching models.

## Interpret accuracy and avoid pitfalls

[Validation report](../validation-report.json) `worst` is absolute error / (`EPSILON * scale`), using the condition scale and fixture factor k in [PLAN](../../PLAN.md).

| Function | f64 worst | f32 worst | Fixture factor k |
|---|---|---|---|
| `pc_foster` | 0.5755 | 0.3409 | 256 |
| `pc_chan` | 0.3950 | 0.4653 | 128 |
| `pc_equal_area_square` | 0.5486 | 0.2807 | 128 |

Each is validated against its own defining model. These measurements do not bound Chan/square error against the disk integral, guarantee every input, or measure relative error or ULPs.
Pass variances, not standard deviations; keep radius and covariance length units consistent.
The square side is `r * sqrt(pi)`; its input is still the disk radius. Zero miss is valid; zero radius is rejected.
The specs include thin and correlated covariances. `f32` rounding can erase a small determinant or underflow a tail; use `f64` when those values matter.
`pc_small_radius` is a separate density-times-area approximation and can exceed one outside its small-radius regime.

## Related

[Prepare an encounter](closest-approach-and-encounter-plane.md) · [Inspect covariance and distance](covariance-principal-axes-and-mahalanobis-distance.md) · [Normal interval mass](normal-interval-probability.md).
See the [Foster](../../spec/foster.yaml), [Chan](../../spec/chan.yaml), and [square](../../spec/square.yaml) specs; `pc_small_radius` and `pc_max_small_radius` are in the [function index](../../README.md#find-a-function-by-its-inputs-and-result).
