//! Conjunction geometry and probability of collision for `f32` and `f64`.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The closest approach of two objects whose relative motion is linear over the encounter, the
//! encounter frame and the encounter plane with the combined position covariance; the
//! two-dimensional probability of collision by Foster's numerical integration, the Chan series
//! and the equal-area square; the small-radius probability and its maximum over a covariance
//! scale factor (after Alfano); and two screening filters. Every function returns a value or an
//! [`Error`]. The functions are generic over the sealed trait [`Float`]. The inputs are states
//! and covariances that the caller gives: there is no orbit propagation in this crate.
//!
//! The crate is unit-neutral: give all lengths in one unit `L` and all times in one unit `t`; a
//! speed is then in `L / t` and a variance in `L^2`. Angles are in radians.
//!
//! All public functions are available at the crate root and through their modules.
//!
//! Root imports cover the complete public function API and its input types.
//!
//! ```
//! use ricemath_conjunction::{
//!     closest_approach, encounter_frame, encounter_plane, principal_2d, mahalanobis_2d,
//!     pc_small_radius, normal_interval, normal_centred, pc_foster, pc_chan,
//!     pc_max_small_radius, pc_equal_area_square, apsis_gap, encounter_duration,
//!     State, Cov3, Encounter,
//! };
//! ```
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_conjunction::{Encounter, State, closest_approach, mahalanobis_2d};
//! let s1 = State { r: [0.0_f64, 0.0, 0.0], v: [0.0, 0.0, 0.0] };
//! let s2 = State { r: [10.0, 3.0, 0.0], v: [-2.0, 0.0, 0.0] };
//! assert_eq!(closest_approach(s1, s2).unwrap().miss, 3.0);
//! let e = Encounter { xm: 3.0_f32, zm: 0.0, sxx: 9.0, sxz: 0.0, szz: 1.0 };
//! assert_eq!(mahalanobis_2d(e).unwrap(), 1.0);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
// Without the feature `simd` the crate has `#![forbid(unsafe_code)]`. With it, only the modules
// `src/simd/x86_64.rs` and `src/simd/aarch64.rs` have unsafe code (intrinsics need it); no other file has any.
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]

mod error;
mod float;
mod number;
mod types;
mod vector;

pub mod alfano;
pub mod approach;
pub mod batch;
pub mod chan;
pub mod distance3;
pub mod encounter;
pub mod foster;
pub mod gauss2;
pub mod monte_carlo;
pub mod normal;
pub mod screen;
pub mod square;
pub mod uncertain;
pub mod uncertain_geometry;

pub use uncertain::{
    Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
};

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use types::{Approach, Cov3, Encounter, Frame, PcMax, Principal2, State};

// Root-level re-exports of the public functions.
pub use alfano::pc_max_small_radius;
pub use approach::{closest_approach, encounter_frame};
pub use batch::{BatchError, apsis_gap_batch, batch_kernel, encounter_duration_batch};
pub use chan::pc_chan;
pub use distance3::{
    mahalanobis_3d, mahalanobis_3d_batch, mahalanobis_3d_combined, mahalanobis_3d_tail,
};
pub use encounter::encounter_plane;
pub use foster::pc_foster;
pub use gauss2::{mahalanobis_2d, pc_small_radius, principal_2d};
pub use normal::{normal_centred, normal_interval};

pub use screen::{apsis_gap, encounter_duration};
pub use square::pc_equal_area_square;

// Generated number forms of the public functions.
pub use alfano::{
    pc_dilution_scales_ratio, pc_max_major_axis_ratio, pc_max_orientation_scale_ratio,
    pc_max_small_radius_ratio, pc_orientation_bounds_ratio, pc_small_radius_scaled_ratio,
};
pub use chan::pc_chan_ratio;
pub use distance3::mahalanobis_3d_tail_ratio;
pub use foster::pc_foster_ratio;
pub use gauss2::{pc_small_radius_ratio, principal_2d_ratio};
pub use monte_carlo::pc_monte_carlo_ratio;
pub use normal::{
    normal_centred_ratio, normal_interval_ratio, normal_quantile_ratio,
    normal_upper_quantile_ratio, normal_upper_tail_ratio,
};
pub use screen::{apsis_gap_ratio, encounter_duration_ratio};
pub use square::pc_equal_area_square_ratio;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
