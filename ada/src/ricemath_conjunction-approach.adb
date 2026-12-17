with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Conjunction.Support;

package body Ricemath_Conjunction.Approach
  with
    SPARK_Mode =>
      Off  --  Floating point arithmetic is outside the proof model.
is
   pragma
     Suppress (Validity_Check); --  IEEE nonfinite data reach value checks.
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package H is new Ricemath_Conjunction.Support (Real, Ty);
   type Values is array (Positive range <>) of Real;
   function Finite (V : Values) return Boolean is
   begin
      for U of V loop
         if not H.Is_Finite (U) then
            return False;
         end if;
      end loop;
      return True;
   end Finite;
   function Sub (A, B : Ty.Vector3) return Ty.Vector3
   is ([A (1) - B (1), A (2) - B (2), A (3) - B (3)]);
   function Div (A : Ty.Vector3; S : Real) return Ty.Vector3
   is ([A (1) / S, A (2) / S, A (3) / S]);
   function Dot (A, B : Ty.Vector3) return Real
   is (A (1) * B (1) + A (2) * B (2) + A (3) * B (3));
   function Cross (A, B : Ty.Vector3) return Ty.Vector3
   is ([A (2) * B (3) - A (3) * B (2),
        A (3) * B (1) - A (1) * B (3),
        A (1) * B (2) - A (2) * B (1)]);
   function Norm (V : Ty.Vector3) return Real is
      M : constant Real :=
        Real'Max (Real'Max (abs V (1), abs V (2)), abs V (3));
      U : Ty.Vector3;
   begin
      for X of V loop
         if X /= X then
            return X;
         end if;
      end loop;
      if M = 0.0 or else not H.Is_Finite (M) then
         return M;
      end if;
      U := Div (V, M);
      return M * Math.Sqrt (Dot (U, U));
   end Norm;
   function Check_State (Name : String; S : Ty.State) return Error is
   begin
      if not Finite ([S.R (1), S.R (2), S.R (3), S.V (1), S.V (2), S.V (3)])
      then
         return Invalid (Name, "must be finite");
      end if;
      return No_Value_Error ("");
   end Check_State;
   function States (S1, S2 : Ty.State) return Error is
      Err : constant Error := Check_State ("s1", S1);
   begin
      if Err.Reason.Length > 0 then
         return Err;
      end if;
      return Check_State ("s2", S2);
   end States;
   procedure Relative
     (S1, S2 : Ty.State;
      Dr, Dv : out Ty.Vector3;
      Speed  : out Real;
      Err    : out Error) is
   begin
      Err := States (S1, S2);
      Dr := [others => 0.0];
      Dv := Dr;
      Speed := 0.0;
      if Err.Reason.Length > 0 then
         return;
      end if;
      Dr := Sub (S2.R, S1.R);
      Dv := Sub (S2.V, S1.V);
      Speed := Norm (Dv);
      if not H.Is_Finite (Speed) then
         Err := No_Value_Error (H.Overflow_Text);
      elsif Speed = 0.0 then
         Err := No_Value_Error ("the relative velocity is zero");
      end if;
   end Relative;
   function Closest_Approach (S1, S2 : Ty.State) return Approach_Result is
      Dr, Dv, U      : Ty.Vector3;
      Speed, T, Miss : Real;
      Err            : Error;
   begin
      Relative (S1, S2, Dr, Dv, Speed, Err);
      if Err.Reason.Length > 0 then
         return (False, Err);
      end if;
      U := Div (Dv, Speed);
      T := -Dot (Dr, U) / Speed;
      if not H.Is_Finite (T) then
         return (False, No_Value_Error (H.Overflow_Text));
      end if;
      Miss := Norm (Cross (Dr, U));
      if not H.Is_Finite (Miss) then
         return (False, No_Value_Error (H.Overflow_Text));
      end if;
      return (True, (T, Miss, Speed));
   end Closest_Approach;
   function Encounter_Frame (S1, S2 : Ty.State) return Frame_Result is
      Dr, Dv, X, Y, Z, N, Basis : Ty.Vector3;
      Speed, NN, Best           : Real;
      K                         : Positive := 1;
      Err                       : Error;
   begin
      Relative (S1, S2, Dr, Dv, Speed, Err);
      if Err.Reason.Length > 0 then
         return (False, Err);
      end if;
      Y := Div (Dv, Speed);
      N := Cross (Dr, Y);
      NN := Norm (N);
      if not H.Is_Finite (NN) then
         return
           (False,
            No_Value_Error
              ("the cross product of the relative vectors is not finite"));
      elsif NN = 0.0 then
         Best := abs Y (1);
         for I in 2 .. 3 loop
            if abs Y (I) < Best then
               K := I;
               Best := abs Y (I);
            end if;
         end loop;
         Basis := [others => 0.0];
         Basis (K) := 1.0;
         for I in 1 .. 3 loop
            X (I) := Basis (I) - Y (K) * Y (I);
         end loop;
         X := Div (X, Norm (X));
         Z := Cross (X, Y);
      else
         Z := Div (N, NN);
         X := Cross (Y, Z);
      end if;
      return (True, (X, Y, Z));
   end Encounter_Frame;
   function Rtn_Frame (S : Ty.State) return Frame_Result is
      Err              : constant Error := Check_State ("s", S);
      R, V, X, Y, Z, N : Ty.Vector3;
      RM, VM, NN       : Real;
   begin
      if Err.Reason.Length > 0 then
         return (False, Err);
      end if;
      RM := Real'Max (Real'Max (abs S.R (1), abs S.R (2)), abs S.R (3));
      VM := Real'Max (Real'Max (abs S.V (1), abs S.V (2)), abs S.V (3));
      if RM = 0.0 or else VM = 0.0 then
         return (False, No_Value_Error ("zero position or angular momentum"));
      end if;
      R := Div (S.R, RM);
      V := Div (S.V, VM);
      X := Div (R, Norm (R));
      N := Cross (R, V);
      NN := Norm (N);
      if not H.Is_Finite (NN) then
         return (False, No_Value_Error (H.Overflow_Text));
      end if;
      if NN = 0.0 then
         return (False, No_Value_Error ("zero angular momentum"));
      end if;
      Z := Div (N, NN);
      Y := Cross (Z, X);
      for I in 1 .. 3 loop
         if not Finite ([X (I), Y (I), Z (I)]) then
            return (False, No_Value_Error (H.Overflow_Text));
         end if;
      end loop;
      return (True, (X, Y, Z));
   end Rtn_Frame;
   function Rotate
     (S : Ty.State; C : Ty.Cov3; Transpose : Boolean) return Cov_Result
   is
      Err     : constant Error := Check_State ("s", S);
      F       : Frame_Result;
      X, Y, Z : Ty.Vector3;
      Result  : Ty.Cov3;
      function Product (A, B : Ty.Vector3) return Real
      is (Dot
            ([C.XX * A (1) + C.XY * A (2) + C.XZ * A (3),
              C.XY * A (1) + C.YY * A (2) + C.YZ * A (3),
              C.XZ * A (1) + C.YZ * A (2) + C.ZZ * A (3)],
             B));
   begin
      if Err.Reason.Length > 0 then
         return (False, Err);
      end if;
      if not Finite ([C.XX, C.XY, C.XZ, C.YY, C.YZ, C.ZZ]) then
         return
           (False,
            Invalid
              ("c", "finite entries and nonnegative variances required"));
      end if;
      if C.XX < 0.0 or else C.YY < 0.0 or else C.ZZ < 0.0 then
         return
           (False,
            Invalid
              ("c", "finite entries and nonnegative variances required"));
      end if;
      F := Rtn_Frame (S);
      if not F.Ok then
         return (False, F.Err);
      end if;
      X := F.Value.X;
      Y := F.Value.Y;
      Z := F.Value.Z;
      if Transpose then
         X := [F.Value.X (1), F.Value.Y (1), F.Value.Z (1)];
         Y := [F.Value.X (2), F.Value.Y (2), F.Value.Z (2)];
         Z := [F.Value.X (3), F.Value.Y (3), F.Value.Z (3)];
      end if;
      Result :=
        (Product (X, X),
         Product (X, Y),
         Product (X, Z),
         Product (Y, Y),
         Product (Y, Z),
         Product (Z, Z));
      if not Finite
               ([Result.XX,
                 Result.XY,
                 Result.XZ,
                 Result.YY,
                 Result.YZ,
                 Result.ZZ])
      then
         return (False, No_Value_Error (H.Overflow_Text));
      end if;
      return (True, Result);
   end Rotate;
   function Cov_Rtn_To_Inertial (S : Ty.State; C : Ty.Cov3) return Cov_Result
   is (Rotate (S, C, True));
   function Cov_Inertial_To_Rtn (S : Ty.State; C : Ty.Cov3) return Cov_Result
   is (Rotate (S, C, False));
   function Project (F : Ty.Frame; V : Ty.Vector3) return Vector_Result is
      R : constant Ty.Vector3 := [Dot (V, F.X), Dot (V, F.Y), Dot (V, F.Z)];
   begin
      for U of R loop
         if not H.Is_Finite (U) then
            return (False, No_Value_Error (H.Overflow_Text));
         end if;
      end loop;
      return (True, R);
   end Project;
   function Relative_State_Rtn (S1, S2 : Ty.State) return State_Result is
      Err  : constant Error := States (S1, S2);
      F    : Frame_Result;
      R, V : Vector_Result;
   begin
      if Err.Reason.Length > 0 then
         return (False, Err);
      end if;
      F := Rtn_Frame (S1);
      if not F.Ok then
         return (False, F.Err);
      end if;
      R := Project (F.Value, Sub (S2.R, S1.R));
      if not R.Ok then
         return (False, R.Err);
      end if;
      V := Project (F.Value, Sub (S2.V, S1.V));
      if not V.Ok then
         return (False, V.Err);
      end if;
      return (True, (R.Value, V.Value));
   end Relative_State_Rtn;
   function Miss_Vector_Rtn (S1, S2 : Ty.State) return Vector_Result is
      Err       : constant Error := States (S1, S2);
      F         : Frame_Result;
      P         : Approach_Result;
      Dr, Dv, M : Ty.Vector3;
   begin
      if Err.Reason.Length > 0 then
         return (False, Err);
      end if;
      F := Rtn_Frame (S1);
      if not F.Ok then
         return (False, F.Err);
      end if;
      P := Closest_Approach (S1, S2);
      if not P.Ok then
         return (False, P.Err);
      end if;
      Dr := Sub (S2.R, S1.R);
      Dv := Sub (S2.V, S1.V);
      for I in 1 .. 3 loop
         M (I) := Dr (I) + P.Value.T * Dv (I);
      end loop;
      return Project (F.Value, M);
   end Miss_Vector_Rtn;
   function Valid_Cov (C : Ty.Cov3) return Boolean
   is (H.Is_Finite (C.XX)
       and then C.XX >= 0.0
       and then H.Is_Finite (C.XY)
       and then H.Is_Finite (C.XZ)
       and then H.Is_Finite (C.YY)
       and then C.YY >= 0.0
       and then H.Is_Finite (C.YZ)
       and then H.Is_Finite (C.ZZ)
       and then C.ZZ >= 0.0
       and then C.XY * C.XY <= C.XX * C.YY
       and then C.XZ * C.XZ <= C.XX * C.ZZ
       and then C.YZ * C.YZ <= C.YY * C.ZZ);
   function Form (C : Ty.Cov3; A, B : Ty.Vector3) return Real
   is (A (1)
       * C.XX
       * B (1)
       + A (1) * C.XY * B (2)
       + A (1) * C.XZ * B (3)
       + A (2) * C.XY * B (1)
       + A (2) * C.YY * B (2)
       + A (2) * C.YZ * B (3)
       + A (3) * C.XZ * B (1)
       + A (3) * C.YZ * B (2)
       + A (3) * C.ZZ * B (3));
   function Project_Plane
     (S1, S2 : Ty.State; C1, C2 : Ty.Cov3) return Encounter_Result
   is
      Err        : constant Error := States (S1, S2);
      F          : Frame_Result;
      P          : Approach_Result;
      XX, XZ, ZZ : Real;
   begin
      if Err.Reason.Length > 0 then
         return (False, Err);
      end if;
      if not Valid_Cov (C1) then
         return
           (False, Invalid ("c1", "not a positive semidefinite covariance"));
      elsif not Valid_Cov (C2) then
         return
           (False, Invalid ("c2", "not a positive semidefinite covariance"));
      end if;
      F := Encounter_Frame (S1, S2);
      if not F.Ok then
         return (False, F.Err);
      end if;
      P := Closest_Approach (S1, S2);
      if not P.Ok then
         return (False, P.Err);
      end if;
      XX := Form (C1, F.Value.X, F.Value.X) + Form (C2, F.Value.X, F.Value.X);
      XZ := Form (C1, F.Value.X, F.Value.Z) + Form (C2, F.Value.X, F.Value.Z);
      ZZ := Form (C1, F.Value.Z, F.Value.Z) + Form (C2, F.Value.Z, F.Value.Z);
      if not Finite ([XX, XZ, ZZ]) then
         return (False, No_Value_Error (H.Overflow_Text));
      end if;
      return (True, (P.Value.Miss, 0.0, XX, XZ, ZZ));
   end Project_Plane;
   function Encounter_Plane_Rtn
     (S1, S2 : Ty.State; C1, C2 : Ty.Cov3) return Encounter_Result
   is
      Err  : constant Error := States (S1, S2);
      A, B : Cov_Result;
   begin
      if Err.Reason.Length > 0 then
         return (False, Err);
      end if;
      A := Cov_Rtn_To_Inertial (S1, C1);
      if not A.Ok then
         return (False, A.Err);
      end if;
      B := Cov_Rtn_To_Inertial (S2, C2);
      if not B.Ok then
         return (False, B.Err);
      end if;
      return Project_Plane (S1, S2, A.Value, B.Value);
   end Encounter_Plane_Rtn;
end Ricemath_Conjunction.Approach;
