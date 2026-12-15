--  The exact helpers of the Rust Float trait: fabs, copysign, round, sqrt.
--  IEEE 754 gives one result for each of them, so no libm port is needed.
--  The other helpers (exp, log, sin and so on) need a libm port: see PLAN.md.

generic
   type Real is digits <>;
package Ricemath_Conjunction.Float_Ops with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is

   function Fabs (X : Real) return Real;

   function Copysign (X, Sign : Real) return Real;

   --  Round half away from zero, as libm round.
   function Round (X : Real) return Real;

   --  Correctly rounded square root. A negative X gives NaN.
   function Sqrt (X : Real) return Real;

end Ricemath_Conjunction.Float_Ops;
