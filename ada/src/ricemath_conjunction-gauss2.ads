--  The two-dimensional Gaussian of the encounter plane (port of src/gauss2.rs).

with Ricemath_Conjunction.Types;

generic
   type Real is digits <>;
   with package Ty is new Ricemath_Conjunction.Types (Real);
package Ricemath_Conjunction.Gauss2 with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is

   --  A value or an error. An error is a value, not an exception.
   type Principal_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Ty.Principal2;

         when False =>
            Err : Error;
      end case;
   end record;

   type Real_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Err : Error;
      end case;
   end record;

   --  Eigenvalues and angle of [[Sxx, Sxy], [Sxy, Syy]].
   --  h = sxx/2 - syy/2, d = hypot (h, sxy)
   --  var_major = sxx/2 + syy/2 + d
   --  var_minor = (sxx syy - sxy sxy) / var_major (0 when var_major = 0)
   --  angle = atan2 (sxy, h) / 2; sxy = 0: 0 when sxx >= syy, else pi/2
   --  Units: variances in L^2; the angle in radians in (-pi/2, pi/2].
   --  Errors: Invalid_Input "sxx" or "syy" (not finite or below 0), "sxy"
   --  (not finite, or not positive semidefinite); No_Value on overflow.
   function Principal_2D (Sxx, Sxy, Syy : Real) return Principal_Result;

   --  d = hypot (xm / sqrt (sxx), (zm - sxz (xm / sxx)) / sqrt (det / sxx)),
   --  det = sxx szz - sxz sxz. The result has no unit (standard deviations).
   --  Errors: Invalid_Input for xm, zm, sxx, sxz, szz in this order (the
   --  variances must be above 0), then "sxz" when det is not above 0;
   --  No_Value when the result is not finite.
   function Mahalanobis_2D (E : Ty.Encounter) return Real_Result;

   --  r^2 / (2 sqrt (det)) exp (-d^2 / 2), no unit; it can exceed 1.
   --  Errors: those of Mahalanobis_2D, then "r" (not finite or not above 0);
   --  No_Value when the result is not finite.
   function Pc_Small_Radius (E : Ty.Encounter; R : Real) return Real_Result;

end Ricemath_Conjunction.Gauss2;
