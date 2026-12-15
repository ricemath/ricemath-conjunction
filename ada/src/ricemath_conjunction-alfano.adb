with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Conjunction.Float_Ops;
with Ricemath_Conjunction.Support;

package body Ricemath_Conjunction.Alfano
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is

   pragma Suppress (Validity_Check);  --  IEEE infinity and NaN are values here

   package Ops is new Ricemath_Conjunction.Float_Ops (Real);
   package Sup is new Ricemath_Conjunction.Support (Real, Ty);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   E_64          : constant Long_Float := 2.718281828459045;
   Inv_Sqrt2     : constant Long_Float := 0.7071067811865476;
   Const_E       : constant Real := Real (E_64);
   Frac_1_Sqrt_2 : constant Real := Real (Inv_Sqrt2);
   Half          : constant Real := 0.5;
   Eps           : constant Real := Real'Model_Epsilon;

   function Fail_R (E : Error) return Real_Result
   is (Ok => False, Err => E);

   function Fail_M (E : Error) return Pc_Max_Result
   is (Ok => False, Err => E);

   function Fail_P (E : Error) return Pair_Result
   is (Ok => False, Err => E);

   Zero_Miss : constant String := "zero miss distance has no maximum";

   function No_Val return Error
   is (No_Value_Error (Sup.Overflow_Text));

   --  The checks of the encounter, then of r.
   procedure Check
     (E : Ty.Encounter; R : Real; Ok : out Boolean; Err : out Error) is
   begin
      Sup.Check_Encounter (E, Ok, Err);
      if Ok then
         Sup.Check_Positive ("r", R, Ok, Err);
      end if;
   end Check;

   --  value (): the result must be finite.
   function Finite (V : Real) return Boolean
   is (Sup.Is_Finite (V));

   function Pc_Max_Small_Radius
     (E : Ty.Encounter; R : Real) return Pc_Max_Result
   is
      Ok  : Boolean;
      Err : Error;
   begin
      Check (E, R, Ok, Err);
      if not Ok then
         return Fail_M (Err);
      end if;
      declare
         D   : constant Real := Sup.Mahalanobis (E);
         Q   : constant Real := R / D;
         Det : constant Real := E.SXX * E.SZZ - E.SXZ * E.SXZ;
         Pc  : Real;
         K   : Real;
      begin
         if D = 0.0 then
            return Fail_M (No_Value_Error (Zero_Miss));
         end if;
         Pc := Q * Q / (Const_E * Ops.Sqrt (Det));
         if not Finite (Pc) then
            return Fail_M (No_Val);
         end if;
         K := D * Frac_1_Sqrt_2;
         if not Finite (K) then
            return Fail_M (No_Val);
         end if;
         return (Ok => True, Value => (Pc => Pc, K => K));
      end;
   end Pc_Max_Small_Radius;

   --  Small-radius Pc at distance t, principal deviations s1 and s2.
   function Pc_At (R, S1, S2, T : Real) return Real_Result is
      V : constant Real :=
        (R / S1) * (R / S2) * Half * Fn.Exp (-(T * T) * Half);
   begin
      if Finite (V) then
         return (Ok => True, Value => V);
      end if;
      return Fail_R (No_Val);
   end Pc_At;

   type Axes (Ok : Boolean := False) is record
      case Ok is
         when True =>
            S1, S2, Rho : Real;

         when False =>
            Err : Error;
      end case;
   end record;

   --  Principal deviations and miss of a checked encounter.
   function Shape_Axes (E : Ty.Encounter) return Axes is
      P : constant G.Principal_Result := G.Principal_2D (E.SXX, E.SXZ, E.SZZ);
   begin
      if not P.Ok then
         return (Ok => False, Err => P.Err);
      end if;
      declare
         S1 : constant Real := Ops.Sqrt (P.Value.Var_Major);
         S2 : constant Real := Ops.Sqrt (P.Value.Var_Minor);
      begin
         if S2 = 0.0 then
            return
              (Ok  => False,
               Err => No_Value_Error ("a covariance eigenvalue is zero"));
         end if;
         return
           (Ok => True, S1 => S1, S2 => S2, Rho => Sup.Hypot (E.XM, E.ZM));
      end;
   end Shape_Axes;

   function Pc_Orientation_Bounds
     (E : Ty.Encounter; R : Real) return Pair_Result
   is
      Ok  : Boolean;
      Err : Error;
   begin
      Check (E, R, Ok, Err);
      if not Ok then
         return Fail_P (Err);
      end if;
      declare
         A : constant Axes := Shape_Axes (E);
      begin
         if not A.Ok then
            return Fail_P (A.Err);
         end if;
         declare
            Lo : constant Real_Result := Pc_At (R, A.S1, A.S2, A.Rho / A.S2);
         begin
            if not Lo.Ok then
               return Fail_P (Lo.Err);
            end if;
            declare
               Hi : constant Real_Result :=
                 Pc_At (R, A.S1, A.S2, A.Rho / A.S1);
            begin
               if not Hi.Ok then
                  return Fail_P (Hi.Err);
               end if;
               return (Ok => True, Value => [Lo.Value, Hi.Value]);
            end;
         end;
      end;
   end Pc_Orientation_Bounds;

   function Pc_Max_Major_Axis (E : Ty.Encounter; R : Real) return Pc_Max_Result
   is
      Ok  : Boolean;
      Err : Error;
   begin
      Check (E, R, Ok, Err);
      if not Ok then
         return Fail_M (Err);
      end if;
      declare
         A : constant Axes := Shape_Axes (E);
      begin
         if not A.Ok then
            return Fail_M (A.Err);
         elsif A.Rho = 0.0 then
            return Fail_M (No_Value_Error (Zero_Miss));
         end if;
         declare
            Pc : constant Real :=
              (R / A.Rho) * (R / A.S2) * Half / Ops.Sqrt (Const_E);
            K  : constant Real := A.Rho / A.S1;
         begin
            if not (Finite (Pc) and then Finite (K)) then
               return Fail_M (No_Val);
            end if;
            return (Ok => True, Value => (Pc => Pc, K => K));
         end;
      end;
   end Pc_Max_Major_Axis;

   function Pc_Max_Orientation_Scale
     (E : Ty.Encounter; R : Real) return Pc_Max_Result
   is
      Ok  : Boolean;
      Err : Error;
   begin
      Check (E, R, Ok, Err);
      if not Ok then
         return Fail_M (Err);
      end if;
      declare
         A : constant Axes := Shape_Axes (E);
      begin
         if not A.Ok then
            return Fail_M (A.Err);
         elsif A.Rho = 0.0 then
            return Fail_M (No_Value_Error (Zero_Miss));
         end if;
         declare
            Q  : constant Real := R / A.Rho;
            Pc : constant Real := Q * Q * (A.S1 / A.S2) / Const_E;
            K  : constant Real := A.Rho / A.S1 * Frac_1_Sqrt_2;
         begin
            if not (Finite (Pc) and then Finite (K)) then
               return Fail_M (No_Val);
            end if;
            return (Ok => True, Value => (Pc => Pc, K => K));
         end;
      end;
   end Pc_Max_Orientation_Scale;

   function Pc_Small_Radius_Scaled
     (E : Ty.Encounter; R, K : Real) return Real_Result
   is
      Ok  : Boolean;
      Err : Error;
   begin
      Check (E, R, Ok, Err);
      if Ok then
         Sup.Check_Positive ("k", K, Ok, Err);
      end if;
      if not Ok then
         return Fail_R (Err);
      end if;
      declare
         D   : constant Real := Sup.Mahalanobis (E) / K;
         Q   : constant Real := R / K;
         Det : constant Real := E.SXX * E.SZZ - E.SXZ * E.SXZ;
         V   : constant Real :=
           Q * Q / (2.0 * Ops.Sqrt (Det)) * Fn.Exp (-(D * D) * Half);
      begin
         if not Finite (V) then
            return Fail_R (No_Val);
         end if;
         return (Ok => True, Value => V);
      end;
   end Pc_Small_Radius_Scaled;

   --  u = -W (-ratio / e) on the lower or upper real branch, by Halley.
   function Lambert_U
     (Ratio, Log_Ratio : Real; Lower : Boolean) return Real_Result
   is
      Gap : constant Real := 1.0 - Ratio;
      B   : constant Real := Ratio / Const_E;
      U   : Real;
      P   : Real;
      L   : Real;
   begin
      if Gap < Half then
         P := Ops.Sqrt (2.0 * Gap);
         if not Lower then
            P := -P;
         end if;
         U := 1.0 + P + P * P / 3.0 + 11.0 * P * P * P / 72.0;
      elsif Lower then
         L := 1.0 - Log_Ratio;
         U := L + Fn.Log (L);
      else
         U := B;
      end if;
      for Unused in 1 .. 32 loop
         declare
            F, First, Second : Real;
         begin
            if U < Half then
               declare
                  Ex : constant Real := Fn.Exp (-U);
               begin
                  F := U * Ex - B;
                  First := (1.0 - U) * Ex;
                  Second := (U - 2.0) * Ex;
               end;
            else
               declare
                  V : constant Real := U - 1.0;
               begin
                  F := V - Sup.Ln_1P (V) + Log_Ratio;
                  First := V / U;
                  Second := 1.0 / (U * U);
               end;
            end if;
            declare
               Step : constant Real := F / (First - Half * F * Second / First);
               Next : constant Real := U - Step;
            begin
               if abs Step <= 4.0 * Eps * U then
                  if not Finite (Next) then
                     return Fail_R (No_Val);
                  end if;
                  return (Ok => True, Value => Next);
               end if;
               U := Next;
            end;
         end;
      end loop;
      return
        Fail_R (No_Convergence_Error ("Lambert W iteration did not converge"));
   end Lambert_U;

   function Pc_Dilution_Scales
     (E : Ty.Encounter; R, Threshold : Real) return Pair_Result
   is
      Ok  : Boolean;
      Err : Error;
   begin
      Check (E, R, Ok, Err);
      if Ok then
         Sup.Check_Positive ("threshold", Threshold, Ok, Err);
      end if;
      if not Ok then
         return Fail_P (Err);
      end if;
      declare
         Mx : constant Pc_Max_Result := Pc_Max_Small_Radius (E, R);
      begin
         if not Mx.Ok then
            return Fail_P (Mx.Err);
         elsif Threshold > Mx.Value.Pc then
            return
              Fail_P
                (No_Value_Error ("threshold exceeds maximum probability"));
         elsif Threshold = Mx.Value.Pc then
            return (Ok => True, Value => [Mx.Value.K, Mx.Value.K]);
         end if;
         declare
            Ratio     : constant Real := Threshold / Mx.Value.Pc;
            Log_Ratio : constant Real :=
              (if Ratio > 0.0
               then Fn.Log (Ratio)
               else Fn.Log (Threshold) - Fn.Log (Mx.Value.Pc));
            Ul        : constant Real_Result :=
              Lambert_U (Ratio, Log_Ratio, True);
            Lo, Hi    : Real;
         begin
            if not Ul.Ok then
               return Fail_P (Ul.Err);
            end if;
            Lo := Mx.Value.K / Ops.Sqrt (Ul.Value);
            if Ratio < Eps then
               --  W0 (-b) = -b + O (b^2): the logarithmic limit.
               Hi := Fn.Exp (Fn.Log (Mx.Value.K) + (1.0 - Log_Ratio) * Half);
            else
               declare
                  Uh : constant Real_Result :=
                    Lambert_U (Ratio, Log_Ratio, False);
               begin
                  if not Uh.Ok then
                     return Fail_P (Uh.Err);
                  end if;
                  Hi := Mx.Value.K / Ops.Sqrt (Uh.Value);
               end;
            end if;
            if not (Finite (Lo) and then Finite (Hi)) then
               return Fail_P (No_Val);
            end if;
            return (Ok => True, Value => [Lo, Hi]);
         end;
      end;
   end Pc_Dilution_Scales;

end Ricemath_Conjunction.Alfano;
