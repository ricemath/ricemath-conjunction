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
   --  Product of normal masses on the principal axes, half side r*sqrt(pi)/2.
   --  Lengths and r use L, covariance uses L^2; probability has no unit.
   --  Errors: Invalid_Input for encounter fields in Rust order, then r>0;
   --  principal-axis and normal-mass errors propagate; No_Value for zero
   --  minor deviation or a nonfinite product.
   function Pc_Equal_Area_Square
     (E : Ty.Encounter; R : Real) return Nrm.Real_Result;
end Ricemath_Conjunction.Square;
