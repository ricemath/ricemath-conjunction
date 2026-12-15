with Ada.Text_IO;
with Ada.Strings.Unbounded;
with Ada.Numerics.Generic_Elementary_Functions;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Conjunction.Screen;
with Ricemath_Conjunction.Square;
with Ricemath_Conjunction.Gauss2;
with Ricemath_Conjunction.Normal;

package body Test_Screen_Square is
   use AUnit.Assertions;
   use AUnit.Test_Cases.Registration;
   use Ada.Strings.Unbounded;
   use Fixture_Reader;
   use Ricemath_Conjunction;
   type Numbers is array (1 .. 9) of Long_Float;
   function Split (S : String; Sep : Character := ' ') return Field_Vectors.Vector is
      V : Field_Vectors.Vector;
      First : Positive := S'First;
   begin
      for I in S'First .. S'Last + 1 loop
         if I > S'Last or else S (I) = Sep then
            if I > First then
               V.Append (To_Unbounded_String (S (First .. I - 1)));
            end if;
            First := I + 1;
         end if;
      end loop;
      return V;
   end Split;
   function Parse_Args (S : String) return Numbers is
      pragma Suppress (Validity_Check);
      V : constant Field_Vectors.Vector := Split (S);
      N : Numbers := [others => 0.0];
   begin
      for I in V.First_Index .. V.Last_Index loop
         N (I) := To_Long (To_String (V (I)));
      end loop;
      return N;
   end Parse_Args;
   function Error_Name (E : Error) return String is
     (if E.Kind = Invalid_Input then "InvalidInput:" & To_String (E.Name)
      elsif E.Kind = No_Value then "NoValue" else "NoConvergence");

   generic
      type Real is digits <>;
   package For_Real is
      procedure Replay (Path : String);
      procedure Ellipsoids (Path : String);
      procedure Properties;
      function Square_Value (A : Numbers) return Long_Float;
      function Sphere_Value (Radius, Fraction : Long_Float) return Long_Float;
   end For_Real;
   package body For_Real is
      pragma Suppress (Validity_Check); -- IEEE nonfinite fixture inputs
      package Ty is new Ricemath_Conjunction.Types (Real);
      package G is new Ricemath_Conjunction.Gauss2 (Real, Ty);
      package Nrm is new Ricemath_Conjunction.Normal (Real);
      package S is new Ricemath_Conjunction.Screen (Real, Ty, Nrm);
      package Q is new Ricemath_Conjunction.Square (Real, Ty, G, Nrm);
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      Eps : constant Long_Float := Long_Float (Real'Model_Epsilon);
      function Evaluate (Fn : String; A : Numbers) return Nrm.Real_Result is
      begin
         if Fn = "apsis_gap" then
            return S.Apsis_Gap (Real (A (1)), Real (A (2)), Real (A (3)), Real (A (4)));
         elsif Fn = "encounter_duration" then
            return S.Encounter_Duration (Real (A (1)), Real (A (2)), Real (A (3)));
         end if;
         return Q.Pc_Equal_Area_Square
           ((Real (A (1)), Real (A (2)), Real (A (3)), Real (A (4)), Real (A (5))), Real (A (6)));
      end Evaluate;
      procedure Check (P : Nrm.Real_Result; Err, O, Scale, X : String;
                       K : Long_Float; Label_Text : String) is
         Y : Long_Float;
      begin
         if Err /= "-" then
            Assert (not P.Ok and then Error_Name (P.Err) = Err, Label_Text & " error");
         else
            Assert (P.Ok, Label_Text & " unexpected error");
            Y := Long_Float (P.Value);
            Assert (Within (Y, To_Long (O), K, Eps, To_Long (Scale)), Label_Text & " O");
            if X /= "-" then
               Assert (Fixture_Replay.Route_X
                 (Y, To_Long (X), To_Long (O), K, Eps, To_Long (Scale)), Label_Text & " X");
            end if;
         end if;
      end Check;
      --  Given every screen/square fixture row, when replayed at each width,
      --  then O/X bounds and the error kind and input name must match.
      procedure Replay (Path : String) is
         Tab : constant Table := Read (Path);
         Counts, Errors : array (1 .. 3) of Natural := [others => 0];
         I : Positive;
      begin
         for R of Tab.Rows loop
            declare
               function Col (C : String) return String is (Field (R, Column (Tab, C)));
               Fn : constant String := Col ("function");
            begin
               if Fn in "apsis_gap" | "encounter_duration" | "pc_equal_area_square" then
                  I := (if Fn = "apsis_gap" then 1 elsif Fn = "encounter_duration" then 2 else 3);
                  declare
                     P : constant Nrm.Real_Result := Evaluate (Fn, Parse_Args (Col ("args")));
                  begin
                     Check (P, Col ("error"), Col ("o"), Col ("scale"), Col ("x"),
                            (if Col ("k") = "-" then 32.0 else To_Long (Col ("k"))), Fn & R.Line'Image);
                     if P.Ok and then I = 3 then
                        Assert (P.Value >= 0.0 and then P.Value <= 1.0, "Pc bounds");
                     end if;
                  end;
                  Counts (I) := Counts (I) + 1;
                  Errors (I) := Errors (I) + Boolean'Pos (Col ("error") /= "-");
               end if;
            end;
         end loop;
         Assert (Counts (1) = 24 and then Counts (2) = 20 and then
           Counts (3) = (if Real'Digits = Float'Digits then 39 else 41), "fixture counts");
         Assert (Errors (1) = (if Real'Digits = Float'Digits then 17 else 16)
           and then Errors (2) = 11 and then Errors (3) = 23, "error counts");
      end Replay;
      procedure Ellipsoid_Cell (Fn, Cell : String) is
         Parts : constant Field_Vectors.Vector := Split (Cell, '|');
         A : constant Numbers := Parse_Args (To_String (Parts (1)));
         Dr : constant Ty.Vector3 := (Real (A (1)), Real (A (2)), Real (A (3)));
         Dv : constant Ty.Vector3 := (Real (A (4)), Real (A (5)), Real (A (6)));
         Ax : constant Ty.Vector3 := (Real (A (7)), Real (A (8)), Real (A (9)));
         P : Nrm.Real_Result;
         Pair : S.Pair_Result;
      begin
         if Fn = "ellipsoid_duration" then
            P := S.Ellipsoid_Duration (Dr, Dv, Ax);
         else
            Pair := S.Ellipsoid_Entry_Exit (Dr, Dv, Ax);
         end if;
         Assert (Natural (Parts.Length) = (if Fn = "ellipsoid_duration" then 2 else 3), "arity");
         for I in 2 .. Parts.Last_Index loop
            if Fn /= "ellipsoid_duration" then
               P := (if Pair.Ok then (True, Pair.Value (I - 1)) else (False, Pair.Err));
            end if;
            declare
               F : constant Field_Vectors.Vector := Split (To_String (Parts (I)));
            begin
               Assert (Natural (F.Length) = 4, "expected fields");
               Check (P, To_String (F (1)), To_String (F (2)), To_String (F (3)),
                      To_String (F (4)), 32.0, Fn & Cell);
            end;
         end loop;
      end Ellipsoid_Cell;
      procedure Ellipsoids (Path : String) is
         File : Ada.Text_IO.File_Type;
         Counts : array (1 .. 2) of Natural := [others => 0];
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  declare
                     Cells : constant Field_Vectors.Vector := Split (Line, ASCII.HT);
                     Fn : constant String := To_String (Cells (1));
                     I : constant Positive := (if Fn = "ellipsoid_duration" then 2 else 1);
                  begin
                     for J in 2 .. Cells.Last_Index loop
                        Ellipsoid_Cell (Fn, To_String (Cells (J)));
                        Counts (I) := Counts (I) + 1;
                     end loop;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Counts (1) >= 58 and then Counts (2) >= 58, "ellipsoid counts");
      end Ellipsoids;
      function Square_Value (A : Numbers) return Long_Float is
         P : constant Nrm.Real_Result := Evaluate ("pc_equal_area_square", A);
      begin
         Assert (P.Ok, "cross-width input");
         return Long_Float (P.Value);
      end Square_Value;
      function Sphere_Value (Radius, Fraction : Long_Float) return Long_Float is
         R : constant Real := Real (Radius);
         F : constant Real := Real (Fraction);
         P : constant Nrm.Real_Result := S.Ellipsoid_Duration
           ([-3.0 * R, R * F, 0.0], [2.0, 0.0, 0.0], [R, R, R]);
      begin
         Assert (P.Ok, "sphere cross-width input");
         return Long_Float (P.Value);
      end Sphere_Value;
      procedure Sphere_Properties is
         Rs : constant array (1 .. 3) of Real := (1.0, 4.0, 10000.0);
         Fractions : constant array (1 .. 5) of Real := (0.0, 0.25, 0.75, 1.0, 1.5);
         Dr : Ty.Vector3;
         Dv : constant Ty.Vector3 := [2.0, 0.0, 0.0];
         D, Sphere : Nrm.Real_Result;
         P : S.Pair_Result;
      begin
         for R of Rs loop
            for F of Fractions loop
               Dr := [-3.0 * R, R * F, 0.0];
               D := S.Ellipsoid_Duration (Dr, Dv, [R, R, R]);
               Sphere := S.Encounter_Duration (R * F, 2.0, R);
               Assert (D.Ok and then Sphere.Ok and then
                 abs (D.Value - Sphere.Value) <= 32.0 * Real'Model_Epsilon * R, "sphere");
               if F <= 1.0 then
                  P := S.Ellipsoid_Entry_Exit (Dr, Dv, [R, R, R]);
                  Assert (P.Ok and then abs (P.Value (2) - P.Value (1) - D.Value) <=
                    256.0 * Real'Model_Epsilon * R, "entry exit duration");
                  if F = 1.0 then
                     Assert (P.Value (1) = P.Value (2), "tangent double root");
                  end if;
               end if;
            end loop;
         end loop;
      end Sphere_Properties;
      procedure Input_Properties is
         P : Nrm.Real_Result;
         Cases : constant array (1 .. 4) of Numbers :=
           ([0.0, 1.0, 0.0, 1.0, others => 0.0],
            [1.0, 1.0, 0.0, 1.0, others => 0.0],
            [1.0, 0.0, 0.0, 1.0, others => 0.0],
            [1.0, 0.0, 2.0, 1.0, others => 0.0]);
         Names : constant array (1 .. 4) of String (1 .. 2) := ("a1", "e1", "a2", "e2");
      begin
         for I in Cases'Range loop
            P := Evaluate ("apsis_gap", Cases (I));
            Assert (not P.Ok and then Error_Name (P.Err) = "InvalidInput:" & Names (I), "gap order");
         end loop;
         P := S.Encounter_Duration (0.0, 0.0, 1.0);
         Assert (not P.Ok and then Error_Name (P.Err) = "InvalidInput:speed", "speed error");
         P := Q.Pc_Equal_Area_Square ((0.0, 0.0, 1.0, 0.0, 1.0), Real (To_Long ("nan")));
         Assert (not P.Ok and then Error_Name (P.Err) = "InvalidInput:r", "NaN radius");
      end Input_Properties;
      procedure Screen_Properties is
         type Four is array (1 .. 4) of Real;
         Cases : constant array (1 .. 4) of Four :=
           ((1.0, 0.0, 2.0, 0.0), (1.5, 0.25, 3.0, 0.5),
            (7.0, 0.125, 6.5, 0.0), (2.0, 0.5, 2.0, 0.5));
         P, V : Nrm.Real_Result;
      begin
         for A of Cases loop
            P := S.Apsis_Gap (A (1), A (2), A (3), A (4));
            V := S.Apsis_Gap (A (3), A (4), A (1), A (2));
            Assert (P.Ok and then V.Ok and then P.Value = V.Value, "gap symmetry");
         end loop;
         P := S.Apsis_Gap (1.0, 0.1, 1.2, 0.3);
         Assert (P.Ok and then abs (P.Value + 0.2) <= 8.0 * Real'Model_Epsilon, "crossing");
         Assert (S.Encounter_Duration (1.0, 1.0, 1.0).Value = 0.0 and then
                 S.Encounter_Duration (2.0, 3.0, 1.0).Value = 0.0, "outside");
         Assert (S.Encounter_Duration (0.0, 4.0, 4.0).Value =
                 S.Encounter_Duration (0.0, 2.0, 4.0).Value / 2.0, "speed scaling");
         Assert (S.Encounter_Duration (0.0, 1.0, 2.0).Value >
                 S.Encounter_Duration (0.5, 1.0, 2.0).Value and then
                 S.Encounter_Duration (0.5, 1.0, 2.0).Value >
                 S.Encounter_Duration (1.5, 1.0, 2.0).Value, "miss monotonicity");
      end Screen_Properties;
      Ty_Encounters : constant array (1 .. 2) of Ty.Encounter :=
        ((1.0, -2.0, 4.0, -1.5, 2.0), (0.3, 0.8, 2.0, 0.0, 0.4));
      Radii : constant array (1 .. 2) of Real := (0.15, 0.7);
      Growth_Radii : constant array (1 .. 3) of Real := (0.05, 0.25, 1.0);
      --  Given valid geometry and covariance, when inputs are transformed,
      --  then the Rust symmetry, limit and scaling properties must hold.
      procedure Properties is
         type Five is array (1 .. 5) of Real;
         Cases : constant array (1 .. 3) of Five :=
           ((0.4, -0.7, 2.0, 0.5, 0.3), (0.0, 1.2, 4.0, 0.25, 0.1),
            (-1.5, 0.2, 9.0, 1.0, 1.0));
         E : Ty.Encounter;
         P, V : Nrm.Real_Result;
         H, Want, Previous : Real;
      begin
         Screen_Properties;
         Sphere_Properties;
         Input_Properties;
         for A of Cases loop
            E := (A (1), A (2), A (3), 0.0, A (4));
            P := Q.Pc_Equal_Area_Square (E, A (5));
            H := A (5) * Math.Sqrt (Real (Long_Float'(Ada.Numerics.Pi))) * 0.5;
            Want := Nrm.Normal_Centred (-A (1) / Math.Sqrt (A (3)), H / Math.Sqrt (A (3))).Value *
                    Nrm.Normal_Centred (-A (2) / Math.Sqrt (A (4)), H / Math.Sqrt (A (4))).Value;
            Assert (P.Ok and then abs (P.Value - Want) <= (if Real'Digits = Float'Digits then 64.0 * Real'Model_Epsilon else 1.0e-14) * Want, "diagonal");
         end loop;
         for E0 of Ty_Encounters loop
            for R of Radii loop
               P := Q.Pc_Equal_Area_Square (E0, R);
               V := Q.Pc_Equal_Area_Square ((-E0.ZM, E0.XM, E0.SZZ, -E0.SXZ, E0.SXX), R);
               Assert (P.Ok and then V.Ok and then abs (P.Value - V.Value) <=
                       (if Real'Digits = Float'Digits then 512.0 * Real'Model_Epsilon else 1.0e-13) * P.Value, "quarter turn");
            end loop;
         end loop;
         E := (0.5, -0.25, 1.0, 0.2, 0.8);
         Previous := 0.0;
         for R of Growth_Radii loop
            P := Q.Pc_Equal_Area_Square (E, R);
            Assert (P.Ok and then P.Value > Previous, "radius monotonicity");
            Previous := P.Value;
         end loop;
      end Properties;
   end For_Real;
   package F64 is new For_Real (Long_Float);
   package F32 is new For_Real (Float);
   procedure Width_Agreement is
      Cases : constant array (1 .. 7) of Numbers :=
        ([0.3, -0.4, 0.09, -0.05, 0.16, 0.6, others => 0.0],
         [0.0, 0.0, 1.0, 0.0, 1.0, 1.0, others => 0.0],
         [0.5, -0.2, 4.0, 0.0, 1.0, 0.4, others => 0.0],
         [1.0, -2.0, 4.0, -1.5, 2.0, 0.5, others => 0.0],
         [0.0, 0.0, 1.0e-4, 0.0, 1.0e-4, 1.0, others => 0.0],
         [8.0, 0.0, 1.0, 0.0, 1.0, 0.5, others => 0.0],
         [30.0, 0.0, 1.0, 0.0, 1.0, 0.01, others => 0.0]);
      P64, P32 : Long_Float;
      Rs : constant array (1 .. 3) of Long_Float := (1.0, 4.0, 10000.0);
      Fs : constant array (1 .. 5) of Long_Float := (0.0, 0.25, 0.75, 1.0, 1.5);
   begin
      for A of Cases loop
         P64 := F64.Square_Value (A);
         P32 := F32.Square_Value (A);
         if P64 > 1.0e-20 then
            Assert (abs (P32 - P64) <= 1.0e-3 * P64, "width agreement");
         end if;
      end loop;
      for R of Rs loop
         for F of Fs loop
            P64 := F64.Sphere_Value (R, F);
            P32 := F32.Sphere_Value (R, F);
            Assert (abs (P32 - P64) <= 32.0 * Long_Float (Float'Model_Epsilon) * R,
                    "ellipsoid width agreement");
         end loop;
      end loop;
   end Width_Agreement;
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F64.Replay ("tests/fixtures/values.tsv");
      F32.Replay ("tests/fixtures/values_f32.tsv");
      F64.Ellipsoids ("tests/data/ellipsoid.tsv");
      F32.Ellipsoids ("tests/data/ellipsoid_f32.tsv");
      Width_Agreement;
      F64.Properties;
      F32.Properties;
   end Run;
   overriding procedure Register_Tests (T : in out Case_Type) is
   begin
      Register_Routine (T, Run'Access, "screen and square O X P in both widths");
   end Register_Tests;
   overriding function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("screen and square");
   end Name;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (new Case_Type);
      return S;
   end Suite;
end Test_Screen_Square;
