with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Conjunction.Float_Ops;

package body Ricemath_Conjunction.Gauss2
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is

   package Ops is new Ricemath_Conjunction.Float_Ops (Real);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Pi_64 : constant Long_Float := 3.14159265358979323846;
   Pi    : constant Real := Real (Pi_64);
   Half  : constant Real := 0.5;

   Overflow_Text : constant String :=
     "the result is not a finite value of the type";

   function Is_Finite (X : Real) return Boolean is
      --  IEEE NaN and infinity are inputs to this check.
      pragma Suppress (Validity_Check);
   begin
      return X - X = 0.0;
   end Is_Finite;

   --  hypot without the overflow of x*x + y*y.
   function Hypot (X, Y : Real) return Real is
      pragma Suppress (Validity_Check);
      A     : constant Real := abs X;
      B     : constant Real := abs Y;
      Big   : constant Real := Real'Max (A, B);
      Small : constant Real := Real'Min (A, B);
      Q     : Real;
   begin
      if not Is_Finite (A) or else not Is_Finite (B) then
         return A + B;
      elsif Big = 0.0 then
         return 0.0;
      end if;
      Q := Small / Big;
      return Big * Ops.Sqrt (1.0 + Q * Q);
   end Hypot;

   function Fail_Invalid (Name, Reason : String) return Real_Result
   is (Ok => False, Err => Invalid (Name, Reason));

   function Value (V : Real) return Real_Result is
      pragma Suppress (Validity_Check);
   begin
      if Is_Finite (V) then
         return (Ok => True, Value => V);
      end if;
      return (Ok => False, Err => No_Value_Error (Overflow_Text));
   end Value;

   --  The checks of check_encounter; Ok = True when all pass.
   function Check_Encounter (E : Ty.Encounter) return Real_Result is
      pragma Suppress (Validity_Check);
   begin
      if not Is_Finite (E.XM) then
         return Fail_Invalid ("xm", "must be finite");
      elsif not Is_Finite (E.ZM) then
         return Fail_Invalid ("zm", "must be finite");
      elsif not (Is_Finite (E.SXX) and then E.SXX > 0.0) then
         return Fail_Invalid ("sxx", "must be finite and greater than 0");
      elsif not Is_Finite (E.SXZ) then
         return Fail_Invalid ("sxz", "must be finite");
      elsif not (Is_Finite (E.SZZ) and then E.SZZ > 0.0) then
         return Fail_Invalid ("szz", "must be finite and greater than 0");
      elsif not (E.SXX * E.SZZ - E.SXZ * E.SXZ > 0.0) then
         return
           Fail_Invalid ("sxz", "the covariance must be positive definite");
      end if;
      return (Ok => True, Value => 0.0);
   end Check_Encounter;

   function Mahalanobis (E : Ty.Encounter) return Real is
      Det : constant Real := E.SXX * E.SZZ - E.SXZ * E.SXZ;
      A   : constant Real := E.XM / Ops.Sqrt (E.SXX);
      B   : constant Real :=
        (E.ZM - E.SXZ * (E.XM / E.SXX)) / Ops.Sqrt (Det / E.SXX);
   begin
      return Hypot (A, B);
   end Mahalanobis;

   function Bad (Name, Reason : String) return Principal_Result
   is (Ok => False, Err => Invalid (Name, Reason));

   function Principal_2D (Sxx, Sxy, Syy : Real) return Principal_Result is
      pragma Suppress (Validity_Check);
      H, Major, Minor, Angle : Real;
   begin
      if not (Is_Finite (Sxx) and then Sxx >= 0.0) then
         return Bad ("sxx", "must be finite and at least 0");
      elsif not Is_Finite (Sxy) then
         return Bad ("sxy", "must be finite");
      elsif not (Is_Finite (Syy) and then Syy >= 0.0) then
         return Bad ("syy", "must be finite and at least 0");
      elsif Sxy * Sxy > Sxx * Syy then
         return Bad ("sxy", "the matrix must be positive semidefinite");
      end if;
      H := Sxx * Half - Syy * Half;
      Major := Sxx * Half + Syy * Half + Hypot (H, Sxy);
      if not Is_Finite (Major) then
         return (Ok => False, Err => No_Value_Error (Overflow_Text));
      end if;
      if Major > 0.0 then
         Minor := Real'Max ((Sxx * Syy - Sxy * Sxy) / Major, 0.0);
      else
         Minor := 0.0;
      end if;
      if Sxy /= 0.0 then
         Angle := Fn.Arctan (Sxy, H) * Half;
      elsif Sxx >= Syy then
         Angle := 0.0;
      else
         Angle := Pi * Half;
      end if;
      if not Is_Finite (Minor) then
         return (Ok => False, Err => No_Value_Error (Overflow_Text));
      end if;
      return
        (Ok    => True,
         Value => (Var_Major => Major, Var_Minor => Minor, Angle => Angle));
   end Principal_2D;

   function Mahalanobis_2D (E : Ty.Encounter) return Real_Result is
      C : constant Real_Result := Check_Encounter (E);
   begin
      if not C.Ok then
         return C;
      end if;
      return Value (Mahalanobis (E));
   end Mahalanobis_2D;

   function Pc_Small_Radius (E : Ty.Encounter; R : Real) return Real_Result is
      pragma Suppress (Validity_Check);
      C : constant Real_Result := Check_Encounter (E);
   begin
      if not C.Ok then
         return C;
      elsif not (Is_Finite (R) and then R > 0.0) then
         return Fail_Invalid ("r", "must be finite and greater than 0");
      end if;
      declare
         D   : constant Real := Mahalanobis (E);
         Det : constant Real := E.SXX * E.SZZ - E.SXZ * E.SXZ;
      begin
         return
           Value (R * R / (2.0 * Ops.Sqrt (Det)) * Fn.Exp (-(D * D) * Half));
      end;
   end Pc_Small_Radius;

end Ricemath_Conjunction.Gauss2;
