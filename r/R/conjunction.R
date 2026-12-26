# R functions of the ricemath conjunction package. Each calls the C library through .Call.
# Inputs are plain numeric vectors: a state is c(rx, ry, rz, vx, vy, vz), a covariance is
# c(xx, xy, xz, yy, yz, zz), an encounter is c(xm, zm, sxx, sxz, szz), a vector is c(x, y, z).
# Set single = TRUE to use the single precision (32 bit) functions of the C library.

.function_names <- c(
  "closest_approach", "encounter_frame", "rtn_frame", "cov_rtn_to_inertial",
  "cov_inertial_to_rtn", "encounter_plane", "principal_2d", "mahalanobis_2d",
  "pc_small_radius", "normal_interval", "normal_centred", "pc_foster", "pc_chan",
  "pc_equal_area_square", "pc_max_small_radius", "apsis_gap", "encounter_duration",
  "pc_orientation_bounds", "pc_max_major_axis", "pc_max_orientation_scale",
  "pc_small_radius_scaled", "pc_dilution_scales", "normal_upper_tail",
  "normal_upper_quantile", "normal_quantile", "ellipsoid_entry_exit",
  "ellipsoid_duration", "encounter_plane_rtn", "relative_state_rtn", "miss_vector_rtn", "pc_monte_carlo",
  "mahalanobis_3d", "mahalanobis_3d_combined", "mahalanobis_3d_tail"
)

.result_names <- list(
  c("t", "miss", "speed"), NULL, NULL, c("xx", "xy", "xz", "yy", "yz", "zz"),
  c("xx", "xy", "xz", "yy", "yz", "zz"), c("xm", "zm", "sxx", "sxz", "szz"),
  c("var_major", "var_minor", "angle"), NULL, NULL, NULL, NULL, NULL, NULL, NULL,
  c("pc", "k"), NULL, NULL, c("lo", "hi"), c("pc", "k"), c("pc", "k"), NULL,
  c("lo", "hi"), NULL, NULL, NULL, c("lo", "hi"), NULL, c("xm", "zm", "sxx", "sxz", "szz"),
  c("rx", "ry", "rz", "vx", "vy", "vz"), c("x", "y", "z"),
  c("hits", "samples", "pc", "lo", "hi"), NULL, NULL, NULL
)

#' Names of the functions of the library.
#' @return A character vector.
#' @export
ricemath_function_names <- function() .function_names

#' Version of the C library.
#' @return A string.
#' @export
ricemath_version <- function() .Call(C_version_c)

#' Call a function of the library by name.
#' @param name The function name, one of `ricemath_function_names()`.
#' @param args A list of numeric vectors, in the order of the function inputs.
#' @param single Use single precision when TRUE.
#' @return The result as a numeric vector. A rejected input stops with an error of class
#'   `ricemath_error`; the error has the fields `status`, `field` and `kind`.
#' @export
ricemath_call <- function(name, args, single = FALSE) {
  fn <- match(name, .function_names)
  if (is.na(fn)) stop("unknown function: ", name, call. = FALSE)
  # The plain path first: only an argument that is not numeric makes the code look for the class.
  if (!all(vapply(args, is.numeric, logical(1L))) && any(vapply(args, .is_uncertain, logical(1L)))) {
    return(.uncertain_call(name, args, single))
  }
  res <- ricemath_raw(fn - 1L, as.numeric(unlist(args)), single)
  if (res$status != 0L) {
    msg <- paste0(name, ": ", res$kind, if (nzchar(res$field)) paste0(" (", res$field, ")") else "",
                  if (nzchar(res$reason)) paste0(": ", res$reason) else "")
    stop(structure(
      class = c("ricemath_error", "error", "condition"),
      list(message = msg, call = NULL, status = res$status, field = res$field,
           kind = res$kind, reason = res$reason)
    ))
  }
  v <- res$values
  nm <- .result_names[[fn]]
  if (!is.null(nm)) names(v) <- nm
  v
}

# The raw call: a list with status, values, field, reason and kind. It never stops on a status.
ricemath_raw <- function(fn, x, single = FALSE) {
  .Call(C_call_c, as.integer(fn), as.numeric(x), isTRUE(single))
}

#' Functions of the conjunction library
#'
#' Each function checks its inputs in the C library and stops with an error of class
#' `ricemath_error` when the C library rejects them.
#' @name ricemath
#' @param s,s1,s2 A state: `c(rx, ry, rz, vx, vy, vz)`.
#' @param c,c1,c2,c1_rtn,c2_rtn A covariance: `c(xx, xy, xz, yy, yz, zz)`.
#' @param e An encounter: `c(xm, zm, sxx, sxz, szz)`.
#' @param r,k,threshold,x,q,p,lo,hi,centre,half,miss,speed,d,a1,e1,a2,e2,sxx,sxy,syy Numbers.
#' @param dr,dv,axes A vector `c(x, y, z)`.
#' @param single Use single precision when TRUE.
#' @return A numeric vector.
NULL

