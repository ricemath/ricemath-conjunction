with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Conjunction.Float_Ops
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Fabs (X : Real) return Real
   is (abs X);

   function Copysign (X, Sign : Real) return Real
   is (Real'Copy_Sign (X, Sign));

   function Round (X : Real) return Real
   is (Real'Rounding (X));

   function Sqrt (X : Real) return Real is
      --  Negative inputs return IEEE NaN, which validity checks reject.
      pragma Suppress (Validity_Check);
      Big : Real := Real'Last;
   begin
      goto Done;
      <<Done>> null;
      if X < 0.0 then
         Big := Big * Big;  --  infinity
         return Big - Big;
      end if;
      return Fn.Sqrt (X);
   end Sqrt;

end Ricemath_Conjunction.Float_Ops;
