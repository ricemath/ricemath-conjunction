# Methods of src/screen.rs

What each public function calculates and how the code does it. Functions of the forms `_u`, `_propagate` and `_batch` are `same-as` entries and have no section here.

## apsis_gap

For an ellipse with semi-major axis a and eccentricity e the lowest and highest distances from the focus are q = a(1 - e) and Q = a(1 + e). The shells [q1, Q1] and [q2, Q2] have a radial gap max(q1, q2) - min(Q1, Q2); it is positive when they are disjoint. When one shell lies inside the other the difference equals -2 a e of the inner orbit. Inputs: a > 0 (length), 0 <= e < 1. Errors: InvalidInput naming a1, e1, a2 or e2.

## ellipsoid_duration

With A, B, C as in ellipsoid_entry_exit, the two roots differ by 2 sqrt(B^2 - A C)/A. The code returns this value; it is zero for a miss or tangency. Errors as for ellipsoid_entry_exit.

## ellipsoid_entry_exit

For the path dr + t dv and the axis-aligned ellipsoid with semi-axes (a, b, c), put w = (dv_x/a, dv_y/b, dv_z/c) and p = (dr_x/a, dr_y/b, dr_z/c). The path is inside when A t^2 + 2 B t + C <= 0 with A = w.w, B = p.w and C = p.p - 1. The roots are t = (-B -/+ sqrt(B^2 - A C))/A; the code forms the discriminant in a factored cross-product form and takes the second root as C/(A t1) for stability. The times are ordered and may be negative. Errors: InvalidInput dr, dv or axes; NoValue for a miss, zero relative velocity or an unrepresentable value.

## encounter_duration

On a straight relative path with miss distance m and relative speed v, the distance is sqrt(m^2 + (v t)^2) with t from the closest point. It is below d when |t| < sqrt(d^2 - m^2)/v, so the time inside the sphere is 2 sqrt(d^2 - m^2)/v. For m >= d the result is zero. Units: miss and d in length, speed in length/time. Errors: InvalidInput for miss < 0 or non-finite, speed or d not positive; NoValue for a non-finite result.

For `encounter_duration`, first evaluate the original operation order `2*sqrt((d-m)*(d+m))/v` when the squared half-chord and duration are finite normal values. This retains the established result bits on ordinary inputs. For other scales, write the half-chord divided by d as sqrt((d-m)/d) sqrt(1+m/d), which lies in [0,1]. The subtraction d-m precedes division to preserve adjacent tangent inputs. Evaluate 2(d/v) times this factor; when d/v overflows, multiply d by the factor first. When d/v is subnormal, divide d by v/2 before multiplying by the factor. These orders avoid squaring lengths and preserve representable extreme-scale results. The final finite-value check still rejects unrepresentable durations.