#' @rdname ricemath
#' @export
closest_approach <- function(s1, s2, single = FALSE) ricemath_call("closest_approach", list(s1, s2), single)
#' @rdname ricemath
#' @export
encounter_frame <- function(s1, s2, single = FALSE) ricemath_call("encounter_frame", list(s1, s2), single)
#' @rdname ricemath
#' @export
rtn_frame <- function(s, single = FALSE) ricemath_call("rtn_frame", list(s), single)
#' @rdname ricemath
#' @export
cov_rtn_to_inertial <- function(s, c, single = FALSE) ricemath_call("cov_rtn_to_inertial", list(s, c), single)
#' @rdname ricemath
#' @export
cov_inertial_to_rtn <- function(s, c, single = FALSE) ricemath_call("cov_inertial_to_rtn", list(s, c), single)
#' @rdname ricemath
#' @export
encounter_plane <- function(s1, s2, c1, c2, single = FALSE) ricemath_call("encounter_plane", list(s1, s2, c1, c2), single)
#' @rdname ricemath
#' @export
principal_2d <- function(sxx, sxy, syy, single = FALSE) ricemath_call("principal_2d", list(sxx, sxy, syy), single)
#' @rdname ricemath
#' @export
mahalanobis_2d <- function(e, single = FALSE) ricemath_call("mahalanobis_2d", list(e), single)
#' @rdname ricemath
#' @export
pc_small_radius <- function(e, r, single = FALSE) ricemath_call("pc_small_radius", list(e, r), single)
#' @rdname ricemath
#' @export
normal_interval <- function(lo, hi, single = FALSE) ricemath_call("normal_interval", list(lo, hi), single)
#' @rdname ricemath
#' @export
normal_centred <- function(centre, half, single = FALSE) ricemath_call("normal_centred", list(centre, half), single)
#' @rdname ricemath
#' @export
pc_foster <- function(e, r, single = FALSE) ricemath_call("pc_foster", list(e, r), single)
#' @rdname ricemath
#' @export
pc_chan <- function(e, r, single = FALSE) ricemath_call("pc_chan", list(e, r), single)
#' @rdname ricemath
#' @export
pc_equal_area_square <- function(e, r, single = FALSE) ricemath_call("pc_equal_area_square", list(e, r), single)
#' @rdname ricemath
#' @export
pc_max_small_radius <- function(e, r, single = FALSE) ricemath_call("pc_max_small_radius", list(e, r), single)
#' @rdname ricemath
#' @export
apsis_gap <- function(a1, e1, a2, e2, single = FALSE) ricemath_call("apsis_gap", list(a1, e1, a2, e2), single)
#' @rdname ricemath
#' @export
encounter_duration <- function(miss, speed, d, single = FALSE) ricemath_call("encounter_duration", list(miss, speed, d), single)
#' @rdname ricemath
#' @export
pc_orientation_bounds <- function(e, r, single = FALSE) ricemath_call("pc_orientation_bounds", list(e, r), single)
#' @rdname ricemath
#' @export
pc_max_major_axis <- function(e, r, single = FALSE) ricemath_call("pc_max_major_axis", list(e, r), single)
#' @rdname ricemath
#' @export
pc_max_orientation_scale <- function(e, r, single = FALSE) ricemath_call("pc_max_orientation_scale", list(e, r), single)
#' @rdname ricemath
#' @export
pc_small_radius_scaled <- function(e, r, k, single = FALSE) ricemath_call("pc_small_radius_scaled", list(e, r, k), single)
#' @rdname ricemath
#' @export
pc_dilution_scales <- function(e, r, threshold, single = FALSE) ricemath_call("pc_dilution_scales", list(e, r, threshold), single)
#' @rdname ricemath
#' @export
normal_upper_tail <- function(x, single = FALSE) ricemath_call("normal_upper_tail", list(x), single)
#' @rdname ricemath
#' @export
normal_upper_quantile <- function(q, single = FALSE) ricemath_call("normal_upper_quantile", list(q), single)
#' @rdname ricemath
#' @export
normal_quantile <- function(p, single = FALSE) ricemath_call("normal_quantile", list(p), single)
#' @rdname ricemath
#' @export
ellipsoid_entry_exit <- function(dr, dv, axes, single = FALSE) ricemath_call("ellipsoid_entry_exit", list(dr, dv, axes), single)
#' @rdname ricemath
#' @export
ellipsoid_duration <- function(dr, dv, axes, single = FALSE) ricemath_call("ellipsoid_duration", list(dr, dv, axes), single)
#' @rdname ricemath
#' @export
encounter_plane_rtn <- function(s1, s2, c1_rtn, c2_rtn, single = FALSE) ricemath_call("encounter_plane_rtn", list(s1, s2, c1_rtn, c2_rtn), single)
#' @rdname ricemath
#' @export
relative_state_rtn <- function(s1, s2, single = FALSE) ricemath_call("relative_state_rtn", list(s1, s2), single)
#' @rdname ricemath
#' @export
miss_vector_rtn <- function(s1, s2, single = FALSE) ricemath_call("miss_vector_rtn", list(s1, s2), single)
#' @rdname ricemath
#' @export
mahalanobis_3d <- function(r1, r2, c1, c2, single = FALSE) ricemath_call("mahalanobis_3d", list(r1, r2, c1, c2), single)
#' @rdname ricemath
#' @export
mahalanobis_3d_combined <- function(r, c, single = FALSE) ricemath_call("mahalanobis_3d_combined", list(r, c), single)
#' @rdname ricemath
#' @export
mahalanobis_3d_tail <- function(d, single = FALSE) ricemath_call("mahalanobis_3d_tail", list(d), single)

#' Collision probability from supplied standard normal draws.
#' Relative state uses L and L/t; covariance is 36 row-major entries ordered
#' rx ry rz vx vy vz with blocks L^2, L^2/t, L^2/t^2. Radius uses L.
#' Normals are dimensionless, six per sample; alpha is in (0,1).
#' Coverage requires independent normal draws. No RNG or jitter is used.
#' @return Named numeric vector hits, samples, pc, lo, hi; counts are exact integers.
#' @export
pc_monte_carlo <- function(relative, covariance, r, normals, alpha, single = FALSE) {
  if (length(relative) != 6L || length(covariance) != 36L || length(r) != 1L || length(alpha) != 1L) {
    stop("relative, covariance, r and alpha require 6, 36, 1 and 1 entries", call. = FALSE)
  }
  ricemath_call("pc_monte_carlo", list(relative, covariance, r, alpha, normals), single)
}
