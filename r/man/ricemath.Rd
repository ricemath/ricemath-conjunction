\name{ricemath}
\alias{ricemath}
\alias{ricemath_call}
\alias{ricemath_version}
\alias{ricemath_function_names}
\alias{closest_approach}
\alias{encounter_frame}
\alias{rtn_frame}
\alias{cov_rtn_to_inertial}
\alias{cov_inertial_to_rtn}
\alias{encounter_plane}
\alias{principal_2d}
\alias{mahalanobis_2d}
\alias{pc_small_radius}
\alias{normal_interval}
\alias{normal_centred}
\alias{pc_foster}
\alias{pc_monte_carlo}
\alias{pc_chan}
\alias{pc_equal_area_square}
\alias{pc_max_small_radius}
\alias{apsis_gap}
\alias{encounter_duration}
\alias{pc_orientation_bounds}
\alias{pc_max_major_axis}
\alias{pc_max_orientation_scale}
\alias{pc_small_radius_scaled}
\alias{pc_dilution_scales}
\alias{normal_upper_tail}
\alias{normal_upper_quantile}
\alias{normal_quantile}
\alias{ellipsoid_entry_exit}
\alias{ellipsoid_duration}
\alias{encounter_plane_rtn}
\alias{relative_state_rtn}
\alias{miss_vector_rtn}
\alias{mahalanobis_3d}
\alias{mahalanobis_3d_combined}
\alias{mahalanobis_3d_tail}
\title{Spacecraft conjunction functions}
\description{
Each function calls the ricemath conjunction C library. A state is
\code{c(rx, ry, rz, vx, vy, vz)}, a covariance is \code{c(xx, xy, xz, yy, yz, zz)},
an encounter is \code{c(xm, zm, sxx, sxz, szz)} and a vector is \code{c(x, y, z)}.
Positions are in metres and speeds in metres per second.
}
\usage{
ricemath_version()
ricemath_function_names()
ricemath_call(name, args, single = FALSE)
closest_approach(s1, s2, single = FALSE)
encounter_frame(s1, s2, single = FALSE)
rtn_frame(s, single = FALSE)
cov_rtn_to_inertial(s, c, single = FALSE)
cov_inertial_to_rtn(s, c, single = FALSE)
encounter_plane(s1, s2, c1, c2, single = FALSE)
principal_2d(sxx, sxy, syy, single = FALSE)
mahalanobis_2d(e, single = FALSE)
pc_small_radius(e, r, single = FALSE)
normal_interval(lo, hi, single = FALSE)
normal_centred(centre, half, single = FALSE)
pc_foster(e, r, single = FALSE)
pc_monte_carlo(relative, covariance, r, normals, alpha, single = FALSE)
pc_chan(e, r, single = FALSE)
pc_equal_area_square(e, r, single = FALSE)
pc_max_small_radius(e, r, single = FALSE)
apsis_gap(a1, e1, a2, e2, single = FALSE)
encounter_duration(miss, speed, d, single = FALSE)
pc_orientation_bounds(e, r, single = FALSE)
pc_max_major_axis(e, r, single = FALSE)
pc_max_orientation_scale(e, r, single = FALSE)
pc_small_radius_scaled(e, r, k, single = FALSE)
pc_dilution_scales(e, r, threshold, single = FALSE)
normal_upper_tail(x, single = FALSE)
normal_upper_quantile(q, single = FALSE)
normal_quantile(p, single = FALSE)
ellipsoid_entry_exit(dr, dv, axes, single = FALSE)
ellipsoid_duration(dr, dv, axes, single = FALSE)
encounter_plane_rtn(s1, s2, c1_rtn, c2_rtn, single = FALSE)
relative_state_rtn(s1, s2, single = FALSE)
miss_vector_rtn(s1, s2, single = FALSE)
mahalanobis_3d(r1, r2, c1, c2, single = FALSE)
mahalanobis_3d_combined(r, c, single = FALSE)
mahalanobis_3d_tail(d, single = FALSE)
}
\arguments{
\item{name}{The function name, one of \code{ricemath_function_names()}.}
\item{args}{A list of numeric vectors, in the order of the inputs.}
\item{s, s1, s2}{States.}
\item{r, r1, r2}{Positions as c(x, y, z), in length units.}
\item{d}{Distance in standard deviations.}
\item{c, c1, c2, c1_rtn, c2_rtn}{Covariances.}
\item{e}{An encounter.}
\item{dr, dv, axes}{Vectors.}
\item{r, k, threshold, x, q, p, lo, hi, centre, half, miss, speed, d, a1, e1, a2, e2, sxx, sxy, syy}{Numbers.}
\item{single}{Use single precision (32 bit) when \code{TRUE}.}
}
\value{
A numeric vector. When the C library rejects the input, the function stops with an error
of class \code{ricemath_error}. It has the fields \code{status}, \code{field}, \code{kind}
and \code{reason}.
}
\examples{
e <- c(100, 50, 400, 0, 900)
tryCatch(pc_foster(e, -1), ricemath_error = function(err) err$kind)
}
