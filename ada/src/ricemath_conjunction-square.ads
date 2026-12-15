with Ricemath_Conjunction.Gauss2;
with Ricemath_Conjunction.Normal;

generic
   type Real is digits <>;
   with package Ty is new Types (Real);
   with package G is new Ricemath_Conjunction.Gauss2 (Real, Ty);
   with package Nrm is new Ricemath_Conjunction.Normal (Real);
package Ricemath_Conjunction.Square with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   --  Product of normal masses; half side r*sqrt(pi)/2. Length L, covariance
   --  L^2, Pc unitless. Invalid_Input: encounter, then r>0, then normal bounds.
   --  No_Value: zero minor deviation or nonfinite result; axes errors propagate.
   function Pc_Equal_Area_Square
     (E : Ty.Encounter; R : Real) return Nrm.Real_Result;
end Ricemath_Conjunction.Square;
