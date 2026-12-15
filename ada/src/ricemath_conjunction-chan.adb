with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Conjunction.Support;

package body Ricemath_Conjunction.Chan
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is

   package Sup is new Ricemath_Conjunction.Support (Real, Ty);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Eps : constant Real := Real'Model_Epsilon;

   function Fail (E : Error) return Real_Result
   is (Ok => False, Err => E);

   function Value (V : Real) return Real_Result is
   begin
      if Sup.Is_Finite (V) then
         return (Ok => True, Value => V);
      end if;
      return Fail (No_Value_Error (Sup.Overflow_Text));
   end Value;

   --  The lower gamma series for shape m + 1, used when y < m + 2.
   function Lower_Gamma (Shape, Y, Log_Y : Real) return Real_Result is
      Term  : Real := 1.0;
      Sum   : Real := 1.0;
      Denom : Real := Shape;
   begin
      for Unused in 1 .. 100_000 loop
         Denom := Denom + 1.0;
         Term := Term * Y / Denom;
         Sum := Sum + Term;
         if Term <= Eps * Sum then
            return
              Value
                (Fn.Exp (-Y + Shape * Log_Y - Sup.Ln_Gamma (Shape + 1.0))
                 * Sum);
         end if;
      end loop;
      return
        Fail
          (No_Convergence_Error ("the Chan lower incomplete gamma series"));
   end Lower_Gamma;

   function Pc_Chan (E : Ty.Encounter; R : Real) return Real_Result is
      pragma Suppress (Validity_Check);
      Ok     : Boolean;
      Err    : Error;
      Det    : Real;
      D      : Real;
      X, Y   : Real;
      Log_X  : Real;
      Log_Y  : Real;
      Sum    : Real := 0.0;
      Upper  : Real := 0.0;
      M      : Real := 0.0;
   begin
      Sup.Check_Encounter (E, Ok, Err);
      if not Ok then
         return Fail (Err);
      end if;
      Sup.Check_Positive ("r", R, Ok, Err);
      if not Ok then
         return Fail (Err);
      end if;
      Det := E.SXX * E.SZZ - E.SXZ * E.SXZ;
      declare
         Yr : constant Real_Result := Value (R * R / (2.0 * Fn.Sqrt (Det)));
      begin
         if not Yr.Ok then
            return Yr;
         end if;
         Y := Yr.Value;
      end;
      D := Sup.Mahalanobis (E);
      declare
         Xr : constant Real_Result := Value (D * D / 2.0);
      begin
         if not Xr.Ok then
            return Xr;
         end if;
         X := Xr.Value;
      end;
      if X = 0.0 then
         return Value (-Sup.Exp_M1 (-Y));
      end if;
      Log_X := Fn.Log (X);
      Log_Y := Fn.Log (Y);
      for Unused in 1 .. 1_048_576 loop
         declare
            Shape : constant Real := M + 1.0;
            Gamma : Real;
            Weight, Term : Real;
         begin
            if Y < M + 2.0 then
               declare
                  G : constant Real_Result := Lower_Gamma (Shape, Y, Log_Y);
               begin
                  if not G.Ok then
                     return G;
                  end if;
                  Gamma := G.Value;
               end;
            else
               Upper := Upper + Fn.Exp (-Y + M * Log_Y - Sup.Ln_Gamma (Shape));
               Gamma := 1.0 - Upper;
            end if;
            Weight := Fn.Exp (-X + M * Log_X - Sup.Ln_Gamma (Shape));
            Term := Weight * Gamma;
            Sum := Sum + Term;
            if Shape >= 2.0 * X and then Term <= Eps * Sum / 2.0 then
               declare
                  S : constant Real_Result := Value (Sum);
               begin
                  if not S.Ok then
                     return S;
                  end if;
                  return (Ok => True, Value => Real'Min (S.Value, 1.0));
               end;
            end if;
            M := Shape;
         end;
      end loop;
      return Fail (No_Convergence_Error ("the Chan Poisson mixture"));
   end Pc_Chan;

end Ricemath_Conjunction.Chan;
