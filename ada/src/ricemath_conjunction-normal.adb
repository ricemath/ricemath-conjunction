with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Conjunction.Normal
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Lf renames Ada.Numerics.Long_Elementary_Functions;
   S64 : constant Long_Float := 0.70710678118654752440;
   F64 : constant Long_Float := 1.12837916709551257390;
   S   : constant Real := Real (S64);
   F   : constant Real := Real (F64);
   function Finite (X : Real) return Boolean is
      pragma Suppress (Validity_Check);  --  IEEE nonfinite inputs are checked
   begin
      return X - X = 0.0;
   end Finite;
   function Value (X : Real) return Real_Result is
      pragma Suppress (Validity_Check);  --  check IEEE nonfinite results
   begin
      if Finite (X) then
         return (Ok => True, Value => X);
      end if;
      return
        (Ok  => False,
         Err =>
           No_Value_Error ("the result is not a finite value of the type"));
   end Value;
   --  Integrate the exp(-t*t) series in Long_Float; round once for Float.
   function Erf_Small (X : Long_Float) return Long_Float is
      Term : Long_Float := X;
      Sum  : Long_Float := X;
      Add  : Long_Float;
   begin
      for N in 1 .. 100 loop
         Term := Term * (-(X * X)) / Long_Float (N);
         Add := Term / Long_Float (2 * N + 1);
         Sum := Sum + Add;
         exit when abs Add <= Long_Float'Model_Epsilon * abs Sum * 0.25;
      end loop;
      return F64 * Sum;
   end Erf_Small;
   --  erfc(x) = exp(-x*x) x / sqrt(pi) times the continued fraction
   --  for the upper incomplete gamma at a = 1/2. Here x >= 1.5.
   function Erfc_Positive (X : Long_Float) return Long_Float is
      Z         : constant Long_Float := X * X;
      B         : Long_Float := Z + 0.5;
      C         : Long_Float := 1.0e300;
      D         : Long_Float := 1.0 / B;
      H         : Long_Float := D;
      A, Change : Long_Float;
   begin
      for N in 1 .. 512 loop
         A := -Long_Float (N) * (Long_Float (N) - 0.5);
         B := B + 2.0;
         D := 1.0 / (A * D + B);
         C := B + A / C;
         Change := D * C;
         H := H * Change;
         exit when abs (Change - 1.0) <= Long_Float'Model_Epsilon;
      end loop;
      return Lf.Exp (-Z) * X * (F64 * 0.5) * H;
   end Erfc_Positive;
   --  Share the range reduction; retain erf near zero and erfc in the tail.
   function Error_Function (X : Real; Complement : Boolean) return Real is
      pragma Suppress (Validity_Check);  --  infinities have exact limits
      A : constant Long_Float := abs Long_Float (X);
      V : Long_Float;
   begin
      if A < 1.5 then
         V := Erf_Small (A);
         if Complement then
            V := 1.0 - V;
         end if;
      else
         V := (if A > 28.0 then 0.0 else Erfc_Positive (A));
         if not Complement then
            V := 1.0 - V;
         end if;
      end if;
      return Real (if X >= 0.0 then V elsif Complement then 2.0 - V else -V);
   end Error_Function;
   function Series (C, H : Real) return Real is
      pragma Suppress (Validity_Check);  --  Value checks overflow at the end
      Previous   : Real := 1.0;
      He         : Real := C;
      Factor     : Real := H * 0.5;
      Sum        : Real := 1.0;
      Next, Term : Real;
   begin
      for N in 1 .. 59 loop
         Next := C * He - Real (N) * Previous;
         Previous := He;
         He := Next;
         Factor := Factor * H / Real (N + 2);
         if N mod 2 = 1 then
            Term := He * Factor;
            Sum := Sum + Term;
            exit when abs Term <= Real'Model_Epsilon * abs Sum;
         end if;
      end loop;
      return
        H
        * S
        * F
        * (if Finite (C * C) then Fn.Exp (-(C * C) * 0.5) else 0.0)
        * Sum;
   end Series;
   function Mass (Lo, Hi, C, H : Real) return Real_Result is
      pragma Suppress (Validity_Check);  --  infinite bounds form NaN centres
      P : Real;
   begin
      if Finite (C)
        and then Finite (H)
        and then H * 8.0 <= 1.0
        and then abs C * H <= 1.0
      then
         return Value (Series (C, H));
      elsif Lo >= 0.0 then
         P := Error_Function (Lo * S, True) - Error_Function (Hi * S, True);
      elsif Hi <= 0.0 then
         P :=
           Error_Function (-(Hi * S), True) - Error_Function (-(Lo * S), True);
      else
         P := Error_Function (Hi * S, False) - Error_Function (Lo * S, False);
      end if;
      return Value (P * 0.5);
   end Mass;
   function Normal_Interval (Lo, Hi : Real) return Real_Result is
      pragma Suppress (Validity_Check);  --  NaN and infinity are valid inputs
   begin
      if Lo /= Lo then
         return (Ok => False, Err => Invalid ("lo", "must not be NaN"));
      elsif Hi /= Hi then
         return (Ok => False, Err => Invalid ("hi", "must not be NaN"));
      elsif Hi < Lo then
         return (Ok => False, Err => Invalid ("hi", "must be at least lo"));
      elsif Hi = Lo then
         return (Ok => True, Value => 0.0);
      end if;
      return Mass (Lo, Hi, Lo * 0.5 + Hi * 0.5, Hi * 0.5 - Lo * 0.5);
   end Normal_Interval;
   function Normal_Centred (Centre, Half : Real) return Real_Result is
      pragma Suppress (Validity_Check);  --  check IEEE nonfinite inputs
   begin
      if not Finite (Centre) then
         return (Ok => False, Err => Invalid ("centre", "must be finite"));
      elsif not (Finite (Half) and then Half >= 0.0) then
         return
           (Ok  => False,
            Err => Invalid ("half", "must be finite and at least 0"));
      elsif Half = 0.0 then
         return (Ok => True, Value => 0.0);
      end if;
      return Mass (Centre - Half, Centre + Half, Centre, Half);
   end Normal_Centred;
   function Normal_Upper_Tail (X : Real) return Real_Result is
      pragma Suppress (Validity_Check);  --  NaN and infinity are valid inputs
   begin
      if X /= X then
         return (Ok => False, Err => Invalid ("x", "must not be NaN"));
      end if;
      return (Ok => True, Value => Error_Function (X * S, True) * 0.5);
   end Normal_Upper_Tail;
   function Normal_Upper_Quantile (Q : Real) return Real_Result is
      pragma Suppress (Validity_Check);  --  NaN must fail the domain check
      Tail, X, Z, Residual, Derivative, Ratio, Step : Real;
   begin
      if not (Q > 0.0 and then Q < 1.0) then
         return
           (Ok  => False,
            Err => Invalid ("q", "must be strictly between 0 and 1"));
      elsif Q = 0.5 then
         return (Ok => True, Value => 0.0);
      end if;
      Tail := Real'Min (Q, 1.0 - Q);
      X := (if Tail > 0.25 then 0.0 else Fn.Sqrt (-2.0 * Fn.Log (Tail)));
      for N in 1 .. 8 loop
         Z := X * S;
         Residual :=
           (if Tail > 0.25
            then (0.5 - Tail) * 2.0 - Error_Function (Z, False)
            else Error_Function (Z, True) - 2.0 * Tail);
         Derivative := S * F * Fn.Exp (-(X * X) * 0.5);
         Ratio := Residual / Derivative;
         Step := Ratio / (1.0 - X * Ratio * 0.5);
         X := X + Step;
         if abs Step <= 2.0 * Real'Model_Epsilon * Real'Max (abs X, 1.0) then
            return Value (if Q > 0.5 then -X else X);
         end if;
      end loop;
      return
        (Ok  => False,
         Err =>
           No_Value_Error
             ("normal upper quantile did not converge in eight steps"));
   end Normal_Upper_Quantile;
   function Normal_Quantile (P : Real) return Real_Result is
      pragma Suppress (Validity_Check);  --  NaN must fail the domain check
      R : Real_Result;
   begin
      if not (P > 0.0 and then P < 1.0) then
         return
           (Ok  => False,
            Err => Invalid ("p", "must be strictly between 0 and 1"));
      elsif P = 0.5 then
         return (Ok => True, Value => 0.0);
      end if;
      R := Normal_Upper_Quantile (P);
      if R.Ok then
         R.Value := -R.Value;
      end if;
      return R;
   end Normal_Quantile;
end Ricemath_Conjunction.Normal;
