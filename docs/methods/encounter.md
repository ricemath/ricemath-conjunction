# Methods of src/encounter.rs

What each public function calculates and how the code does it. Functions of the forms `_u`, `_propagate` and `_batch` are `same-as` entries and have no section here.

## encounter_plane

Projects the relative position at closest approach and the sum of the two position covariances on the plane normal to the relative velocity, with axes of encounter_frame. Output: the miss point (xm, zm) in length units and the 2 x 2 covariance (sxx, sxz, szz) in length^2. Covariances are checked for finite values, nonnegative diagonal and 2 x 2 principal minors; states for finite values and distinct velocities.
