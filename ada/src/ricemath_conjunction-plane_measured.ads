with Ricemath_Conjunction.Gauss2;
with Ricemath_Conjunction.Normal;
with Ricemath_Conjunction.Square;
with Ricemath_Conjunction.Uncertain;

--  Measured overloads of Pc_Equal_Area_Square (six inputs in the plain order)
--  and Principal_2D (sxx, sxy, syy; three results). Each has an optional
--  correlation matrix.

generic
   type Real is digits <>;
   with package Ty is new Ricemath_Conjunction.Types (Real);
   with package Unc is new Ricemath_Conjunction.Uncertain (Real);
   with package G2 is new Ricemath_Conjunction.Gauss2 (Real, Ty);
   with package Nrm is new Ricemath_Conjunction.Normal (Real);
   with package Sq is new Ricemath_Conjunction.Square (Real, Ty, G2, Nrm);
package Ricemath_Conjunction.Plane_Measured with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   use Unc;

   --  The result of an operation that cannot proceed holds the same error in
   --  each of the three parts.
   type Principal_Out is record
      Var_Major : Result;
      Var_Minor : Result;
      Angle     : Result;
   end record;

   function Pc_Equal_Area_Square
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured) return Result;
   function Pc_Equal_Area_Square
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured; Corr : Correlation)
      return Result;

   function Principal_2D (Sxx, Sxy, Syy : Measured) return Principal_Out;
   function Principal_2D
     (Sxx, Sxy, Syy : Measured; Corr : Correlation) return Principal_Out;
end Ricemath_Conjunction.Plane_Measured;
