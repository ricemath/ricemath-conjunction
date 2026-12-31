# Three-dimensional normal tail

## mahalanobis_3d_tail_u

The plain formula is `Q(d) = erfc(d/sqrt(2)) + sqrt(2/pi) d exp(-d²/2)`.
Differentiating the two terms gives `-sqrt(2/pi) exp(-d²/2)` and
`sqrt(2/pi) (1-d²) exp(-d²/2)`. Their sum is
`Q'(d) = -sqrt(2/pi) d² exp(-d²/2)`.
For a measured distance with standard deviation `s`, first-order propagation gives
`std_dev = |Q'(d)| s`. No external source text was read for this derivation.

The implementation evaluates the derivative as `-sqrt(2/pi) (d exp(-d²/4))²`
to avoid an overflowing squared distance multiplied by an underflowed exponential.
It uses the shared uncertainty helpers, with f64 derivative arithmetic and rounding
to the caller's float type. Its nominal value comes directly from the plain call.
The function is available in both `distance3` and `uncertain`.

A `NearLimit` warning names `d` when `d - 2s < 0`. At `d = 0` the analytic
first derivative and reported standard deviation are zero. This first-order result
cannot represent higher-order variation near zero or far into an underflowed tail.

```rust
use ricemath_conjunction::{distance3::mahalanobis_3d_tail_u, uncertain::Measured};
let tail = mahalanobis_3d_tail_u(Measured::new(2.0_f64, 0.01).unwrap()).unwrap();
assert!(tail.std_dev > 0.0);
```

Given a measured distance, when the tail is evaluated, then
`tests/uncertain_distance3.rs::tail_uncertainty_matches_analytic_derivative_and_plain_bits`
checks the analytic standard deviation and the unchanged nominal bits.
The same test file covers f32 rounding, exact inputs, extreme distances, warnings,
and preservation of plain errors.
