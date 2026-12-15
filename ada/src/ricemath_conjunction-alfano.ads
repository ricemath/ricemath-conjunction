--  Small-radius collision probability over covariance scales and
--  orientations, after Alfano (port of src/alfano.rs).
--  With covariance k^2 C:
--  P(k) = r^2 exp (-d^2 / (2 k^2)) / (2 k^2 sqrt (det)).
--  Units: xm, zm and r in L; the covariance in L^2; k and Pc have no unit.

with Ricemath_Conjunction.Gauss2;

generic
   type Real is digits <>;
   with package Ty is new Types (Real);
   with package G is new Ricemath_Conjunction.Gauss2 (Real, Ty);
package Ricemath_Conjunction.Alfano with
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

   type Pc_Max_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Ty.Pc_Max;

         when False =>
            Err : Error;
      end case;
   end record;

   type Pair is array (1 .. 2) of Real;

   type Pair_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Pair;

         when False =>
            Err : Error;
      end case;
   end record;

   --  d = Mahalanobis distance; q = r / d; det = sxx szz - sxz sxz.
   --  pc = q^2 / (e sqrt (det)) and k = d / sqrt (2): the maximum over k.
   --  Errors: Invalid_Input for the encounter fields, then "r"; No_Value
   --  for zero miss or a result that is not finite.
   function Pc_Max_Small_Radius
     (E : Ty.Encounter; R : Real) return Pc_Max_Result;

   --  [min, max] of the small-radius Pc over rotations of the covariance,
   --  for miss along the minor or the major axis.
   --  Errors: as Pc_Max_Small_Radius; No_Value for a zero eigenvalue.
   function Pc_Orientation_Bounds
     (E : Ty.Encounter; R : Real) return Pair_Result;

   --  Maximum over k for the major axis along the miss, minor variance kept:
   --  pc = (r / rho) (r / s2) / (2 sqrt (e)), k = rho / s1.
   --  Errors: as Pc_Max_Small_Radius; No_Value for zero miss or eigenvalue.
   function Pc_Max_Major_Axis
     (E : Ty.Encounter; R : Real) return Pc_Max_Result;

   --  Maximum over orientation and scale: pc = (r / rho)^2 (s1 / s2) / e,
   --  k = rho / (s1 sqrt (2)).
   --  Errors: as Pc_Max_Major_Axis.
   function Pc_Max_Orientation_Scale
     (E : Ty.Encounter; R : Real) return Pc_Max_Result;

   --  Pc at covariance k^2 C: (r/k)^2 / (2 sqrt (det)) exp (-(d/k)^2 / 2).
   --  Errors: encounter fields, then "r", then "k"; No_Value if not finite.
   function Pc_Small_Radius_Scaled
     (E : Ty.Encounter; R, K : Real) return Real_Result;

   --  The scales [k_low, k_high] where the Pc equals the threshold, from
   --  both real branches of the Lambert W function.
   --  Errors: encounter fields, "r", "threshold"; No_Value for zero miss, a
   --  threshold above the maximum or a value not finite; No_Convergence
   --  when the Halley iteration needs over 32 steps.
   function Pc_Dilution_Scales
     (E : Ty.Encounter; R, Threshold : Real) return Pair_Result;

end Ricemath_Conjunction.Alfano;
