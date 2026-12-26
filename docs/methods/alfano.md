# Methods of src/alfano.rs

What each public function calculates and how the code does it. Functions of the forms `_u`, `_propagate` and `_batch` are `same-as` entries and have no section here.

## pc_dilution_scales

The two scales at which the scaled small-radius probability equals a threshold. With u = d^2/(2 k^2) the equation P(k) = threshold is of the form u exp(-u) = c; the code inverts it on both real branches of the Lambert W function (a series near u = 1, then Halley steps, on a log residual for the lower branch) and returns the two scales as [low, high]. Errors: InvalidInput for the encounter, r or the threshold; NoValue when the threshold is above the maximum or the result is not finite.

Derivation: put w = d^2/(2 k^2). Then 1/(2 k^2) = w/d^2, and the small-radius formula of pc_small_radius_scaled becomes P = (r^2/(d^2 sqrt(det C))) w exp(-w). The equation P = threshold is w exp(-w) = c with c = threshold d^2 sqrt(det C)/r^2. The function w exp(-w) is 0 at w = 0, grows to its maximum 1/e at w = 1 (derivative (1 - w) exp(-w)) and then falls to 0. For 0 < c < 1/e there are exactly two roots, one in (0, 1) and one above 1; for c above 1/e there is none (NoValue, and 1/e corresponds to the maximum of pc_max_small_radius). The substitution y = -w gives y exp(y) = -c, so y = W(-c), with W the Lambert function: w = -W0(-c) in the branch with w < 1 (W0 >= -1) and w = -W_-1(-c) with w > 1 (W_-1 <= -1). Because k^2 = d^2/(2w), the larger w gives the smaller scale: the two scales are k = d/sqrt(2 w), low for the branch W_-1 and high for the branch W0. The code evaluates the two branches by a series near w = 1 and by Halley steps.

## pc_max_major_axis

Maximum of the small-radius probability over the scale of the major standard deviation only, the minor variance kept and the major axis along the miss. With rho the miss distance, s1 the major and s2 the minor standard deviation, the code returns pc = (r/rho) (r/s2) / (2 sqrt(e)) at k = rho/s1. A zero miss has no maximum (NoValue). The result is not clamped.

Derivation: only the major standard deviation is scaled, s1 to s = k s1, and the minor standard deviation s2 is kept; the miss lies on the major axis at the distance rho. The density at the centre of the disk is exp(-rho^2/(2 s^2))/(2 pi s s2), so P(s) = r^2 exp(-rho^2/(2 s^2))/(2 s s2). Its logarithm has the derivative rho^2/s^3 - 1/s = (rho^2 - s^2)/s^3, which is positive for s < rho and negative above, so the maximum is at s = rho, that is k = rho/s1. There P = r^2 exp(-1/2)/(2 rho s2) = (r/rho)(r/s2)/(2 sqrt(e)). A zero miss has no maximum (NoValue).

## pc_max_orientation_scale

Maximum of the small-radius probability over the orientation and a common scale. With rho the miss distance and s1, s2 the major and minor standard deviations, the code returns pc = (r/rho)^2 (s1/s2) / e at k = rho/(s1 sqrt(2)). A zero miss has no maximum (NoValue). The result is not clamped and is at least the two other maxima.

Derivation: P is largest for the smallest d^2, which is rho^2/s1^2 (see pc_orientation_bounds), the miss on the major axis. Put this into the maximum over the scale of pc_max_small_radius, P = r^2/(e d^2 sqrt(det C)) with det C = s1^2 s2^2: P = r^2 s1^2/(e rho^2 s1 s2) = (r/rho)^2 (s1/s2)/e. The scale is k = d/sqrt 2 = rho/(s1 sqrt 2). A larger d^2 gives a smaller maximum, so this is the largest value over the orientation and the common scale; it is at least the value of pc_max_major_axis, which has one more condition.

## pc_max_small_radius

Maximum of the small-radius probability over a scale k of the standard deviations. With covariance k^2 C, P(k) = r^2 exp(-d^2/(2 k^2)) / (2 k^2 sqrt(det C)), where d is the Mahalanobis distance of the miss point, r the radius (length) and det C in length^4. Setting dP/dk = 0 gives k = d/sqrt(2) and P = r^2 / (e d^2 sqrt(det C)). The code returns both numbers; a zero miss has no maximum (NoValue). The result is not clamped and may exceed one.

Derivation: put q = k^2. Then P = A exp(-d^2/(2q))/q with A = r^2/(2 sqrt(det C)) (the small-radius formula of pc_small_radius_scaled). ln P = ln A - d^2/(2q) - ln q, so d(ln P)/dq = d^2/(2 q^2) - 1/q = (d^2 - 2q)/(2 q^2). It is positive for q < d^2/2 and negative above, so the only stationary point q = d^2/2, that is k = d/sqrt 2, is the maximum. There P = A exp(-1) 2/d^2 = r^2/(e d^2 sqrt(det C)). A zero miss has d = 0 and P(q) = A/q grows without a bound as q goes to 0: no maximum (NoValue).

## pc_orientation_bounds

Bounds of the small-radius probability over the orientation of the covariance, with its principal standard deviations s1 >= s2 fixed. Let rho be the miss distance (length) and r the radius. The code evaluates the small-radius probability once with the miss distance on the minor axis (rho/s2 in units of the minor standard deviation) and once with it on the major axis (rho/s1) and returns the two values as [lo, hi]. Errors: InvalidInput for the encounter fields or r; NoValue for a non-finite value.

Derivation: with the principal standard deviations s1 >= s2 fixed and the miss distance rho fixed, the squared Mahalanobis distance of a miss point at the angle phi from the major axis is d^2 = rho^2 (cos^2 phi/s1^2 + sin^2 phi/s2^2). It is a weighted mean of rho^2/s1^2 and rho^2/s2^2, so it lies between them: rho^2/s1^2 (miss on the major axis) and rho^2/s2^2 (miss on the minor axis). The determinant does not change with the orientation. For a fixed scale the small-radius probability falls when d^2 grows (the factor exp(-d^2/(2 k^2)) is decreasing), so the smallest value is at d = rho/s2 and the largest at d = rho/s1; the code returns [lo, hi] in this order, each one evaluated by the small-radius formula with k = 1.

## pc_small_radius_scaled

Small-radius probability for a covariance scaled by k^2, P(k) = r^2 exp(-d^2/(2 k^2)) / (2 k^2 sqrt(det C)); k is a dimensionless factor on the standard deviations and must be positive and finite.

Derivation: for a radius r much smaller than the standard deviations the density of N(mu, k^2 C) is nearly constant on the disk, so P is the area pi r^2 times the density at the centre of the disk (the origin): density = exp(-d^2/(2 k^2))/(2 pi k^2 sqrt(det C)), where d^2 = mu^T C^(-1) mu is the squared Mahalanobis distance of the miss point (the covariance k^2 C gives the quadratic form d^2/k^2 and the determinant k^4 det C, whose square root is k^2 sqrt(det C)). Hence P(k) = r^2 exp(-d^2/(2 k^2))/(2 k^2 sqrt(det C)). The formula is a first-order approximation in r/(k s2) and can exceed 1 when this is not small; the code does not clamp.
