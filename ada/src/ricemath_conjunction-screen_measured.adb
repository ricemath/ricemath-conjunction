package body Ricemath_Conjunction.Screen_Measured
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   pragma Suppress (Validity_Check);
   No_Hi : constant Real := Real'Last;

   --  Name of the input that adds most to a branch quantity with gradient G.
   function Main_Input (G, S : Vec; Names : Name_Array) return Text is
      Best : Natural := 1;
   begin
      for I in G'Range loop
         if abs (G (I) * S (I)) > abs (G (Best) * S (Best)) then
            Best := I;
         end if;
      end loop;
      return Names (Best);
   end Main_Input;

   --  Replace the gradient and deviation of R by the winning side U.
   procedure Take_Side
     (R : in out Result; G, S : Vec; Corr : Correlation; Won : in out Real)
   is
      U : constant Real := Propagate (G, S, Corr);
   begin
      if U > Won then
         Won := U;
         R.Std_Dev := U;
         for I in G'Range loop
            R.Gradient (I) := G (I);
         end loop;
      end if;
   end Take_Side;

   function Main_Gradient (A1, E1, A2, E2 : Measured) return Vec is
      Q1 : constant Real := A1.Value * (1.0 - E1.Value);
      Q2 : constant Real := A2.Value * (1.0 - E2.Value);
      P1 : constant Real := A1.Value * (1.0 + E1.Value);
      P2 : constant Real := A2.Value * (1.0 + E2.Value);
      Gn : Vec (1 .. 4);
   begin
      if Q1 >= Q2 and then P1 <= P2 then
         Gn := [-2.0 * E1.Value, -2.0 * A1.Value, 0.0, 0.0];
      elsif Q2 >= Q1 and then P2 <= P1 then
         Gn := [0.0, 0.0, -2.0 * E2.Value, -2.0 * A2.Value];
      else
         Gn :=
           [(if Q1 >= Q2 then 1.0 - E1.Value else 0.0),
            (if Q1 >= Q2 then -A1.Value else 0.0),
            (if Q1 >= Q2 then 0.0 else 1.0 - E2.Value),
            (if Q1 >= Q2 then 0.0 else -A2.Value)];
         Gn (1) := Gn (1) - (if P1 <= P2 then 1.0 + E1.Value else 0.0);
         Gn (2) := Gn (2) - (if P1 <= P2 then A1.Value else 0.0);
         Gn (3) := Gn (3) - (if P1 <= P2 then 0.0 else 1.0 + E2.Value);
         Gn (4) := Gn (4) - (if P1 <= P2 then 0.0 else A2.Value);
      end if;
      return Gn;
   end Main_Gradient;

   procedure Take_Sides
     (R              : in out Result;
      A1, E1, A2, E2 : Measured;
      S              : Vec;
      Corr           : Correlation;
      Won            : in out Real) is
   begin
      Take_Side
        (R, [-2.0 * E1.Value, -2.0 * A1.Value, 0.0, 0.0], S, Corr, Won);
      Take_Side
        (R, [0.0, 0.0, -2.0 * E2.Value, -2.0 * A2.Value], S, Corr, Won);
      for K in 0 .. 3 loop
         Take_Side
           (R,
            [(if K mod 2 = 0 then 1.0 - E1.Value else 0.0)
             - (if K / 2 = 0 then 1.0 + E1.Value else 0.0),
             (if K mod 2 = 0 then -A1.Value else 0.0)
             - (if K / 2 = 0 then A1.Value else 0.0),
             (if K mod 2 = 1 then 1.0 - E2.Value else 0.0)
             - (if K / 2 = 1 then 1.0 + E2.Value else 0.0),
             (if K mod 2 = 1 then -A2.Value else 0.0)
             - (if K / 2 = 1 then A2.Value else 0.0)],
            S,
            Corr,
            Won);
      end loop;
   end Take_Sides;

   function Apsis_Gap
     (A1, E1, A2, E2 : Measured; Corr : Correlation) return Result
   is
      V       : constant Vec := [A1.Value, E1.Value, A2.Value, E2.Value];
      S       : constant Vec :=
        [A1.Std_Dev, E1.Std_Dev, A2.Std_Dev, E2.Std_Dev];
      Names   : constant Name_Array :=
        [To_Text ("a1"), To_Text ("e1"), To_Text ("a2"), To_Text ("e2")];
      Plain   : constant Scr.Nrm.Real_Result :=
        Scr.Apsis_Gap (A1.Value, E1.Value, A2.Value, E2.Value);
      Problem : constant String := Correlation_Problem (Corr, 4);
      Q1      : constant Real := A1.Value * (1.0 - E1.Value);
      Q2      : constant Real := A2.Value * (1.0 - E2.Value);
      P1      : constant Real := A1.Value * (1.0 + E1.Value);
      P2      : constant Real := A2.Value * (1.0 + E2.Value);
      --  Gradients of the branch quantities q1 - q2 and apo1 - apo2.
      Gq      : constant Vec :=
        [1.0 - E1.Value, -A1.Value, -(1.0 - E2.Value), A2.Value];
      Gp      : constant Vec :=
        [1.0 + E1.Value, A1.Value, -(1.0 + E2.Value), -A2.Value];
      Won     : Real := -1.0;
      Gn      : Vec (1 .. 4);
      R       : Result;
      Dq      : Real;
      Dp      : Real;
   begin
      if First_Bad_Std_Dev (S) /= 0 then
         return
           (Ok => False, Err => Bad_Std_Dev (Names (First_Bad_Std_Dev (S))));
      elsif Problem /= "" then
         return (Ok => False, Err => Invalid ("correlation", Problem));
      elsif not Plain.Ok then
         return (Ok => False, Err => Plain.Err);
      end if;
      Gn := Main_Gradient (A1, E1, A2, E2);
      R :=
        Finish
          (Plain.Value,
           Gn,
           V,
           S,
           Corr,
           Names,
           [0.0, 0.0, 0.0, 0.0],
           [No_Hi, 1.0, No_Hi, 1.0]);
      --  Nearby seams: q1 = q2 and apo1 = apo2 (the value is continuous, so
      --  the step is zero). Take the largest deviation of all sides.
      Dq := Propagate (Gq, S, Corr) * 2.0;
      Dp := Propagate (Gp, S, Corr) * 2.0;
      if (Dq > 0.0 and then abs (Q1 - Q2) <= Dq)
        or else (Dp > 0.0 and then abs (P1 - P2) <= Dp)
      then
         Won := R.Std_Dev;
         Take_Sides (R, A1, E1, A2, E2, S, Corr, Won);
         R.Note := Near_Limit;
         R.Input :=
           (if Dq > 0.0 and then abs (Q1 - Q2) <= Dq
            then Main_Input (Gq, S, Names)
            else Main_Input (Gp, S, Names));
      end if;
      return R;
   end Apsis_Gap;

   function Apsis_Gap (A1, E1, A2, E2 : Measured) return Result
   is (Apsis_Gap (A1, E1, A2, E2, Identity (4)));

   function Encounter_Duration
     (Miss, Speed, D : Measured; Corr : Correlation) return Result
   is
      V       : constant Vec := [Miss.Value, Speed.Value, D.Value];
      S       : constant Vec := [Miss.Std_Dev, Speed.Std_Dev, D.Std_Dev];
      Names   : constant Name_Array :=
        [To_Text ("miss"), To_Text ("speed"), To_Text ("d")];
      Plain   : constant Scr.Nrm.Real_Result :=
        Scr.Encounter_Duration (Miss.Value, Speed.Value, D.Value);
      Problem : constant String := Correlation_Problem (Corr, 3);
      Gb      : constant Vec := [1.0, 0.0, -1.0];
      Gn      : Vec (1 .. 3) := [0.0, 0.0, 0.0];
      Sb      : Real;
      R       : Result;
   begin
      if First_Bad_Std_Dev (S) /= 0 then
         return
           (Ok => False, Err => Bad_Std_Dev (Names (First_Bad_Std_Dev (S))));
      elsif Problem /= "" then
         return (Ok => False, Err => Invalid ("correlation", Problem));
      elsif not Plain.Ok then
         return (Ok => False, Err => Plain.Err);
      end if;
      if Miss.Value < D.Value then
         declare
            Root : constant Real :=
              Plain.Value * Speed.Value * 0.5;  --  sqrt (d*d - miss*miss)
         begin
            Gn :=
              [-2.0 * Miss.Value / (Speed.Value * Root),
               -Plain.Value / Speed.Value,
               2.0 * D.Value / (Speed.Value * Root)];
         end;
      end if;
      R :=
        Finish
          (Plain.Value,
           Gn,
           V,
           S,
           Corr,
           Names,
           [0.0, 0.0, 0.0],
           [No_Hi, No_Hi, No_Hi]);
      --  The seam miss = d: the value is continuous (step zero). The side
      --  beyond the seam has gradient zero; the other side is used only where
      --  its slope is finite.
      Sb := Propagate (Gb, S, Corr) * 2.0;
      if Sb > 0.0 and then abs (Miss.Value - D.Value) <= Sb then
         R.Note := Near_Limit;
         R.Input := Main_Input (Gb, S, Names);
      end if;
      return R;
   end Encounter_Duration;

   function Encounter_Duration (Miss, Speed, D : Measured) return Result
   is (Encounter_Duration (Miss, Speed, D, Identity (3)));
end Ricemath_Conjunction.Screen_Measured;
