with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Conjunction.Disk_Measured
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   pragma Suppress (Validity_Check);
   package Lf renames Ada.Numerics.Long_Elementary_Functions;

   subtype Vec6 is Vec (1 .. 6);

   Names : constant Name_Array :=
     [To_Text ("xm"),
      To_Text ("zm"),
      To_Text ("sxx"),
      To_Text ("sxz"),
      To_Text ("szz"),
      To_Text ("r")];

   function Values
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured) return Vec6
   is
     ([Xm_In.Value,
       Zm_In.Value,
       Sxx_In.Value,
       Sxz_In.Value,
       Szz_In.Value,
       R.Value]);

   function Devs
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured) return Vec6
   is
     ([Xm_In.Std_Dev,
       Zm_In.Std_Dev,
       Sxx_In.Std_Dev,
       Sxz_In.Std_Dev,
       Szz_In.Std_Dev,
       R.Std_Dev]);

   --  Check the deviations and the matrix; Ok is False with the error in Bad.
   procedure Check (S : Vec6; Corr : Correlation; Bad : out Result) is
      First   : constant Natural := First_Bad_Std_Dev (S);
      Problem : constant String := Correlation_Problem (Corr, 6);
   begin
      if First /= 0 then
         Bad := (Ok => False, Err => Bad_Std_Dev (Names (First)));
      elsif Problem /= "" then
         Bad := (Ok => False, Err => Invalid ("correlation", Problem));
      else
         Bad := (Ok => True, others => <>);
      end if;
   end Check;

   function Add_Note (Res : Result; V, S : Vec6) return Result is
      Out_R : Result := Res;
   begin
      if S (6) > 0.0 and then V (6) <= 2.0 * S (6) then
         Out_R.Note := Near_Limit;
         Out_R.Input := To_Text ("r");
      end if;
      return Out_R;
   end Add_Note;

   function Pc_Small_Radius
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured; Corr : Correlation)
      return Result
   is
      V     : constant Vec6 :=
        Values (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R);
      S     : constant Vec6 := Devs (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R);
      Chk   : Result;
   begin
      Check (S, Corr, Chk);
      if not Chk.Ok then
         return Chk;
      end if;
      declare
         Plain : constant G2.Real_Result :=
           G2.Pc_Small_Radius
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
            Xm    : constant Real := V (1);
            Zm    : constant Real := V (2);
            Sx    : constant Real := V (3);
            Sxz_V : constant Real := V (4);
            Sz    : constant Real := V (5);
            R_V   : constant Real := V (6);
            Det   : constant Real := Sx * Sz - Sxz_V * Sxz_V;
            Q     : constant Real :=
              Xm * Xm * Sz - 2.0 * Xm * Zm * Sxz_V + Zm * Zm * Sx;
            X     : constant Real := 0.5 * Q / Det;
            Rt    : constant Real := Real (Lf.Sqrt (Long_Float (Det)));
            Y     : constant Real := R_V * R_V / (2.0 * Rt);
            Ds    : constant Vec6 := [0.0, 0.0, Sz, -2.0 * Sxz_V, Sx, 0.0];
            Dq    : constant Vec6 :=
              [2.0 * (Xm * Sz - Zm * Sxz_V),
               2.0 * (Zm * Sx - Xm * Sxz_V),
               Zm * Zm,
               -2.0 * Xm * Zm,
               Xm * Xm,
               0.0];
            W     : constant Real := Real (Lf.Exp (-Long_Float (X)));
            Lo    : constant Vec6 := [others => Real'First];
            Hi    : constant Vec6 := [others => Real'Last];
            Gr    : Vec6;
            Gx    : Real;
            Gy    : Real;
         begin
            for I in 1 .. 6 loop
               Gx := 0.5 * (Dq (I) - Q / Det * Ds (I)) / Det;
               Gy :=
                 (if I = 6
                  then R_V / Rt
                  else -Y * Ds (I) / (2.0 * Det));
               Gr (I) := W * (Gy - Y * Gx);
            end loop;
            return
              Add_Note
                (Finish (Plain.Value, Gr, V, S, Corr, Names, Lo, Hi), V, S);
         end;
      end;
   end Pc_Small_Radius;

   function Pc_Small_Radius
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured) return Result
   is (Pc_Small_Radius
         (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R, Identity (6)));

   --  Boundary integrals of the density on the circle by the periodic
   --  trapezoid rule, doubled until two rules agree (as the Rust core).
   procedure Foster_Gradient
     (V : Vec6; G : out Vec6; Ok : out Boolean)
   is
      Pi    : constant Long_Float := 3.14159_26535_89793_23846;
      Xm    : constant Long_Float := Long_Float (V (1));
      Zm    : constant Long_Float := Long_Float (V (2));
      Sxx   : constant Long_Float := Long_Float (V (3));
      Sxz   : constant Long_Float := Long_Float (V (4));
      Szz   : constant Long_Float := Long_Float (V (5));
      R     : constant Long_Float := Long_Float (V (6));
      Det   : constant Long_Float := Sxx * Szz - Sxz * Sxz;
      Half  : constant Long_Float := 0.5 * (Sxx + Szz);
      Major : constant Long_Float :=
        Half + Lf.Sqrt (Half * Half - Det);
      Minor : constant Long_Float := Det / Major;
      Norm  : constant Long_Float := 1.0 / (2.0 * Pi * Lf.Sqrt (Det));
      type LV is array (1 .. 6) of Long_Float;

      function Rule (N : Natural) return LV is
         Sum : LV := [others => 0.0];
         H   : constant Long_Float := 2.0 * Pi / Long_Float (N);
      begin
         for K in 0 .. N - 1 loop
            declare
               Angle : constant Long_Float := H * Long_Float (K);
               C     : constant Long_Float := Lf.Cos (Angle);
               Sn    : constant Long_Float := Lf.Sin (Angle);
               Dx    : constant Long_Float := R * C - Xm;
               Dz    : constant Long_Float := R * Sn - Zm;
               Q     : constant Long_Float :=
                 (Dx * Dx * Szz - 2.0 * Dx * Dz * Sxz + Dz * Dz * Sxx) / Det;
               P     : constant Long_Float := Norm * Lf.Exp (-0.5 * Q);
               Ax    : constant Long_Float := (Szz * Dx - Sxz * Dz) / Det;
               Az    : constant Long_Float := (Sxx * Dz - Sxz * Dx) / Det;
            begin
               Sum (1) := Sum (1) - P * C;
               Sum (2) := Sum (2) - P * Sn;
               Sum (3) := Sum (3) - 0.5 * P * Ax * C;
               Sum (4) := Sum (4) - P * Az * C;
               Sum (5) := Sum (5) - 0.5 * P * Az * Sn;
               Sum (6) := Sum (6) + P;
            end;
         end loop;
         return [for I in 1 .. 6 => Sum (I) * H * R];
      end Rule;

      N        : Natural := 64;
      Wanted   : constant Long_Float := 16.0 * R / Lf.Sqrt (Minor);
      Previous : LV;
      Current  : LV;
      Scale    : Long_Float;
      Diff     : Long_Float;
   begin
      G := [others => 0.0];
      Ok := False;
      while Long_Float (N) < Wanted and then N < 2 ** 18 loop
         N := N * 2;
      end loop;
      Previous := Rule (N);
      while N < 2 ** 21 loop
         N := N * 2;
         Current := Rule (N);
         Scale := 0.0;
         Diff := 0.0;
         for I in 1 .. 6 loop
            Scale := Long_Float'Max (Scale, abs Current (I));
            Diff := Long_Float'Max (Diff, abs (Current (I) - Previous (I)));
         end loop;
         if Diff <= 1.0E-13 * Scale then
            for I in 1 .. 6 loop
               G (I) := Real (Current (I));
            end loop;
            Ok := True;
            return;
         end if;
         Previous := Current;
      end loop;
   end Foster_Gradient;

   function Pc_Foster
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured; Corr : Correlation)
      return Result
   is
      V   : constant Vec6 := Values (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R);
      S   : constant Vec6 := Devs (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R);
      Chk : Result;
   begin
      Check (S, Corr, Chk);
      if not Chk.Ok then
         return Chk;
      end if;
      declare
         Plain : constant Nrm.Real_Result :=
           Fst.Pc_Foster
             ((XM  => Xm_In.Value,
               ZM  => Zm_In.Value,
               SXX => Sxx_In.Value,
               SXZ => Sxz_In.Value,
               SZZ => Szz_In.Value),
              R.Value);
         Gr    : Vec6;
         Ok    : Boolean;
         Lo    : constant Vec6 := [others => Real'First];
         Hi    : constant Vec6 := [others => Real'Last];
      begin
         if not Plain.Ok then
            return (Ok => False, Err => Plain.Err);
         end if;
         Foster_Gradient (V, Gr, Ok);
         if not Ok then
            return
              Unavailable ("the Foster boundary integral did not converge");
         end if;
         return
           Add_Note
             (Finish (Plain.Value, Gr, V, S, Corr, Names, Lo, Hi), V, S);
      end;
   end Pc_Foster;

   function Pc_Foster
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured) return Result
   is (Pc_Foster (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R, Identity (6)));
end Ricemath_Conjunction.Disk_Measured;
