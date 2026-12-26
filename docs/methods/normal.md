# Methods of src/normal.rs

What each public function calculates and how the code does it. Functions of the forms `_u`, `_propagate` and `_batch` are `same-as` entries and have no section here.

## normal_centred

The result is Phi(centre + half) - Phi(centre - half), computed from the centre and the half width directly so that a short interval is not lost by subtraction. Errors: InvalidInput centre when not finite; half when not finite or negative.

## normal_interval

The result is Phi(hi) - Phi(lo), with Phi the standard normal distribution function; bounds are dimensionless. The code evaluates the mass by a stable series, not by two separate values, so a short interval keeps its digits. Infinite bounds are allowed; equal bounds give zero. Errors: InvalidInput lo or hi for NaN, hi when hi < lo.

## normal_quantile

Phi(x) = p solved as normal_upper_quantile of the upper tail by symmetry: x = -upper_quantile(p). Errors: InvalidInput unless 0 < p < 1; NoValue if the iteration does not converge.

Derivation: Phi(x) = p. Since Phi(-x) = 1 - Phi(x) = Q(x), Phi(x) = p is the same as Q(-x) = p, so x = -normal_upper_quantile(p), whose derivation gives the root and the range 0 < p < 1.

## normal_upper_quantile

Inverse of Q(x) = q. The code reflects to the smaller tail, starts at sqrt(-2 ln q) (zero near one half) and applies at most eight Halley steps to the erfc equation; the stop rule is |step| <= 2 EPSILON max(|x|, 1). Errors: InvalidInput unless 0 < q < 1; NoValue if the iteration does not converge.

Derivation: the equation is f(x) = Q(x) - q = 0, with Q(x) = erfc(x/sqrt 2)/2 and the derivatives f' = -phi(x), f'' = x phi(x), phi the standard normal density (dQ/dx = -phi and d phi/dx = -x phi). Since Q is strictly decreasing, the root is unique for 0 < q < 1. Halley's method uses the second-order Taylor model: with e = f/f' the step is x_new = x - e/(1 - e f''/(2 f')). Here f''/f' = -x, so x_new = x - e/(1 + e x/2); the convergence is cubic near the root. The code reflects q > 1/2 to 1 - q and changes the sign of the result by the symmetry Q(-x) = 1 - Q(x), so x is at least 0 and the start is near the tail. The start value is from ln Q(x) close to -x^2/2 for large x: x0 = sqrt(-2 ln q), and zero near q = 1/2. The step is evaluated on the erfc form of Q, so a small q keeps its relative digits. The loop stops when |step| <= 2 EPSILON max(|x|, 1), at most eight steps, and then reports NoValue.

## normal_upper_tail

The result is Q(x) = 1 - Phi(x) = erfc(x/sqrt(2))/2. Infinite arguments give 1 or 0. Errors: InvalidInput x for NaN.
