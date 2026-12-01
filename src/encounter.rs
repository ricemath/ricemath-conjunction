//! The encounter plane: the miss point and the combined position covariance of two objects in
//! the plane normal to their relative velocity.
//!
//! Status: planned. Row `ENCOUNTER-PLANE` writes this module and its test file
//! `tests/encounter.rs`, and sets `status: implemented` in `spec/encounter.yaml`. Nothing else
//! is in this file yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn encounter_plane<T: Float>(s1: State<T>, s2: State<T>, c1: Cov3<T>, c2: Cov3<T>) -> Result<Encounter<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `encounter_plane`,
//! variants `xm`, `zm`, `sxx`, `sxz`, `szz`; 24 arguments: `s1.r`, `s1.v`, `s2.r`, `s2.v` (3
//! parts each), then `c1` and `c2` (fields `xx xy xz yy yz zz`).
//!
//! Inputs, checked first in this order: `s1`, `s2` (`crate::error::check_state`); then `c1`,
//! then `c2`, each field by field in the order `xx xy xz yy yz zz` (each finite; `xx`, `yy`,
//! `zz` at least 0), then its three 2 x 2 principal minors `xy * xy <= xx * yy`,
//! `xz * xz <= xx * zz`, `yz * yz <= yy * zz` (in `T`, in this operation order). Every failure
//! of `c1` is `crate::error::invalid("c1", ..)`, of `c2` `invalid("c2", ..)`. Then a zero
//! relative velocity is `Error::NoValue` (from the seed functions below).
//!
//! Method (design point C9 of `PLAN.md`):
//!
//! 1. `f = crate::approach::encounter_frame(s1, s2)?` and
//!    `miss = crate::approach::closest_approach(s1, s2)?.miss`.
//! 2. `xm = miss`, `zm = 0` (exactly 0: `x` is along the miss vector).
//! 3. `C = c1 + c2` (the objects are independent). For unit vectors `a`, `b` the bilinear form
//!    `a^T C b = sum_i sum_j C_ij a_i b_j`; compute it for `c1` and `c2` separately with the
//!    nine products in the order `i = x, y, z` then `j = x, y, z` and add the two results:
//!    `sxx = x^T C x`, `sxz = x^T C z`, `szz = z^T C z` with `x = f.x`, `z = f.z`.
//! 4. Each result through `crate::error::value`.
//!
//! The tolerance of the rows is `k = 128` times `eps` times the condition scale of the row.
