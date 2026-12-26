# Methods of src/square.rs

What each public function calculates and how the code does it. Functions of the forms `_u`, `_propagate` and `_batch` are `same-as` entries and have no section here.

## pc_equal_area_square

Probability that the miss point lies in the square of side r sqrt(pi), centred at the origin and aligned with the principal axes of the covariance. Inputs and errors as for pc_foster.

Derivation: the disk of area pi r^2 is replaced by the square of the same area, with side r sqrt(pi) and half side a = r sqrt(pi)/2, centred at the origin and aligned with the principal axes of C2. In these axes the density is the product of two one-variable normals, and the integral over the square is the product of the two interval masses: P = (Phi((a - xp)/s1) - Phi((-a - xp)/s1)) (Phi((a - zp)/s2) - Phi((-a - zp)/s2)). Each factor is a normal_centred(-xp/s1, a/s1) mass (interval centre -xp/s1, half width a/s1). The result is an approximation by definition: the square and the disk have the same area, and no more. It keeps the centre of the disk and gives a larger mass at the corners, so it differs from pc_foster; for a very small radius both tend to pi r^2 times the density at the centre.
