# Methods of src/monte_carlo.rs

What each public function calculates and how the code does it. Functions of the forms `_u`, `_propagate` and `_batch` are `same-as` entries and have no section here.

## pc_monte_carlo

Counts hits over the supplied standard normals: the state is sampled with the Cholesky factor of the 6 x 6 covariance, each sample moves on a straight relative path, and a hit is a closest approach within r over all real time. The result holds the fraction and a two-sided Bernoulli interval with failure probability alpha. Errors: InvalidInput for bad covariance, radius, alpha or draws.
