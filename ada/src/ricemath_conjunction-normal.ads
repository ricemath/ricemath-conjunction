--  Standard normal probabilities and inverse probabilities.

generic
   type Real is digits <>;
package Ricemath_Conjunction.Normal with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   type Real_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Err : Error;
      end case;
   end record;
   --  Checked arithmetic result; No_Value if X is not finite.
   function Value (X : Real) return Real_Result;
   --  Phi (hi) - Phi (lo), dimensionless; infinite bounds are allowed.
   --  Short widths use 2 h phi(c) sum He_n(c) h^n / (n+1)!.
   --  Errors: NaN lo, NaN hi, then hi < lo are Invalid_Input;
   --  a nonfinite result is No_Value.
   function Normal_Interval (Lo, Hi : Real) return Real_Result;
   --  Phi (centre+half) - Phi (centre-half), dimensionless.
   --  Errors: nonfinite centre, then nonfinite or negative half are
   --  Invalid_Input; a nonfinite result is No_Value.
   function Normal_Centred (Centre, Half : Real) return Real_Result;
   --  Q(x) = erfc (x / sqrt(2)) / 2, dimensionless, including infinities.
   --  Errors: NaN x is Invalid_Input.
   function Normal_Upper_Tail (X : Real) return Real_Result;
   --  Solve Q(x) = q in standard deviations, by eight Halley steps.
   --  Errors: q outside (0,1) is Invalid_Input; failure to converge or
   --  a nonfinite result is No_Value.
   function Normal_Upper_Quantile (Q : Real) return Real_Result;
   --  Solve Phi(x) = p by -Normal_Upper_Quantile(p), standard deviations.
   --  Errors: p outside (0,1) is Invalid_Input; failure to converge or
   --  a nonfinite result is No_Value.
   function Normal_Quantile (P : Real) return Real_Result;
end Ricemath_Conjunction.Normal;
