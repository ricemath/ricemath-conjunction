with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Conjunction.Float_Ops;

package body Ricemath_Conjunction.Support
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is

   package Ops is new Ricemath_Conjunction.Float_Ops (Real);
   package Lf renames Ada.Numerics.Long_Elementary_Functions;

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

   procedure Fail (Name, Reason : String; Ok : out Boolean; Err : out Error) is
   begin
      Ok := False;
      Err := Invalid (Name, Reason);
   end Fail;

   procedure Check_Encounter
     (E : Ty.Encounter; Ok : out Boolean; Err : out Error)
   is
      pragma Suppress (Validity_Check);
   begin
      Ok := True;
      Err := No_Value_Error ("");
      if not Is_Finite (E.XM) then
         Fail ("xm", "must be finite", Ok, Err);
      elsif not Is_Finite (E.ZM) then
         Fail ("zm", "must be finite", Ok, Err);
      elsif not (Is_Finite (E.SXX) and then E.SXX > 0.0) then
         Fail ("sxx", "must be finite and greater than 0", Ok, Err);
      elsif not Is_Finite (E.SXZ) then
         Fail ("sxz", "must be finite", Ok, Err);
      elsif not (Is_Finite (E.SZZ) and then E.SZZ > 0.0) then
         Fail ("szz", "must be finite and greater than 0", Ok, Err);
      elsif not (E.SXX * E.SZZ - E.SXZ * E.SXZ > 0.0) then
         Fail ("sxz", "the covariance must be positive definite", Ok, Err);
      end if;
   end Check_Encounter;

   procedure Check_Positive
     (Name : String; V : Real; Ok : out Boolean; Err : out Error)
   is
      pragma Suppress (Validity_Check);
   begin
      Ok := True;
      Err := No_Value_Error ("");
      if not (Is_Finite (V) and then V > 0.0) then
         Fail (Name, "must be finite and greater than 0", Ok, Err);
      end if;
   end Check_Positive;

   function Mahalanobis (E : Ty.Encounter) return Real is
      Det : constant Real := E.SXX * E.SZZ - E.SXZ * E.SXZ;
      A   : constant Real := E.XM / Ops.Sqrt (E.SXX);
      B   : constant Real :=
        (E.ZM - E.SXZ * (E.XM / E.SXX)) / Ops.Sqrt (Det / E.SXX);
   begin
      return Hypot (A, B);
   end Mahalanobis;

   --  Stirling series for Z >= 20 (error below 1e-20 relative).
   function Stirling (Z : Long_Float) return Long_Float is
      I      : constant Long_Float := 1.0 / Z;
      I2     : constant Long_Float := I * I;
      Series : constant Long_Float :=
        I
        * (1.0
           / 12.0
           - I2
             * (1.0
                / 360.0
                - I2
                  * (1.0
                     / 1260.0
                     - I2
                       * (1.0
                          / 1680.0
                          - I2 * (1.0 / 1188.0 - I2 * (691.0 / 360360.0))))));
   begin
      return (Z - 0.5) * Lf.Log (Z) - Z + 0.918938533204672742 + Series;
   end Stirling;

   function Ln_Gamma_64 (X : Long_Float) return Long_Float is
      Z   : Long_Float := X;
      Acc : Long_Float := 1.0;
   begin
      if X <= 2.0 and then X >= 1.0 and then X = Long_Float'Floor (X) then
         return 0.0;
      elsif X = Long_Float'Floor (X) and then X <= 100.0 then
         --  Integer argument: the log of a factorial, one rounding.
         for K in 2 .. Integer (X) - 1 loop
            Acc := Acc * Long_Float (K);
         end loop;
         return Lf.Log (Acc);
      end if;
      --  Shift up to 20, then subtract the log of the product.
      while Z < 20.0 loop
         Acc := Acc * Z;
         Z := Z + 1.0;
      end loop;
      return Stirling (Z) - Lf.Log (Acc);
   end Ln_Gamma_64;

   function Ln_Gamma (X : Real) return Real is
   begin
      return Real (Ln_Gamma_64 (Long_Float (X)));
   end Ln_Gamma;

   function Exp_M1 (X : Real) return Real is
      V : constant Long_Float := Long_Float (X);
      U : constant Long_Float := Lf.Exp (V);
   begin
      if U = 1.0 then
         return X;
      elsif U - 1.0 = -1.0 then
         return -1.0;
      elsif U > Long_Float'Last / 2.0 then
         return Real (U);
      end if;
      return Real ((U - 1.0) * V / Lf.Log (U));
   end Exp_M1;

   function Ln_1P (X : Real) return Real is
      V : constant Long_Float := Long_Float (X);
      U : constant Long_Float := 1.0 + V;
   begin
      if U = 1.0 then
         return X;
      end if;
      return Real (Lf.Log (U) * V / (U - 1.0));
   end Ln_1P;

end Ricemath_Conjunction.Support;
