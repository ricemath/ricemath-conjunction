with Ricemath_Conjunction.Gauss2;
with Ricemath_Conjunction.Normal;

generic
   type Real is digits <>;
   with package Ty is new Types (Real);
   with package G is new Ricemath_Conjunction.Gauss2 (Real, Ty);
   with package Nrm is new Ricemath_Conjunction.Normal (Real);
package Ricemath_Conjunction.Foster with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   --  Integral of the principal-axis density times the normal chord mass:
   --  p = r sin(t), h = r cos(t), t in [-pi/2, pi/2].
   --  A composite 20-point Gauss rule doubles panels up to ten times.
   --  Units: encounter lengths and r in L, covariance in L^2; Pc has no unit.
   --  Errors: Invalid_Input for encounter fields in Rust order, then r;
   --  No_Value for a zero minor deviation or nonfinite intermediate;
   --  No_Convergence for Legendre nodes or composite quadrature.
   function Pc_Foster (E : Ty.Encounter; R : Real) return Nrm.Real_Result;
end Ricemath_Conjunction.Foster;
