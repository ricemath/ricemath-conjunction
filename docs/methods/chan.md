# Methods of src/chan.rs

What each public function calculates and how the code does it. Functions of the forms `_u`, `_propagate` and `_batch` are `same-as` entries and have no section here.

## pc_chan

Collision probability of the isotropic model with the same area as the covariance ellipse, summed term by term until the terms are below the working precision. The code works with logarithms of the terms. Inputs: Encounter and radius r > 0; the result is dimensionless. Errors: InvalidInput naming the first bad field; NoValue if the series does not converge.
