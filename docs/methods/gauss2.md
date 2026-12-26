# Methods of src/gauss2.rs

What each public function calculates and how the code does it. Functions of the forms `_u`, `_propagate` and `_batch` are `same-as` entries and have no section here.

## mahalanobis_2d

For the miss point m = (xm, zm) and covariance C the Mahalanobis distance is sqrt(m^T C^-1 m), dimensionless (in standard deviations). The code uses the Cholesky form of the 2 x 2 matrix. A zero miss gives zero. Errors: InvalidInput naming the first bad field; the determinant sxx szz - sxz^2 must be positive.

## pc_small_radius

The bivariate normal density at the miss point m is f(m) = exp(-d^2/2)/(2 pi sqrt(det C)), d the Mahalanobis distance. For a disk of radius r small against the standard deviations the density is nearly constant over the disk, so P = pi r^2 f(m) = r^2 exp(-d^2/2)/(2 sqrt(det C)). The result is not clamped and is not valid for large r. Errors: InvalidInput naming the first bad field, or r not positive.

## principal_2d

For the symmetric matrix [[sxx, sxy], [sxy, syy]] the characteristic equation is l^2 - (sxx + syy) l + (sxx syy - sxy^2) = 0. Its roots are l = (sxx + syy)/2 +/- sqrt(((sxx - syy)/2)^2 + sxy^2): the major and minor variances (length^2). The major axis makes the angle 0.5 atan2(2 sxy, sxx - syy) with the x axis, in (-pi/2, pi/2]. The code uses the form var_minor = det/var_major to avoid loss of digits. Errors: InvalidInput sxx or syy (not finite or negative), sxy (not finite or sxy^2 > sxx syy).
