with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Conjunction.Chan_Measured
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   pragma Suppress (Validity_Check);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   --  Sum of exp (-x-y) x^m y^(m+k) / (m! (m+k)!), k of 0 or 1. Ok is False
   --  when the series does not converge.
   procedure Bessel_Weight
     (X, Y : Real; K : Natural; Sum : out Real; Ok : out Boolean)
   is
      Lead   : constant Real := (if K = 0 then 0.0 else Fn.Log (Y));
      Log_Xy : Real;
      Term   : Real;
      Log_T  : Real;
      M      : Real := 0.0;
   begin
      Sum := 0.0;
      Ok := True;
      if X = 0.0 then
         Sum := Fn.Exp (-Y + Lead);
         return;
      end if;
      Log_Xy := Fn.Log (X * Y);
      Log_T := -X - Y + Lead;
      for Unused in 1 .. 1_048_576 loop
         Term := Fn.Exp (Log_T);
         Sum := Sum + Term;
         if M * M > X * Y and then Term <= Real'Epsilon * Sum * 0.25 then
            return;
         end if;
         Log_T :=
           Log_T + Log_Xy - Fn.Log (M + 1.0) - Fn.Log (M + 1.0 + Real (K));
         M := M + 1.0;
      end loop;
      Ok := False;
   end Bessel_Weight;

   function Pc_Chan
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured;
      Corr : Correlation) return Result
   is
      V       : constant Vec :=
        [Xm_In.Value, Zm_In.Value, Sxx_In.Value, Sxz_In.Value, Szz_In.Value,
         R.Value];
      S       : constant Vec :=
        [Xm_In.Std_Dev,
         Zm_In.Std_Dev,
         Sxx_In.Std_Dev,
         Sxz_In.Std_Dev,
         Szz_In.Std_Dev,
         R.Std_Dev];
      Names   : constant Name_Array :=
        [To_Text ("xm"),
         To_Text ("zm"),
         To_Text ("sxx"),
         To_Text ("sxz"),
         To_Text ("szz"),
         To_Text ("r")];
      Bad     : constant Natural := First_Bad_Std_Dev (S);
      Problem : constant String := Correlation_Problem (Corr, 6);
   begin
      if Bad /= 0 then
         return (Ok => False, Err => Bad_Std_Dev (Names (Bad)));
      elsif Problem /= "" then
         return (Ok => False, Err => Invalid ("correlation", Problem));
      end if;
      declare
         Plain : constant Chn.Real_Result :=
           Chn.Pc_Chan
             ((XM  => Xm_In.Value,
               ZM  => Zm_In.Value,
               SXX => Sxx_In.Value,
               SXZ => Sxz_In.Value,
               SZZ => Szz_In.Value),
              R.Value);
      begin
         if not Plain.Ok then
            return (Ok => False, Err => Plain.Err);
         end if;
         declare
            Xm_V  : constant Real := Xm_In.Value;
            Zm_V  : constant Real := Zm_In.Value;
            Sx    : constant Real := Sxx_In.Value;
            Sxz_V : constant Real := Sxz_In.Value;
            Sz    : constant Real := Szz_In.Value;
            R_V   : constant Real := R.Value;
            Det   : constant Real := Sx * Sz - Sxz_V * Sxz_V;
            Q     : constant Real :=
              Xm_V * Xm_V * Sz - 2.0 * Xm_V * Zm_V * Sxz_V + Zm_V * Zm_V * Sx;
            X     : constant Real := 0.5 * Q / Det;
            Y     : constant Real := R_V * R_V / (2.0 * Fn.Sqrt (Det));
            Det_G : constant Vec := [0.0, 0.0, Sz, -2.0 * Sxz_V, Sx, 0.0];
            Dq    : constant Vec :=
              [2.0 * (Xm_V * Sz - Zm_V * Sxz_V),
               2.0 * (Zm_V * Sx - Xm_V * Sxz_V),
               Zm_V * Zm_V,
               -2.0 * Xm_V * Zm_V,
               Xm_V * Xm_V,
               0.0];
            Lo_None : constant Vec (1 .. 6) := [others => Real'First];
            Hi_None : constant Vec (1 .. 6) := [others => Real'Last];
            Gx    : Vec (1 .. 6);
            Gy    : Vec (1 .. 6);
            G     : Vec (1 .. 6);
            Fy    : Real;
            Fx    : Real;
            Ok_Y  : Boolean;
            Ok_X  : Boolean;
         begin
            for I in 1 .. 6 loop
               Gx (I) := 0.5 * (Dq (I) - Q / Det * Det_G (I)) / Det;
               Gy (I) := -Y * Det_G (I) / (2.0 * Det);
            end loop;
            Gy (6) := R_V / Fn.Sqrt (Det);
            Bessel_Weight (X, Y, 0, Fy, Ok_Y);
            Bessel_Weight (X, Y, 1, Fx, Ok_X);
            if not (Ok_Y and then Ok_X) then
               return
                 Unavailable ("the Chan derivative series did not converge");
            end if;
            for I in 1 .. 6 loop
               G (I) := Fy * Gy (I) - Fx * Gx (I);
            end loop;
            declare
               Res    : Result :=
                 Finish
                   (Plain.Value,
                    G,
                    V,
                    S,
                    Corr,
                    Names,
                    Lo_None,
                    Hi_None);
               Miss_U : constant Real :=
                 Fn.Sqrt (S (1) * S (1) + S (2) * S (2));
            begin
               if Miss_U > 0.0
                 and then Fn.Sqrt (Xm_V * Xm_V + Zm_V * Zm_V) <= 2.0 * Miss_U
               then
                  Res.Note := Near_Limit;
                  Res.Input := To_Text ("xm");
               end if;
               return Res;
            end;
         end;
      end;
   end Pc_Chan;

   function Pc_Chan
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured) return Result
   is (Pc_Chan (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R, Identity (6)));
end Ricemath_Conjunction.Chan_Measured;
