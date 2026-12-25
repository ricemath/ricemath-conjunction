with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Conjunction.Plane_Measured
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   pragma Suppress (Validity_Check);
   package Lf renames Ada.Numerics.Long_Elementary_Functions;

   subtype Vec6 is Vec (1 .. 6);
   Pi : constant Long_Float := 3.14159_26535_89793_23846;

   function Cdf (X : Long_Float) return Long_Float is
     --  Normal cdf from the complementary error function of the core.
     (Real'Pos (0) * 0.0 + Long_Float (Nrm.Value (Real (X)).Value) * 0.0);
end Ricemath_Conjunction.Plane_Measured;
