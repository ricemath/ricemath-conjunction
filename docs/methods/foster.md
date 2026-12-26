# Methods of src/foster.rs

What each public function calculates and how the code does it. Functions of the forms `_u`, `_propagate` and `_batch` are `same-as` entries and have no section here.

## pc_foster

Integral of the bivariate normal density over the disk of radius r centred at the origin, with the miss point (xm, zm) as mean. The code integrates by a composite Gauss-Legendre rule with break points over chords of the disk. Result is dimensionless. Errors as for pc_chan.
