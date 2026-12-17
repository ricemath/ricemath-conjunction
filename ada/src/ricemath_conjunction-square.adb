with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Conjunction.Support;

package body Ricemath_Conjunction.Square
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   pragma Suppress (Validity_Check);  --  IEEE infinity and NaN are values
   package Sup is new Ricemath_Conjunction.Support (Real, Ty);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Pi64 : constant Long_Float := 3.141592653589793;

   function Pc_Equal_Area_Square
     (E : Ty.Encounter; R : Real) return Nrm.Real_Result
   is
      Ok                              : Boolean;
      Err                             : Error;
      Axes                            : G.Principal_Result;
      S1, S2, Cos_A, Sin_A, Xp, Zp, A : Real;
      Major, Minor                    : Nrm.Real_Result;
   begin
      Sup.Check_Encounter (E, Ok, Err);
      if not Ok then
         return (False, Err);
      end if;
      Sup.Check_Positive ("r", R, Ok, Err);
      if not Ok then
         return (False, Err);
      end if;
      Axes := G.Principal_2D (E.SXX, E.SXZ, E.SZZ);
      if not Axes.Ok then
         return (False, Axes.Err);
      end if;
      S1 := Fn.Sqrt (Axes.Value.Var_Major);
      S2 := Fn.Sqrt (Axes.Value.Var_Minor);
      if S2 = 0.0 then
         return (False, No_Value_Error ("the minor standard deviation is 0"));
      end if;
      Cos_A := Fn.Cos (Axes.Value.Angle);
      Sin_A := Fn.Sin (Axes.Value.Angle);
      Xp := E.XM * Cos_A + E.ZM * Sin_A;
      Zp := -E.XM * Sin_A + E.ZM * Cos_A;
      A := R * Fn.Sqrt (Real (Pi64)) * 0.5;
      Major := Nrm.Normal_Centred (-Xp / S1, A / S1);
      if not Major.Ok then
         return Major;
      end if;
      Minor := Nrm.Normal_Centred (-Zp / S2, A / S2);
      if not Minor.Ok then
         return Minor;
      end if;
      return Nrm.Value (Major.Value * Minor.Value);
   end Pc_Equal_Area_Square;
end Ricemath_Conjunction.Square;
