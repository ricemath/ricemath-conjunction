# Distance in three dimensions

Status: implemented in Rust (`src/distance3.rs`, spec `spec/distance3.yaml`). Later tasks for other
languages read the signatures below. All functions are generic over `T: Float` (`f32` and `f64`).

## Rust signatures

```rust
pub fn mahalanobis_3d<T: Float>(r1: [T; 3], r2: [T; 3], c1: Cov3<T>, c2: Cov3<T>) -> Result<T, Error>
pub fn mahalanobis_3d_combined<T: Float>(r: [T; 3], c: Cov3<T>) -> Result<T, Error>
pub fn mahalanobis_3d_batch<T: Float>(
    r1: &[[T; 3]], r2: &[[T; 3]], c1: &[Cov3<T>], c2: &[Cov3<T>],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError>
pub fn mahalanobis_3d_tail<T: Float>(d: T) -> Result<T, Error>
```

- Distance: `d = sqrt(r^T C^-1 r)`, `r = r2 - r1`, `C = c1 + c2`, by a Cholesky factor `C = L L^T` and a
  forward solve `L y = r`, `d = |y|`. No inverse. Lengths in `L`, covariances in `L^2`, `d` has no unit.
- Tail: `erfc(d / sqrt 2) + sqrt(2 / pi) d exp(-d^2 / 2)`. It is not a collision probability; for one call
  `pc_foster`.
- Errors: `InvalidInput` with the name `r1`, `r2`, `c1`, `c2` (a part that is not finite, checked in this
  order); `c2` when `c1 + c2` is not positive definite (a pivot of the factor is not above 0); `r` and `c` in
  the combined form; `d` in the tail (not finite or below 0); `NoValue` when `d` is above the largest value.
  The batch form gives `BatchError` for the first slice with a wrong length and writes nothing; each lane
  holds its own `Result`.
- No allocation: the caller gives `out`. All math goes through the `Float` trait (`libm`).

## Measured accuracy

From `tests/data/distance3.tsv` and `tests/data/distance3_f32.tsv` (mpmath at 60 digits; `cargo test
--test distance3 print_accuracy -- --ignored --nocapture`). The relative error in units of `eps`:

| Type | `d`, per condition number of `C` | tail |
|---|---|---|
| `f64` | 0.86 eps | 0.96 eps |
| `f32` | 1.09 eps | 1.08 eps |

The test bound is 64 eps times the condition number of `C` (at least 1) for `d`, and 64 eps for the tail.
The fixtures reach a condition number of 1e12. The check values: the tail at `d = 2` is
0.261464129949111; a rotation of both states keeps `d`; `d` in the encounter plane is not larger than `d`
in three dimensions.

## Left out, with the reason

- `_u` and `_propagate` forms: the first-order rule exists (the gradient of `d` with respect to `r1`, `r2`
  and the covariance parts, and `dP/dd = -sqrt(2 / pi) d^2 exp(-d^2 / 2)` for the tail), but the forms of
  the crate are in `src/uncertain_geometry.rs` with their own fixtures, C header and language ports, and a
  change there is outside the file set of this task. A later task adds them.
- `_f32` names: the functions are generic, so `f32` needs no second name.
- SIMD for the batch form: the lane work is a 3 x 3 factor, and the crate has no kernel for it.
- Language ports: Rust, Go (`go/distance3.go`), Ada (`ada/src/ricemath_conjunction-distance3.ads`), WebAssembly
  and JavaScript (`mahalanobis3d`, `mahalanobis3dCombined`, `mahalanobis3dTail`) and the Excel add-in
  (`MAHALANOBIS_3D`, `MAHALANOBIS_3D_COMBINED`, `MAHALANOBIS_3D_TAIL`) have the functions now. The batch form
  is not in WebAssembly, JavaScript or Excel: a call there takes one list of numbers and has no output slice.
  The C library, C#, Java, Python, Perl, MATLAB and Octave, R, Fortran, COBOL and the native Excel XLL have the
  three single-form functions too (not the batch form: the C header has no pointer-and-length export).
- Sources: Mahalanobis (1936) and Vallado (2013) are cited with `read: none`; the equations come from the
  work request (`read: via`), and the factor and the tail form are marked derived in the spec.
