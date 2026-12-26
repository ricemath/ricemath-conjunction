# Methods of src/monte_carlo.rs

What each public function calculates and how the code does it. Functions of the forms `_u`, `_propagate` and `_batch` are `same-as` entries and have no section here.

## pc_monte_carlo

Counts hits over the supplied standard normals: the state is sampled with the Cholesky factor of the 6 x 6 covariance, each sample moves on a straight relative path, and a hit is a closest approach within r over all real time. The result holds the fraction and a two-sided Bernoulli interval with failure probability alpha. Errors: InvalidInput for bad covariance, radius, alpha or draws.

Derivation: let C = L L^T with L lower triangular (Cholesky; a zero pivot needs a zero residual column). For z with independent standard normal components, E[z] = 0 and E[z z^T] = I, so x = mean + L z has E[x] = mean and covariance L I L^T = C, and a normal vector stays normal under the linear map: x has the law N(mean, C) of the relative state. For each draw the closest approach of the straight path is the miss distance of encounter_frame, |r x (v/|v|)| (or |r| for v = 0), and the indicator H = 1 for a distance less than the radius has the mean P, the collision probability. The sum of n independent indicators gives hits/n with mean P, so the estimate is without bias; its variance is P (1 - P)/n and its standard error sqrt(P (1 - P)/n). The code does not use this normal error. Its interval comes from the bound log E exp(s (H - P)) <= s^2/8 (the variance of a tilted Bernoulli variable is at most 1/4), Markov's inequality at s = 4 d, which gives the tail exp(-2 n d^2) for each side, and a union bound on both sides, so d = sqrt(log(2/alpha)/(2 n)); it is valid for zero hits and all hits.
