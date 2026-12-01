//! The two-dimensional probability of collision by Foster's numerical integration: the
//! probability that the Gaussian miss point falls in the disk of the hard-body radius.
//!
//! Status: planned. Row `FOSTER-PC` writes this module and its test file `tests/foster.rs`,
//! and sets `status: implemented` in `spec/foster.yaml`. Nothing else is in this file yet.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn pc_foster<T: Float>(e: Encounter<T>, r: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `pc_foster`
//! (variant `-`; arguments `xm zm sxx sxz szz r`).
//!
//! Inputs, checked first in this order: `crate::error::check_encounter(&e)`, then
//! `crate::error::check_positive("r", r)`.
//!
//! Method (design point C10 of `PLAN.md`):
//!
//! 1. Principal axes: `p = crate::gauss2::principal_2d(e.sxx, e.sxz, e.szz)?`,
//!    `s1 = sqrt(p.var_major)`, `s2 = sqrt(p.var_minor)` (`s2 == 0` gives `Error::NoValue`),
//!    `(c, s) = (cos p.angle, sin p.angle)`, `xp = e.xm c + e.zm s`, `zp = -e.xm s + e.zm c`.
//! 2. With `p = r sin t` and the half chord `h = r cos t`, the probability is
//!    `P = integral over t in [-pi/2, pi/2] of g(t)`, where
//!    `g(t) = h exp(-((p - xp) / s1)^2 / 2) / (s1 sqrt(2 pi)) * N(t)` and
//!    `N(t) = crate::normal::normal_centred(-zp / s2, h / s2)?` (the normal mass of the chord,
//!    by its centre and half width: no erf cancellation and no loss of a short width). `1 / sqrt(2
//!    pi) = FRAC_1_SQRT_2 FRAC_2_SQRT_PI / 2`.
//! 3. Break points of `[-pi/2, pi/2]`: for `j` in `[-8, -4, -2, -1, 0, 1, 2, 4, 8]`, the value
//!    `asin((xp + j s1) / r)` when the argument is in `(-1, 1)`, and `acos((|zp| + j s2) / r)`
//!    and its negative when that argument is in `(0, 1)`. Sort them with `-pi/2` and `pi/2` in a
//!    fixed array `[T; 40]`, and drop equal neighbours. No allocation.
//! 4. On each piece `[a, b]`: a composite 20-point Gauss-Legendre rule on `2^j` equal panels,
//!    `j = 0, 1, 2, ...`; stop when `|S_j - S_(j-1)| <= sqrt(EPSILON) S_j` (the error of `S_j`
//!    is then far smaller: one halving of the panels divides the error of the 20-point rule by
//!    about `2^40` on a smooth piece); at most `j = 10`, then `Error::NoConvergence`. `P` is
//!    the sum of the pieces in the order of `t`.
//! 5. The 10 positive nodes `x_i` and weights `w_i` of the 20-point rule are computed in the
//!    function (no table): Newton steps on `P_20(x)` (three-term recurrence
//!    `(n + 1) P_(n+1) = (2n + 1) x P_n - n P_(n-1)`) from `cos(pi (i - 1/4) / (20 + 1/2))`,
//!    `i = 1..10`, until the step is at most `2 EPSILON` (at most 100 steps);
//!    `w_i = 2 / ((1 - x_i^2) P_20'(x_i)^2)`, `P_20' = 20 (x P_20 - P_19) / (x^2 - 1)`.
//! 6. The result is `min(P, 1)` through `crate::error::value`.
//!
//! The break points put the peak of the density and the steep edge of the chord mass on piece
//! ends, so the rule converges also when `s1` or `s2` is much smaller than `r`. The tolerance
//! of the rows is `k = 256` times `eps` times the condition scale of the row.
