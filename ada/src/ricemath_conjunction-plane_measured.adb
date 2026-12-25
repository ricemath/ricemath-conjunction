with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Conjunction.Plane_Measured
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   pragma Suppress (Validity_Check);
   package Lf renames Ada.Numerics.Long_Elementary_Functions;

   Pi : constant Long_Float := 3.14159_26535_89793_23846;

   function Density (X : Long_Float) return Long_Float
   is (Lf.Exp (-0.5 * X * X) / Lf.Sqrt (2.0 * Pi));

   function Cdf (X : Long_Float) return Long_Float
   is (Long_Float (Nrm.Normal_Upper_Tail (Real (-X)).Value));

   --  Change of the mass of one side of the square (see the Rust core).
   function Side_Slope
     (P, S, A, Dp, Dlambda, Da : Long_Float) return Long_Float
   is
      Ds      : constant Long_Float := Dlambda / (2.0 * S);
      Upper   : constant Long_Float := (A - P) / S;
      Lower   : constant Long_Float := (-A - P) / S;
      D_Upper : constant Long_Float := (Da - Dp) / S - (A - P) * Ds / (S * S);
      D_Lower : constant Long_Float :=
        (-Da - Dp) / S - (-A - P) * Ds / (S * S);
   begin
      return Density (Upper) * D_Upper - Density (Lower) * D_Lower;
   end Side_Slope;

   function Pc_Equal_Area_Square
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured; Corr : Correlation)
      return Result
   is
      V       : constant Vec (1 .. 6) :=
        [Xm_In.Value,
         Zm_In.Value,
         Sxx_In.Value,
         Sxz_In.Value,
         Szz_In.Value,
         R.Value];
      S       : constant Vec (1 .. 6) :=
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
         Plain  : constant Nrm.Real_Result :=
           Sq.Pc_Equal_Area_Square
             ((XM  => Xm_In.Value,
               ZM  => Zm_In.Value,
               SXX => Sxx_In.Value,
               SXZ => Sxz_In.Value,
               SZZ => Szz_In.Value),
              R.Value);
         Xm     : constant Long_Float := Long_Float (V (1));
         Zm     : constant Long_Float := Long_Float (V (2));
         Sxx    : constant Long_Float := Long_Float (V (3));
         Sxz    : constant Long_Float := Long_Float (V (4));
         Szz    : constant Long_Float := Long_Float (V (5));
         Rr     : constant Long_Float := Long_Float (V (6));
         Cov_Sd : constant Long_Float :=
           Long_Float (S (3) + S (5)) + 2.0 * Long_Float (S (4));
         Gap    : constant Long_Float :=
           Lf.Sqrt ((Sxx - Szz) * (Sxx - Szz) + 4.0 * Sxz * Sxz);
      begin
         if not Plain.Ok then
            return (Ok => False, Err => Plain.Err);
         elsif Gap <= 2.0 * Cov_Sd then
            return
              Unavailable
                ("the principal axes are equal within 2 standard "
                 & "deviations, so the slope depends on the direction");
         end if;
         declare
            Theta  : constant Long_Float :=
              0.5 * Lf.Arctan (2.0 * Sxz, Sxx - Szz);
            C      : constant Long_Float := Lf.Cos (Theta);
            Sn     : constant Long_Float := Lf.Sin (Theta);
            Mean   : constant Long_Float := 0.5 * (Sxx + Szz);
            L1     : constant Long_Float := Mean + Gap / 2.0;
            L2     : constant Long_Float := Mean - Gap / 2.0;
            P1     : constant Long_Float := C * Xm + Sn * Zm;
            P2     : constant Long_Float := -Sn * Xm + C * Zm;
            A      : constant Long_Float := Rr * Lf.Sqrt (Pi) / 2.0;
            Sd1    : constant Long_Float := Lf.Sqrt (Long_Float'Max (L1, 0.0));
            Sd2    : constant Long_Float := Lf.Sqrt (Long_Float'Max (L2, 0.0));
            M1     : constant Long_Float :=
              Cdf ((A - P1) / Sd1) - Cdf ((-A - P1) / Sd1);
            M2     : constant Long_Float :=
              Cdf ((A - P2) / Sd2) - Cdf ((-A - P2) / Sd2);
            Da_R   : constant Long_Float := Lf.Sqrt (Pi) / 2.0;
            type Slot is array (1 .. 5) of Long_Float;
            --  dp1, dp2, dlambda1, dlambda2, da per input.
            function Cov (Q, Dl1, Dl2 : Long_Float) return Slot
            is ([Q / Gap * P2, -Q / Gap * P1, Dl1, Dl2, 0.0]);
            Inputs : constant array (1 .. 6) of Slot :=
              [[C, -Sn, 0.0, 0.0, 0.0],
               [Sn, C, 0.0, 0.0, 0.0],
               Cov (-C * Sn, C * C, Sn * Sn),
               Cov (C * C - Sn * Sn, 2.0 * C * Sn, -2.0 * C * Sn),
               Cov (C * Sn, Sn * Sn, C * C),
               [0.0, 0.0, 0.0, 0.0, Da_R]];
            Grad   : Vec (1 .. 6);
            Lo     : constant Vec (1 .. 6) :=
              [Real'First, Real'First, 0.0, Real'First, 0.0, 0.0];
            Hi     : constant Vec (1 .. 6) := [others => Real'Last];
         begin
            for I in 1 .. 6 loop
               Grad (I) :=
                 Real
                   (M2
                    * Side_Slope
                        (P1,
                         Sd1,
                         A,
                         Inputs (I) (1),
                         Inputs (I) (3),
                         Inputs (I) (5))
                    + M1
                      * Side_Slope
                          (P2,
                           Sd2,
                           A,
                           Inputs (I) (2),
                           Inputs (I) (4),
                           Inputs (I) (5)));
            end loop;
            return Finish (Plain.Value, Grad, V, S, Corr, Names, Lo, Hi);
         end;
      end;
   end Pc_Equal_Area_Square;

   function Pc_Equal_Area_Square
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured) return Result
   is (Pc_Equal_Area_Square
         (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R, Identity (6)));

   function Principal_2D
     (Sxx, Sxy, Syy : Measured; Corr : Correlation) return Principal_Out
   is
      V       : constant Vec (1 .. 3) := [Sxx.Value, Sxy.Value, Syy.Value];
      S       : constant Vec (1 .. 3) :=
        [Sxx.Std_Dev, Sxy.Std_Dev, Syy.Std_Dev];
      Names   : constant Name_Array :=
        [To_Text ("sxx"), To_Text ("sxy"), To_Text ("syy")];
      Bad     : constant Natural := First_Bad_Std_Dev (S);
      Problem : constant String := Correlation_Problem (Corr, 3);

      function All_Same (R : Result) return Principal_Out
      is ((Var_Major => R, Var_Minor => R, Angle => R));
   begin
      if Bad /= 0 then
         return All_Same ((Ok => False, Err => Bad_Std_Dev (Names (Bad))));
      elsif Problem /= "" then
         return
           All_Same ((Ok => False, Err => Invalid ("correlation", Problem)));
      end if;
      declare
         Plain : constant G2.Principal_Result :=
           G2.Principal_2D (Sxx.Value, Sxy.Value, Syy.Value);
      begin
         if not Plain.Ok then
            return All_Same ((Ok => False, Err => Plain.Err));
         end if;
         declare
            H     : constant Real := 0.5 * Sxx.Value - 0.5 * Syy.Value;
            Sm    : constant Real :=
              Real (Lf.Sqrt (Long_Float (H * H + Sxy.Value * Sxy.Value)));
            Any_U : constant Boolean := (for some X of S => X > 0.0);
            U_H   : constant Real := 0.5 * (S (1) + S (3));
            U_Sm  : constant Real :=
              Real (Lf.Sqrt (Long_Float (U_H * U_H + S (2) * S (2))));
            Near  : constant Boolean := Any_U and then Sm <= 2.0 * U_Sm;
            Lo    : constant Vec (1 .. 3) := [0.0, Real'First, 0.0];
            Hi    : constant Vec (1 .. 3) := [others => Real'Last];
            Why   : constant String :=
              "no single slope where sxx = syy and sxy = 0";
            Ghh   : constant Real := (if Sm > 0.0 then H / Sm else 0.0);
            Gsy   : constant Real :=
              (if Sm > 0.0 then Sxy.Value / Sm else 0.0);
            S2    : constant Real := Sm * Sm;

            function Build (Val : Real; G : Vec) return Result is
               R : Result := Finish (Val, G, V, S, Corr, Names, Lo, Hi);
            begin
               if R.Note = No_Note and then Near then
                  R.Note := Near_Limit;
                  R.Input := To_Text ("sxy");
               end if;
               return R;
            end Build;
         begin
            if Sm = 0.0 and then Any_U then
               return All_Same (Unavailable (Why));
            end if;
            return
              (Var_Major =>
                 Build
                   (Plain.Value.Var_Major,
                    [0.5 + 0.5 * Ghh, Gsy, 0.5 - 0.5 * Ghh]),
               Var_Minor =>
                 Build
                   (Plain.Value.Var_Minor,
                    [0.5 - 0.5 * Ghh, -Gsy, 0.5 + 0.5 * Ghh]),
               Angle     =>
                 (if Near and then Any_U
                  then Unavailable ("the angle jumps where sxx = syy")
                  elsif Sm > 0.0
                  then
                    Build
                      (Plain.Value.Angle,
                       [-0.25 * Sxy.Value / S2,
                        0.5 * H / S2,
                        0.25 * Sxy.Value / S2])
                  else Build (Plain.Value.Angle, [0.0, 0.0, 0.0])));
         end;
      end;
   end Principal_2D;

   function Principal_2D (Sxx, Sxy, Syy : Measured) return Principal_Out
   is (Principal_2D (Sxx, Sxy, Syy, Identity (3)));
end Ricemath_Conjunction.Plane_Measured;
