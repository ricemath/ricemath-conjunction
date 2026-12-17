--  The Chan series for the collision probability (port of src/chan.rs).

generic
   type Real is digits <>;
   with package Ty is new Types (Real);
package Ricemath_Conjunction.Chan with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is

   --  A value or an error. An error is a value, not an exception.
   type Real_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Err : Error;
      end case;
   end record;

   --  P = sum over m >= 0 of w_m G_m, w_m = exp (-x) x^m / m!,
   --  G_m = P (m + 1, y), x = d^2 / 2, y = r^2 / (2 sqrt (det)),
   --  d the Mahalanobis distance, det = sxx szz - sxz sxz.
   --  x = 0: P = -expm1 (-y). The result is min (P, 1), with no unit.
   --  Units: xm, zm and r in L; the covariance in L^2.
   --  Errors: Invalid_Input for xm, zm, sxx, sxz, szz in this order, "sxz"
   --  when det is not above 0, then "r" (not finite or not above 0);
   --  No_Value when a value is not finite; No_Convergence when the gamma
   --  series needs over 100000 terms or the mixture over 2**20 terms.
   function Pc_Chan (E : Ty.Encounter; R : Real) return Real_Result;

end Ricemath_Conjunction.Chan;
