# Reachability of the fixed inner iteration limits

This is a bound on the two inner limits in the original Chan/Foster APIs,
not a claim that their outer iterations always converge.

Foster's `quadrature<T>()` has no arguments. Its ten positive nodes depend only
on the sealed type (`f32` or `f64`), libm constants and a fixed recurrence.
Successful public `pc_foster` calls in both types therefore establish that these
same node iterations terminate for every call that reaches quadrature. Encounter
and radius inputs cannot select another node calculation. The public quadrature
failure witnesses in `d3_pc_foster_bounded_convergence_search` concern the outer
composite integration, which does depend on the encounter.

Chan's outer loop visits at most 1,048,576 exact integer shapes, starting at one.
It calls the lower-gamma series only when `0 <= y < shape + 1`. The denominator
at series step j is `shape + j`. Up to step 14,000 these integer additions are
exact in either type. In exact arithmetic the first factor is at most one and
all following factors decrease. For the last 7,000 of these 14,000 steps each
factor is at most

`R = (1,048,576 + 1) / (1,048,576 + 7,001)`.

The earlier factors are at most one. Each step has one multiplication and one
division. Bounding each normal rounding factor by `1 + EPSILON` (a conservative
full epsilon rather than half epsilon) bounds the computed final term by

`B = R^7000 (1 + EPSILON)^28000`.

The test `d3_inner_iteration_reachability_bound` evaluates this bound with libm
and checks it is below f64 EPSILON even with the larger f32 rounding factor.
The sum starts at one and never decreases; hence `term <= EPSILON * sum` must
hold by this point, before the limit of 100,000 steps. There is no overflow:
terms have factors at most one apart from these rounding factors, and y is at
most 1,048,577. If a term enters the subnormal range earlier, it is already far
below EPSILON; neither a subnormal rounding nor underflow to zero can prevent
the stopping test. y=0 stops on the first term. Thus no public input can reach
this lower-gamma iteration-limit error in either sealed type under these limits.

The test also checks the implementation's loop bounds, recurrence and dispatch
condition, so changing those assumptions invalidates this proof. The observed
public Chan Poisson-mixture and Foster composite-integration failures remain
active tests; no iteration limit or error variant was changed.
