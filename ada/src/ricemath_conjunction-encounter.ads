with Ricemath_Conjunction.Approach;

--  The miss point and combined position covariance on the encounter plane.

generic
   type Real is digits <>;
   with package Ty is new Types (Real);
   with package A is new Ricemath_Conjunction.Approach (Real, Ty);
package Ricemath_Conjunction.Encounter with
    SPARK_Mode =>
      Off  --  Floating point arithmetic is outside the proof model.
is
   --  xm = miss (L), zm = 0 (L); covariance = a^T C1 b + a^T C2 b (L^2).
   --  Invalid_Input checks s1, s2, c1, c2 in order. Covariances need finite
   --  entries, nonnegative diagonals and nonnegative 2x2 principal minors.
   --  No_Value: equal velocities or nonfinite geometry/projection.
   function Encounter_Plane
     (S1, S2 : Ty.State; C1, C2 : Ty.Cov3) return A.Encounter_Result;
end Ricemath_Conjunction.Encounter;
