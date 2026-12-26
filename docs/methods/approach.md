# Methods of src/approach.rs

What each public function calculates and how the code does it. Functions of the forms `_u`, `_propagate` and `_batch` are `same-as` entries and have no section here.

## closest_approach

Let dr = r2 - r1 and dv = v2 - v1 (length and length/time). Both objects move on straight lines, so the separation is s(t) = dr + t dv. Then |s|^2 = |dr|^2 + 2 t dr.dv + t^2 |dv|^2. Its derivative 2 dr.dv + 2 t |dv|^2 is zero at t = -dr.dv / |dv|^2, and the second derivative 2 |dv|^2 is positive, so this is the minimum. The code returns t (time units, negative when the objects already move apart), the miss |dr + t dv| and the speed |dv|. Equal velocities (|dv| = 0) have no single time and give NoValue. Non-finite input gives InvalidInput named s1 or s2.

## cov_inertial_to_rtn

With F as in cov_rtn_to_inertial, q = F p gives C_rtn = F C_inertial F^T. The code forms this product (units length^2). Errors as for cov_rtn_to_inertial.

## cov_rtn_to_inertial

Let F be the matrix whose rows are the RTN axes of rtn_frame, so that a vector in RTN components is q = F p. A covariance of p is C_inertial; since p = F^T q, C_inertial = F^T C_rtn F. The code forms this product (units length^2). Errors: InvalidInput for non-finite s, then non-finite c or negative variances; NoValue for an undefined frame or a non-finite result.

## encounter_frame

Three perpendicular unit axes of the encounter: y along the relative velocity v2 - v1, x along the miss vector, z = x cross y. A zero miss uses a deterministic fallback axis, as the module documentation says. Inputs: two finite states at one epoch with distinct velocities. Errors: InvalidInput for s1 or s2; NoValue for equal velocities.

Derivation: let dr = r2 - r1 and dv = v2 - v1 be the relative position and velocity at the epoch; the relative path is dr + t dv. The squared distance |dr + t dv|^2 has derivative 2 dv.(dr + t dv), zero at t* = -dr.dv/|dv|^2, and its second derivative 2|dv|^2 is positive, so t* is the minimum. The miss vector m = dr + t* dv then has m.dv = dr.dv + t* |dv|^2 = 0: it is normal to dv. The code sets y = dv/|dv| (needs |dv| > 0, else NoValue). Put n = dr x y. Since dr = m + a y for some number a (the part of dr along y is the part that the time t* removes), n = m x y. When n is not zero, z = n/|n| is a unit vector normal to both m and y. As m is normal to y, |m x y| = |m|, so z = (m/|m|) x y, and x = y x z = y x ((m/|m|) x y) = m/|m| by the triple-product rule a x (b x c) = b (a.c) - c (a.b) with y.y = 1 and y.m = 0. So (x, y, z) is an orthonormal right-handed frame (x x y = z) with x along the miss vector. When n = 0, m = 0 (a zero miss; dr is parallel to y) and any unit vector normal to y is a valid x. The code takes the coordinate axis e_k with the smallest |y_k|, subtracts its part along y, x = (e_k - y_k y)/|e_k - y_k y|, and z = x x y. The choice of the least |y_k| keeps |e_k - y_k y|^2 = 1 - y_k^2 at least 2/3, so the division does not lose digits. The choice is deterministic, and the miss distance does not depend on it.

## encounter_plane_rtn

Rotates each RTN position covariance to inertial axes with cov_rtn_to_inertial (using the state of its own object) and then calls encounter_plane. Errors of both pass through.

Derivation: a covariance C_rtn given on the radial, transverse and normal axes of one object is the covariance of the vector e_rtn = F e, where F is the matrix whose rows are the RTN axes written in the inertial frame (rtn_frame of the state of that object) and e is the inertial error. F is orthogonal, so e = F^T e_rtn and C = F^T C_rtn F = Q C_rtn Q^T with Q = F^T, whose columns are the axes. Each object uses its own state for Q. The two inertial covariances then enter encounter_plane, whose derivation gives the projection on the plane normal to the relative velocity.

## miss_vector_rtn

The closest approach of closest_approach is at t = -dr.dv/|dv|^2 and the miss vector is dr + t dv. The code multiplies this vector by the matrix F of rtn_frame(s1) at the epoch; the frame is not propagated. Errors: InvalidInput s1 or s2; errors of rtn_frame and closest_approach pass through.

## relative_state_rtn

Object 2 relative to object 1: dr = r2 - r1 and dv = v2 - v1, both multiplied by the matrix F of rtn_frame(s1). The velocity has no correction for the rotation of the frame. Equal states are allowed. Errors: InvalidInput s1 or s2; frame errors pass through.

## rtn_frame

For position r and velocity v the axes are x = r/|r|, z = (r cross v)/|r cross v| and y = z cross x. The returned rows form the inertial-to-RTN matrix. The inputs are scaled before the cross product. Errors: InvalidInput `s` for a non-finite state; NoValue for zero position, zero angular momentum or a non-finite result.
