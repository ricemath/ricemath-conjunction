with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Conjunction.Uncertain
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   pragma Suppress (Validity_Check);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Value (R : Result) return Real is
   begin
      if not R.Available then
         raise Unavailable_Error with To_String (R.Reason);
      end if;
      return R.Value;
   end Value;

   function Std_Dev (R : Result) return Real is
   begin
      if not R.Available then
         raise Unavailable_Error with To_String (R.Reason);
      end if;
      return R.Std_Dev;
   end Std_Dev;

   function Nominal (R : Result) return Real is (R.Value);

   function Image (R : Result) return String is
   begin
      if not R.Ok then
         return Error_Text (R.Err);
      elsif not R.Available then
         return "unavailable: " & To_String (R.Reason);
      end if;
      return
        Real'Image (R.Value)
        & " +/- "
        & Real'Image (R.Std_Dev)
        & (if R.Note = Near_Limit
           then " (note: near_limit: " & To_String (R.Input) & ")"
           else "");
   end Image;

   function Unavailable (Reason : String) return Result
   is (Ok => True, Available => False, Reason => To_Text (Reason),
       others => <>);

   function Identity (N : Positive) return Correlation is
      M : Correlation (1 .. N, 1 .. N) := [others => [others => 0.0]];
   begin
      for I in 1 .. N loop
         M (I, I) := 1.0;
      end loop;
      return M;
   end Identity;

   function First_Bad_Std_Dev (S : Vec) return Natural is
   begin
      for I in S'Range loop
         if not (S (I) >= 0.0 and then S (I) - S (I) = 0.0) then
            return I - S'First + 1;
         end if;
      end loop;
      return 0;
   end First_Bad_Std_Dev;

   function Bad_Std_Dev (Name : Text) return Error
   is (Invalid
         ("std_dev",
          "of input " & To_String (Name)
          & " must be finite and not negative"));

   function Correlation_Problem (C : Correlation; N : Positive) return String
   is
   begin
      if C'Length (1) /= N or else C'Length (2) /= N then
         return "correlation must have one row and column per input";
      end if;
      for I in 1 .. N loop
         for J in 1 .. N loop
            declare
               X : constant Real := C (C'First (1) + I - 1, C'First (2) + J - 1);
               Y : constant Real := C (C'First (1) + J - 1, C'First (2) + I - 1);
            begin
               if not (abs X <= 1.0) or else X /= Y then
                  return "correlation must be symmetric, entries in -1 .. 1";
               elsif I = J and then X /= 1.0 then
                  return "correlation must have diagonal 1";
               end if;
            end;
         end loop;
      end loop;
      return "";
   end Correlation_Problem;

   function Propagate (G : Vec; S : Vec; C : Correlation) return Real is
      Var : Real := 0.0;
      N   : constant Natural := G'Length;
   begin
      for I in 1 .. N loop
         for J in 1 .. N loop
            declare
               Gi : constant Real := G (G'First + I - 1) * S (S'First + I - 1);
               Gj : constant Real := G (G'First + J - 1) * S (S'First + J - 1);
            begin
               if Gi /= 0.0 and then Gj /= 0.0 then
                  Var :=
                    Var
                    + Gi * Gj * C (C'First (1) + I - 1, C'First (2) + J - 1);
               end if;
            end;
         end loop;
      end loop;
      return (if Var > 0.0 then Fn.Sqrt (Var) else 0.0);
   end Propagate;

   function Finish
     (Nominal : Real;
      G, V, S : Vec;
      C       : Correlation;
      Names   : Name_Array;
      Lo, Hi  : Vec) return Result
   is
      R : Result (True);
      N : constant Natural := G'Length;
   begin
      R.Value := Nominal;
      R.Count := N;
      R.Std_Dev := Propagate (G, S, C);
      for I in 1 .. N loop
         R.Gradient (I) := G (G'First + I - 1);
      end loop;
      for I in 1 .. N loop
         declare
            Sd : constant Real := S (S'First + I - 1);
            X  : constant Real := V (V'First + I - 1);
         begin
            if Sd > 0.0
              and then (X - 2.0 * Sd < Lo (Lo'First + I - 1)
                        or else X + 2.0 * Sd > Hi (Hi'First + I - 1))
            then
               R.Note := Near_Limit;
               R.Input := Names (Names'First + I - 1);
               exit;
            end if;
         end;
      end loop;
      return R;
   end Finish;

   function Near_Seam
     (Nominal : Real; G : Vec; Input : Text) return Result
   is
      R : Result (True);
   begin
      R.Value := Nominal;
      R.Count := G'Length;
      for I in G'Range loop
         R.Gradient (I - G'First + 1) := G (I);
      end loop;
      R.Note := Near_Limit;
      R.Input := Input;
      return R;
   end Near_Seam;
end Ricemath_Conjunction.Uncertain;
