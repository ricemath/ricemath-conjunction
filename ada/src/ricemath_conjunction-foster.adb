with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Conjunction.Support;

package body Ricemath_Conjunction.Foster
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Sup is new Ricemath_Conjunction.Support (Real, Ty);
   Pi64 : constant Long_Float := 3.14159265358979323846;
   S64  : constant Long_Float := 0.70710678118654752440;
   F64  : constant Long_Float := 1.12837916709551257390;
   Pi   : constant Real := Real (Pi64);
   S    : constant Real := Real (S64);
   F    : constant Real := Real (F64);
   type Node_Weight is record
      Node, Weight : Real;
   end record;
   type Rule_Type is array (1 .. 10) of Node_Weight;
   type Points_Type is array (1 .. 40) of Real;
   type Disk is record
      Radius, XP, ZP, S1, S2, Centre : Real;
   end record;
   function Value (X : Real) return Nrm.Real_Result is
      pragma Suppress (Validity_Check);  --  check IEEE nonfinite results
   begin
      if Sup.Is_Finite (X) then
         return (Ok => True, Value => X);
      end if;
      return (Ok => False, Err => No_Value_Error (Sup.Overflow_Text));
   end Value;
   procedure Legendre (X : Real; P, Derivative : out Real) is
      Previous : Real := 1.0;
      Current  : Real := X;
      Next     : Real;
   begin
      for N in 1 .. 19 loop
         Next :=
           (Real (2 * N + 1) * X * Current - Real (N) * Previous)
           / Real (N + 1);
         Previous := Current;
         Current := Next;
      end loop;
      P := Current;
      Derivative := 20.0 * (X * Current - Previous) / (X * X - 1.0);
   end Legendre;
   function Quadrature (Rule : out Rule_Type) return Nrm.Real_Result is
      X, P, D, Step : Real;
      Converged     : Boolean;
   begin
      for I in Rule'Range loop
         X := Fn.Cos (Pi * (Real (I) - 0.5 * 0.5) / (20.0 + 0.5));
         Converged := False;
         for Iteration in 1 .. 100 loop
            Legendre (X, P, D);
            Step := P / D;
            X := X - Step;
            if abs Step <= 2.0 * Real'Model_Epsilon then
               Converged := True;
               exit;
            end if;
         end loop;
         if not Converged then
            return
              (Ok  => False,
               Err => No_Convergence_Error ("Legendre node iteration"));
         end if;
         Legendre (X, P, D);
         Rule (I) := (X, 2.0 / ((1.0 - X * X) * D * D));
      end loop;
      return (Ok => True, Value => 0.0);
   end Quadrature;
   function Integrand (D : Disk; T : Real) return Nrm.Real_Result is
      pragma Suppress (Validity_Check);  --  Value checks nonfinite arithmetic
      H       : constant Real := D.Radius * Fn.Cos (T);
      X       : constant Real := (D.Radius * Fn.Sin (T) - D.XP) / D.S1;
      Chord   : constant Nrm.Real_Result :=
        Nrm.Normal_Centred (D.Centre, H / D.S2);
      Density : Real;
   begin
      if not Chord.Ok then
         return Chord;
      end if;
      Density :=
        (if Sup.Is_Finite (X * X) then Fn.Exp (-(X * X) * 0.5) else 0.0)
        * S
        * F
        * 0.5;
      return Value ((H / D.S1) * Density * Chord.Value);
   end Integrand;
   function Break_Points (D : Disk) return Points_Type is
      pragma
        Suppress (Validity_Check);  --  infinite ratios lie outside the disk
      Points            : Points_Type := [others => Pi * 0.5];
      Slot              : Positive := 2;
      type Offsets is array (1 .. 9) of Integer;
      X, Z, Angle, Temp : Real;
      K                 : Positive;
   begin
      Points (1) := -Pi * 0.5;
      for J of Offsets'[-8, -4, -2, -1, 0, 1, 2, 4, 8] loop
         X := (D.XP + Real (J) * D.S1) / D.Radius;
         if X > -1.0 and then X < 1.0 then
            Points (Slot) := Fn.Arcsin (X);
            Slot := Slot + 1;
         end if;
         Z := (abs D.ZP + Real (J) * D.S2) / D.Radius;
         if Z > 0.0 and then Z < 1.0 then
            Angle := Fn.Arccos (Z);
            Points (Slot) := -Angle;
            Points (Slot + 1) := Angle;
            Slot := Slot + 2;
         end if;
      end loop;
      --  Stable insertion sort keeps signed zeros in their input order.
      for I in 2 .. Points'Last loop
         Temp := Points (I);
         K := I;
         while K > 1 and then Points (K - 1) > Temp loop
            Points (K) := Points (K - 1);
            K := K - 1;
         end loop;
         Points (K) := Temp;
      end loop;
      return Points;
   end Break_Points;
   function Composite
     (D : Disk; A, B : Real; Panels : Positive; Rule : Rule_Type)
      return Nrm.Real_Result
   is
      Width            : constant Real := (B - A) / Real (Panels);
      Half             : constant Real := Width * 0.5;
      Sum              : Real := 0.0;
      Midpoint, Offset : Real;
      Left, Right      : Nrm.Real_Result;
   begin
      for Panel in 0 .. Panels - 1 loop
         Midpoint := A + (Real (Panel) + 0.5) * Width;
         for Pair of Rule loop
            Offset := Half * Pair.Node;
            Left := Integrand (D, Midpoint - Offset);
            if not Left.Ok then
               return Left;
            end if;
            Right := Integrand (D, Midpoint + Offset);
            if not Right.Ok then
               return Right;
            end if;
            Sum := Sum + Pair.Weight * (Left.Value + Right.Value);
         end loop;
      end loop;
      return Value (Half * Sum);
   end Composite;
   function Piece
     (D : Disk; A, B : Real; Rule : Rule_Type) return Nrm.Real_Result
   is
      Previous : Nrm.Real_Result := Composite (D, A, B, 1, Rule);
      Next     : Nrm.Real_Result;
   begin
      if not Previous.Ok then
         return Previous;
      end if;
      for Level in 1 .. 10 loop
         Next := Composite (D, A, B, 2**Level, Rule);
         if not Next.Ok then
            return Next;
         elsif abs (Next.Value - Previous.Value)
           <= Fn.Sqrt (Real'Model_Epsilon) * Next.Value
         then
            return Next;
         end if;
         Previous := Next;
      end loop;
      return
        (Ok  => False,
         Err => No_Convergence_Error ("Foster composite quadrature"));
   end Piece;
   function Pc_Foster (E : Ty.Encounter; R : Real) return Nrm.Real_Result is
      pragma Suppress (Validity_Check);  --  check IEEE nonfinite inputs
      Ok                        : Boolean;
      Err                       : Error;
      P                         : G.Principal_Result;
      D                         : Disk;
      C, Sin_Angle, Probability : Real;
      Result                    : Nrm.Real_Result;
      Rule                      : Rule_Type;
      Points                    : Points_Type;
   begin
      Sup.Check_Encounter (E, Ok, Err);
      if not Ok then
         return (Ok => False, Err => Err);
      end if;
      Sup.Check_Positive ("r", R, Ok, Err);
      if not Ok then
         return (Ok => False, Err => Err);
      end if;
      P := G.Principal_2D (E.SXX, E.SXZ, E.SZZ);
      if not P.Ok then
         return (Ok => False, Err => P.Err);
      end if;
      D.S1 := Fn.Sqrt (P.Value.Var_Major);
      D.S2 := Fn.Sqrt (P.Value.Var_Minor);
      if D.S2 = 0.0 then
         return
           (Ok  => False,
            Err => No_Value_Error ("the minor standard deviation is zero"));
      end if;
      C := Fn.Cos (P.Value.Angle);
      Sin_Angle := Fn.Sin (P.Value.Angle);
      D.XP := E.XM * C + E.ZM * Sin_Angle;
      Result := Value (D.XP);
      if not Result.Ok then
         return Result;
      end if;
      D.ZP := -E.XM * Sin_Angle + E.ZM * C;
      Result := Value (D.ZP);
      if not Result.Ok then
         return Result;
      end if;
      D.Centre := -D.ZP / D.S2;
      Result := Value (D.Centre);
      if not Result.Ok then
         return Result;
      end if;
      D.Radius := R;
      Result := Quadrature (Rule);
      if not Result.Ok then
         return Result;
      end if;
      Points := Break_Points (D);
      Probability := 0.0;
      for I in 2 .. Points'Last loop
         if Points (I - 1) < Points (I) then
            Result := Piece (D, Points (I - 1), Points (I), Rule);
            if not Result.Ok then
               return Result;
            end if;
            Probability := Probability + Result.Value;
         end if;
      end loop;
      return Value (Real'Min (Probability, 1.0));
   end Pc_Foster;
end Ricemath_Conjunction.Foster;
