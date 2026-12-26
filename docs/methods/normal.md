# Methods of src/normal.rs

What each public function calculates and how the code does it. Functions of the forms `_u`, `_propagate` and `_batch` are `same-as` entries and have no section here.

## normal_centred

The result is Phi(centre + half) - Phi(centre - half), computed from the centre and the half width directly so that a short interval is not lost by subtraction. Errors: InvalidInput centre when not finite; half when not finite or negative.

## normal_interval

The result is Phi(hi) - Phi(lo), with Phi the standard normal distribution function; bounds are dimensionless. The code evaluates the mass by a stable series, not by two separate values, so a short interval keeps its digits. Infinite bounds are allowed; equal bounds give zero. Errors: InvalidInput lo or hi for NaN, hi when hi < lo.

## normal_quantile

Phi(x) = p solved as normal_upper_quantile of the upper tail by symmetry: x = -upper_quantile(p). Errors: InvalidInput unless 0 < p < 1; NoValue if the iteration does not converge.

## normal_upper_quantile

Inverse of Q(x) = q. The code reflects to the smaller tail, starts at sqrt(-2 ln q) (zero near one half) and applies at most eight Halley steps to the erfc equation; the stop rule is |step| <= 2 EPSILON max(|x|, 1). Errors: InvalidInput unless 0 < q < 1; NoValue if the iteration does not converge.

## normal_upper_tail

The result is Q(x) = 1 - Phi(x) = erfc(x/sqrt(2))/2. Infinite arguments give 1 or 0. Errors: InvalidInput x for NaN.
