# Methods of src/alfano.rs

What each public function calculates and how the code does it. Functions of the forms `_u`, `_propagate` and `_batch` are `same-as` entries and have no section here.

## pc_dilution_scales

The two scales at which the scaled small-radius probability equals a threshold. With u = d^2/(2 k^2) the equation P(k) = threshold is of the form u exp(-u) = c; the code inverts it on both real branches of the Lambert W function (a series near u = 1, then Halley steps, on a log residual for the lower branch) and returns the two scales as [low, high]. Errors: InvalidInput for the encounter, r or the threshold; NoValue when the threshold is above the maximum or the result is not finite.

## pc_max_major_axis

Maximum of the small-radius probability over the scale of the major standard deviation only, the minor variance kept and the major axis along the miss. With rho the miss distance, s1 the major and s2 the minor standard deviation, the code returns pc = (r/rho) (r/s2) / (2 sqrt(e)) at k = rho/s1. A zero miss has no maximum (NoValue). The result is not clamped.

## pc_max_orientation_scale

Maximum of the small-radius probability over the orientation and a common scale. With rho the miss distance and s1, s2 the major and minor standard deviations, the code returns pc = (r/rho)^2 (s1/s2) / e at k = rho/(s1 sqrt(2)). A zero miss has no maximum (NoValue). The result is not clamped and is at least the two other maxima.

## pc_max_small_radius

Maximum of the small-radius probability over a scale k of the standard deviations. With covariance k^2 C, P(k) = r^2 exp(-d^2/(2 k^2)) / (2 k^2 sqrt(det C)), where d is the Mahalanobis distance of the miss point, r the radius (length) and det C in length^4. Setting dP/dk = 0 gives k = d/sqrt(2) and P = r^2 / (e d^2 sqrt(det C)). The code returns both numbers; a zero miss has no maximum (NoValue). The result is not clamped and may exceed one.

## pc_orientation_bounds

Bounds of the small-radius probability over the orientation of the covariance, with its principal standard deviations s1 >= s2 fixed. Let rho be the miss distance (length) and r the radius. The code evaluates the small-radius probability once with the miss distance on the minor axis (rho/s2 in units of the minor standard deviation) and once with it on the major axis (rho/s1) and returns the two values as [lo, hi]. Errors: InvalidInput for the encounter fields or r; NoValue for a non-finite value.

## pc_small_radius_scaled

Small-radius probability for a covariance scaled by k^2, P(k) = r^2 exp(-d^2/(2 k^2)) / (2 k^2 sqrt(det C)); k is a dimensionless factor on the standard deviations and must be positive and finite.
