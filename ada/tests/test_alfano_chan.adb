with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Conjunction.Alfano;
with Ricemath_Conjunction.Chan;
with Ricemath_Conjunction.Gauss2;
with Ricemath_Conjunction.Normal;
with Ricemath_Conjunction.Foster;
with Fixture_Replay;
with Ricemath_Conjunction.Screen;
with Ricemath_Conjunction.Square;
with Ada.Text_IO;
with Ada.Numerics.Long_Elementary_Functions;

package body Test_Alfano_Chan is

   use AUnit.Assertions;
   use AUnit.Test_Cases.Registration;
   use Ada.Strings.Unbounded;
   use Fixture_Reader;
   use Ricemath_Conjunction;

   package Ty64 is new Ricemath_Conjunction.Types (Long_Float);
   package G64 is new Ricemath_Conjunction.Gauss2 (Long_Float, Ty64);
   package A64 is new Ricemath_Conjunction.Alfano (Long_Float, Ty64, G64);
   package C64 is new Ricemath_Conjunction.Chan (Long_Float, Ty64);
   package Ty32 is new Ricemath_Conjunction.Types (Float);
   package G32 is new Ricemath_Conjunction.Gauss2 (Float, Ty32);
   package A32 is new Ricemath_Conjunction.Alfano (Float, Ty32, G32);
   package C32 is new Ricemath_Conjunction.Chan (Float, Ty32);

   package Math renames Ada.Numerics.Long_Elementary_Functions;
   package N64 is new Ricemath_Conjunction.Normal (Long_Float);
   package Sq64 is new Ricemath_Conjunction.Square (Long_Float, Ty64, G64, N64);
   package F64 is new Ricemath_Conjunction.Foster (Long_Float, Ty64, G64, N64);

   type Numbers is array (1 .. 9) of Long_Float;

   function Tokens (Text : String; Sep : Character) return Field_Vectors.Vector is
      Copy : String := Text;
   begin
      for C of Copy loop
         if C = Sep then C := ASCII.HT; end if;
      end loop;
      return Parse (Copy).Columns;
   end Tokens;
   procedure Split (Text : String; N : out Numbers; Count : out Natural) is
      --  Nonfinite inputs must reach the public input checks.
      pragma Suppress (Validity_Check);
      First : Positive := Text'First;
   begin
      N := [others => 0.0];
      Count := 0;
      for I in Text'First .. Text'Last + 1 loop
         if I > Text'Last or else Text (I) = ' ' then
            if I > First then
               Count := Count + 1;
               N (Count) := To_Long (Text (First .. I - 1));
            end if;
            First := I + 1;
         end if;
      end loop;
   end Split;

   function Err_Text (E : Error) return Unbounded_String
   is (To_Unbounded_String
         ((if E.Kind = Invalid_Input
           then "InvalidInput:" & To_String (E.Name)
           elsif E.Kind = No_Value then "NoValue"
           else "NoConvergence")));

   generic
      type Real is digits <>;
      with package Ty is new Ricemath_Conjunction.Types (Real);
      with package G is new Ricemath_Conjunction.Gauss2 (Real, Ty);
      with package A is new Ricemath_Conjunction.Alfano (Real, Ty, G);
      with package C is new Ricemath_Conjunction.Chan (Real, Ty);
      Eps : Long_Float;
   package Replay_For is
      procedure Replay (Path : String);
      procedure Ellipsoids (Path : String);
   end Replay_For;
   package body Replay_For is
      pragma Suppress (Validity_Check);  --  replay IEEE nonfinite inputs
      package Nrm is new Ricemath_Conjunction.Normal (Real);
      package F is new Ricemath_Conjunction.Foster (Real, Ty, G, Nrm);
      package Scr is new Ricemath_Conjunction.Screen (Real, Ty, Nrm);
      package Sq is new Ricemath_Conjunction.Square (Real, Ty, G, Nrm);
      function Evaluate (Fn, Var : String; N : Numbers) return Nrm.Real_Result is
         E : constant Ty.Encounter :=
           (Real (N (1)), Real (N (2)), Real (N (3)), Real (N (4)), Real (N (5)));
         P : G.Principal_Result;
         M : A.Pc_Max_Result;
         S : G.Real_Result;
         Q : C.Real_Result;
         Dr : constant Ty.Vector3 := [Real (N (1)), Real (N (2)), Real (N (3))];
         Dv : constant Ty.Vector3 := [Real (N (4)), Real (N (5)), Real (N (6))];
         Ax : constant Ty.Vector3 := [Real (N (7)), Real (N (8)), Real (N (9))];
         Pair : Scr.Pair_Result;
      begin
         if Fn = "apsis_gap" then
            return Scr.Apsis_Gap (Real (N (1)), Real (N (2)), Real (N (3)), Real (N (4)));
         elsif Fn = "encounter_duration" then
            return Scr.Encounter_Duration (Real (N (1)), Real (N (2)), Real (N (3)));
         elsif Fn = "pc_equal_area_square" then
            return Sq.Pc_Equal_Area_Square (E, Real (N (6)));
         elsif Fn = "ellipsoid_duration" then
            return Scr.Ellipsoid_Duration (Dr, Dv, Ax);
         elsif Fn = "ellipsoid_entry_exit" then
            Pair := Scr.Ellipsoid_Entry_Exit (Dr, Dv, Ax);
            return (if Pair.Ok then (True, Pair.Value (Positive'Value (Var))) else (False, Pair.Err));
         elsif Fn = "principal_2d" then
            P := G.Principal_2D (Real (N (1)), Real (N (2)), Real (N (3)));
            return (if not P.Ok then (False, P.Err) else (True,
              (if Var = "var_major" then P.Value.Var_Major
               elsif Var = "var_minor" then P.Value.Var_Minor else P.Value.Angle)));
         elsif Fn = "pc_max_small_radius" then
            M := A.Pc_Max_Small_Radius (E, Real (N (6)));
            return (if not M.Ok then (False, M.Err) else
              (True, (if Var = "k" then M.Value.K else M.Value.Pc)));
         elsif Fn = "pc_chan" then
            Q := C.Pc_Chan (E, Real (N (6)));
            return (if Q.Ok then (True, Q.Value) else (False, Q.Err));
         elsif Fn in "mahalanobis_2d" | "pc_small_radius" then
            S := (if Fn = "mahalanobis_2d" then G.Mahalanobis_2D (E)
                  else G.Pc_Small_Radius (E, Real (N (6))));
            return (if S.Ok then (True, S.Value) else (False, S.Err));
         elsif Fn in "pc_foster" | "pc_equal_area_square" then
            return F.Pc_Foster (E, Real (N (6)));
         elsif Fn = "normal_interval" then
            return Nrm.Normal_Interval (Real (N (1)), Real (N (2)));
         elsif Fn = "normal_centred" then
            return Nrm.Normal_Centred (Real (N (1)), Real (N (2)));
         elsif Fn = "normal_upper_tail" then
            return Nrm.Normal_Upper_Tail (Real (N (1)));
         elsif Fn = "normal_quantile" then
            return Nrm.Normal_Quantile (Real (N (1)));
         end if;
         return Nrm.Normal_Upper_Quantile (Real (N (1)));
      end Evaluate;
      procedure Property (Fn : String; N : Numbers; P : Nrm.Real_Result) is
         Got : constant Long_Float := Long_Float (P.Value);
         Q : Nrm.Real_Result;
         E : constant Ty.Encounter := (Real (N (1)), Real (N (2)), Real (N (3)), Real (N (4)), Real (N (5)));
         H, Want : Real;
         Wide : N64.Real_Result;
         Pair : Scr.Pair_Result;
      begin
         if Fn = "apsis_gap" then
            Q := Scr.Apsis_Gap (Real (N (3)), Real (N (4)), Real (N (1)), Real (N (2)));
            Assert (Q.Ok and then Q.Value = P.Value, "gap symmetry");
            Assert (abs (Scr.Apsis_Gap (1.0, 0.1, 1.2, 0.3).Value + 0.2) <= 8.0 * Real'Model_Epsilon, "crossing");
         elsif Fn = "encounter_duration" then
            Assert (Scr.Encounter_Duration (1.0, 1.0, 1.0).Value = 0.0 and then Scr.Encounter_Duration (2.0, 3.0, 1.0).Value = 0.0, "outside");
            Assert (Scr.Encounter_Duration (0.0, 4.0, 4.0).Value = Scr.Encounter_Duration (0.0, 2.0, 4.0).Value / 2.0, "speed scaling");
            Assert (Scr.Encounter_Duration (0.0, 1.0, 2.0).Value > Scr.Encounter_Duration (0.5, 1.0, 2.0).Value and then Scr.Encounter_Duration (0.5, 1.0, 2.0).Value > Scr.Encounter_Duration (1.5, 1.0, 2.0).Value, "miss monotonicity");
         elsif Fn = "ellipsoid_duration" and then N (7) = N (8) and then N (8) = N (9) and then N (5) = 0.0 and then N (6) = 0.0 and then N (1) /= 0.0 and then abs N (7) <= 10000.0 then
            Q := Scr.Encounter_Duration (Real (Math.Sqrt (N (2) * N (2) + N (3) * N (3))), abs Real (N (4)), Real (N (7)));
            Assert (Q.Ok and then abs (P.Value - Q.Value) <= 32.0 * Real'Model_Epsilon * Real (N (7)), "sphere reduction");
            Pair := Scr.Ellipsoid_Entry_Exit ([Real (N (1)), Real (N (2)), Real (N (3))], [Real (N (4)), 0.0, 0.0], [others => Real (N (7))]);
            Assert (not Pair.Ok or else abs (Pair.Value (2) - Pair.Value (1) - P.Value) <= 256.0 * Real'Model_Epsilon * Real (N (7)), "boundary duration");
         elsif Fn = "pc_equal_area_square" and then N (3) < 100.0 and then N (5) < 100.0 and then N (6) < 100.0 then
            Wide := Sq64.Pc_Equal_Area_Square ((N (1), N (2), N (3), N (4), N (5)), N (6));
            Assert (Wide.Ok and then (Wide.Value <= 1.0e-20 or else abs (Long_Float (P.Value) - Wide.Value) <= 1.0e-3 * Wide.Value), "width agreement");
            Q := Sq.Pc_Equal_Area_Square ((-E.ZM, E.XM, E.SZZ, -E.SXZ, E.SXX), Real (N (6)));
            Assert (Q.Ok and then abs (Q.Value - P.Value) <= 512.0 * Real'Model_Epsilon * P.Value, "quarter turn");
            Q := Sq.Pc_Equal_Area_Square (E, Real (N (6)) * 2.0);
            Assert (Q.Ok and then Q.Value >= P.Value, "radius monotonicity");
            if E.SXZ = 0.0 then
               H := Real (N (6)) * Real (Math.Sqrt (Ada.Numerics.Pi)) * 0.5;
               Want := Nrm.Normal_Centred (-E.XM / Real (Math.Sqrt (N (3))), H / Real (Math.Sqrt (N (3)))).Value *
                 Nrm.Normal_Centred (-E.ZM / Real (Math.Sqrt (N (5))), H / Real (Math.Sqrt (N (5)))).Value;
               Assert (abs (P.Value - Want) <= 64.0 * Real'Model_Epsilon * Want, "diagonal product");
            end if;
         end if;
         if Fn in "pc_foster" | "pc_equal_area_square" then
            Assert (Got >= 0.0 and then Got <= 1.0, "Pc bounds");
         elsif Fn in "normal_quantile" | "normal_upper_quantile" then
            Q := (if Fn = "normal_quantile" then
                  Nrm.Normal_Interval (Real (To_Long ("-inf")), P.Value)
                  else Nrm.Normal_Upper_Tail (P.Value));
            Assert (Q.Ok and then abs (Long_Float (Q.Value) - N (1)) <=
              64.0 * Eps * (N (1) + abs Got * Math.Exp (-Got * Got / 2.0) /
                Math.Sqrt (2.0 * Ada.Numerics.Pi)), "quantile round trip");
         end if;
      end Property;
      procedure Check (Tab : Table; R : Row; Is_Error : out Boolean) is
         function Col (Name : String) return String is
           (Field (R, Column (Tab, Name)));
         function Num (Name : String) return Long_Float is (To_Long (Col (Name)));
         Fn : constant String := Col ("function");
         N : Numbers;
         Count : Natural;
         P : Nrm.Real_Result;
         Got : Long_Float;
      begin
         Split (Col ("args"), N, Count);
         P := Evaluate (Fn, Col ("variant"), N);
         Is_Error := not Is_Absent (Col ("error"));
         if Is_Error then
            Assert (not P.Ok and then To_String (Err_Text (P.Err)) = Col ("error"),
                    "error line" & R.Line'Image);
         else
            Assert (P.Ok, "unexpected error line" & R.Line'Image);
            Got := Long_Float (P.Value);
            Assert (Within (Got, Num ("o"), Num ("k"), Eps, Num ("scale")),
                    "route O line" & R.Line'Image);
            if not Is_Absent (Col ("x")) then
               Assert (Fixture_Replay.Route_X
                 (Got, Num ("x"), Num ("o"), Num ("k"), Eps, Num ("scale")),
                 "route X line" & R.Line'Image);
            end if;
            Property (Fn, N, P);
         end if;
      end Check;
      procedure Replay (Path : String) is
         Tab : constant Table := Read (Path);
         Seen, Errors : Natural := 0;
         Is_Error : Boolean;
      begin
         for R of Tab.Rows loop
            if Field (R, Column (Tab, "function")) in
              "pc_chan" | "pc_max_small_radius" | "pc_foster" | "principal_2d" |
              "mahalanobis_2d" | "pc_small_radius" | "normal_interval" |
              "normal_centred" | "normal_upper_tail" | "normal_quantile" |
              "normal_upper_quantile" | "apsis_gap" | "encounter_duration" | "pc_equal_area_square"
            then
               Check (Tab, R, Is_Error);
               Seen := Seen + 1;
               Errors := Errors + Boolean'Pos (Is_Error);
            end if;
         end loop;
         if Path = "tests/fixtures/values.tsv" then
            Assert (Seen = 401 and then Errors = 183, "f64 rows");
         elsif Path = "tests/fixtures/values_f32.tsv" then
            Assert (Seen = 392 and then Errors = 184, "f32 rows");
         else
            Assert (Seen = (if Real'Digits = Float'Digits then 106 else 112)
                    and then Errors = 15, "quantile rows");
         end if;
      end Replay;
      procedure Ellipsoids (Path : String) is
         File : Ada.Text_IO.File_Type;
         Count : Natural := 0;
         Bad : Boolean;
         Tab : constant Character := ASCII.HT;
         Header : constant String := "function" & Tab & "variant" & Tab & "args" & Tab &
           "error" & Tab & "o" & Tab & "scale" & Tab & "x" & Tab & "k" & ASCII.LF;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               Cells : Table;
            begin
               if Line'Length > 0 and then Line (1) /= '#' then
                  Cells := Parse (Line);
               end if;
               for I in 2 .. Cells.Columns.Last_Index loop
                  declare
                     Parts : constant Field_Vectors.Vector := Tokens (To_String (Cells.Columns (I)), '|');
                  begin
                     for J in 2 .. Parts.Last_Index loop
                        declare
                           Fields : constant Field_Vectors.Vector := Tokens (To_String (Parts (J)), ' ');
                           T : constant Table := Parse (Header & To_String (Cells.Columns (1)) & Tab &
                                Integer'Image (J - 1) & Tab & To_String (Parts (1)) & Tab & To_String (Fields (1)) & Tab & To_String (Fields (2)) & Tab & To_String (Fields (3)) & Tab & To_String (Fields (4)) & Tab & "32" & ASCII.LF);
                           begin
                           Check (T, T.Rows (1), Bad);
                        end;
                     end loop;
                  end;
                  Count := Count + 1;
               end loop;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Count >= 116, "ellipsoid fixture count");
      end Ellipsoids;
   end Replay_For;
   package Replay_64 is new Replay_For
     (Long_Float, Ty64, G64, A64, C64, 2.0 ** (-52));
   package Replay_32 is new Replay_For
     (Float, Ty32, G32, A32, C32, 2.0 ** (-23));

   procedure Test_Replay_64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_64.Replay ("tests/fixtures/values.tsv");
      Replay_64.Replay ("tests/data/quantile.tsv");
      Replay_64.Ellipsoids ("tests/data/ellipsoid.tsv");
   end Test_Replay_64;

   procedure Test_Replay_32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_32.Replay ("tests/fixtures/values_f32.tsv");
      Replay_32.Replay ("tests/data/quantile_f32.tsv");
      Replay_32.Ellipsoids ("tests/data/ellipsoid_f32.tsv");
   end Test_Replay_32;

   Unit : constant Ty64.Encounter := (1.0, 0.0, 1.0, 0.0, 1.0);

   --  Port of the doc example of src/alfano.rs.
   procedure Test_Shared_Example (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      E : constant Ty64.Encounter := (1.0, 0.0, 4.0, 0.0, 1.0);
      B : constant A64.Pair_Result := A64.Pc_Orientation_Bounds (E, 0.1);
      M : constant A64.Pc_Max_Result := A64.Pc_Max_Small_Radius (E, 0.1);
      J : constant A64.Pc_Max_Result := A64.Pc_Max_Major_Axis (E, 0.1);
      O : constant A64.Pc_Max_Result := A64.Pc_Max_Orientation_Scale (E, 0.1);
   begin
      Assert (B.Ok and then M.Ok and then J.Ok and then O.Ok, "all ok");
      Assert (B.Value (1) < B.Value (2), "lo < hi");
      Assert (M.Value.Pc >= B.Value (1), "max >= lo");
      Assert (abs (J.Value.K - 0.5) < 1.0e-15, "major axis k");
      Assert (O.Value.Pc >= B.Value (2), "orientation max >= hi");
   end Test_Shared_Example;

   --  Port of the dilution tests: each scale gives back the threshold.
   procedure Test_Dilution (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      D : constant A64.Pair_Result := A64.Pc_Dilution_Scales (Unit, 0.1, 0.001);
      Z : constant A64.Pair_Result := A64.Pc_Dilution_Scales (Unit, 0.1, 10.0);
   begin
      Assert (D.Ok and then D.Value (1) < D.Value (2), "lo < hi");
      for K of D.Value loop
         declare
            P : constant A64.Real_Result :=
              A64.Pc_Small_Radius_Scaled (Unit, 0.1, K);
         begin
            Assert (P.Ok and then abs (P.Value - 0.001) <= 1.0e-12 * 0.001,
                    "scale gives threshold");
         end;
      end loop;
      Assert (not Z.Ok and then Z.Err.Kind = No_Value, "above maximum");
   end Test_Dilution;

   --  Port of the input-order rules.
   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Zero : constant Ty64.Encounter := (0.0, 0.0, 1.0, 0.0, 1.0);
      A : constant A64.Real_Result :=
        A64.Pc_Small_Radius_Scaled (Unit, 0.1, 0.0);
      B : constant A64.Pair_Result := A64.Pc_Dilution_Scales (Unit, 0.1, 0.0);
      C : constant A64.Pc_Max_Result := A64.Pc_Max_Small_Radius (Zero, 0.1);
      D : constant A64.Pc_Max_Result := A64.Pc_Max_Major_Axis (Zero, 0.1);
   begin
      Assert (not A.Ok and then To_String (A.Err.Name) = "k", "k");
      Assert (not B.Ok and then To_String (B.Err.Name) = "threshold", "thr");
      Assert (not C.Ok and then C.Err.Kind = No_Value, "zero miss");
      Assert (not D.Ok and then D.Err.Kind = No_Value, "zero miss major");
   end Test_Errors;

   --  Port of the doc example of src/chan.rs: 1 - exp (-r^2 / 2).
   procedure Test_Chan_Zero_Miss (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      E : constant Ty64.Encounter := (0.0, 0.0, 1.0, 0.0, 1.0);
      P : constant C64.Real_Result := C64.Pc_Chan (E, 1.0);
      Want : constant Long_Float := 0.39346934028736658;
      Bad : constant C64.Real_Result := C64.Pc_Chan (E, 0.0);
   begin
      Assert (P.Ok and then abs (P.Value - Want) <= 128.0 * 2.0 ** (-52) * Want,
              "closed form");
      Assert (not Bad.Ok and then To_String (Bad.Err.Name) = "r", "radius");
   end Test_Chan_Zero_Miss;

   --  Chan with a miss lies between 0 and 1 and agrees with the small-radius
   --  value for a small radius.
   procedure Test_Chan_Small (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      P : constant C64.Real_Result := C64.Pc_Chan (Unit, 1.0e-3);
      Q : constant G64.Real_Result := G64.Pc_Small_Radius (Unit, 1.0e-3);
   begin
      Assert (P.Ok and then Q.Ok, "ok");
      Assert (abs (P.Value - Q.Value) <= 1.0e-6 * Q.Value, "small radius");
   end Test_Chan_Small;

   procedure Test_Normal (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Suppress (Validity_Check);  --  test infinite interval bounds
      pragma Unreferenced (T);
      A, B, C : N64.Real_Result;
      type Pair is array (1 .. 2) of Long_Float;
      type Pairs is array (Positive range <>) of Pair;
   begin
      for P of Pairs'[(0.5, 0.25), (-3.0, 0.125), (6.0, 0.5),
                      (0.0, 4.0), (20.0, 1.0)] loop
         A := N64.Normal_Centred (P (1), P (2));
         B := N64.Normal_Interval (P (1) - P (2), P (1) + P (2));
         C := N64.Normal_Interval (-P (1) - P (2), -P (1) + P (2));
         Assert (A.Ok and then B.Ok and then C.Ok, "masses exist");
         Assert (abs (A.Value - B.Value) <= 4.0 * 2.0 ** (-52) * B.Value,
                 "centred agrees");
         Assert (B.Value = C.Value, "mirror");
      end loop;
      for P of Pairs'[(0.5, 0.125), (0.625, 0.125)] loop
         A := N64.Normal_Centred (P (1), P (2));
         B := N64.Normal_Interval (P (1) - P (2), P (1));
         C := N64.Normal_Interval (P (1), P (1) + P (2));
         Assert (abs (B.Value + C.Value - A.Value) <=
                 16.0 * 2.0 ** (-52) * A.Value, "series join and additivity");
      end loop;
      for X in -2 .. 3 loop
         A := N64.Normal_Interval (To_Long ("-inf"), Long_Float (X));
         B := N64.Normal_Interval (Long_Float (X), To_Long ("inf"));
         Assert (abs (A.Value + B.Value - 1.0) <= 4.0 * 2.0 ** (-52),
                 "whole line mass");
      end loop;
      Assert (N64.Normal_Quantile (0.5).Value = 0.0, "midpoint");
      Assert (N64.Normal_Centred
        (Long_Float'Last, Long_Float'Model_Small / 8.0).Err.Kind = No_Value,
        "overflow is a value");
   end Test_Normal;
   procedure Test_Foster (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Suppress (Validity_Check);  --  test NaN before radius validation
      pragma Unreferenced (T);
      type Values is array (Positive range <>) of Long_Float;
      E : Ty64.Encounter := (0.0, 0.0, 1.0, 0.0, 1.0);
      P, Q : N64.Real_Result;
      Small : G64.Real_Result;
      Previous, Want : Long_Float;
   begin
      for S of Values'[0.25, 1.0, 4.0] loop
         E := (0.0, 0.0, S * S, 0.0, S * S);
         for R of Values'[0.1, 1.0, 3.0] loop
            P := F64.Pc_Foster (E, S * R);
            Want := 1.0 - Math.Exp (-R * R / 2.0);
            Assert (P.Ok and then abs (P.Value - Want) <= 1.0e-13 * Want,
                    "isotropic closed form");
         end loop;
      end loop;
      E := (0.0, 0.0, 2.0, 0.4, 1.5);
      for X of Values'[0.0, 1.0, 3.0] loop
         E.XM := X;
         E.ZM := (if X = 1.0 then -2.0 else 0.0);
         P := F64.Pc_Foster (E, 1.0e-3);
         Small := G64.Pc_Small_Radius (E, 1.0e-3);
         Assert (P.Ok and then Small.Ok and then
                 abs (P.Value - Small.Value) <= 1.0e-5 * Small.Value,
                 "density limit");
      end loop;
      E := (0.0, 0.0, 1.0, 0.0, 1.0);
      Previous := F64.Pc_Foster (E, 0.5).Value;
      for X of Values'[0.5, 1.0, 2.0] loop
         E.XM := X;
         P := F64.Pc_Foster (E, 0.5);
         Assert (P.Ok and then P.Value < Previous, "miss decreases Pc");
         Previous := P.Value;
      end loop;
      E.XM := 1.0;
      Previous := F64.Pc_Foster (E, 0.1).Value;
      for R of Values'[0.5, 1.0, 2.0] loop
         P := F64.Pc_Foster (E, R);
         Assert (P.Ok and then P.Value > Previous, "radius increases Pc");
         Previous := P.Value;
      end loop;
      Assert (To_String (F64.Pc_Foster (E, 0.0).Err.Name) = "r", "zero radius");
      E.XM := To_Long ("nan");
      Assert (To_String (F64.Pc_Foster (E, 0.0).Err.Name) = "xm", "input order");
      E := (1.0, 2.0, 1.0, 0.5, 1.0);
      P := F64.Pc_Foster (E, 1.5);
      Want := Math.Sqrt (0.5);
      E := (3.0 * Want, Want, 1.5, 0.0, 0.5);
      Q := F64.Pc_Foster (E, 1.5);
      Assert (P.Ok and then Q.Ok and then
              abs (P.Value - Q.Value) <= 1.0e-10 * Q.Value, "rotation");
   end Test_Foster;
   --  Port of principal_rules.
   procedure Test_Principal (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Half_Pi : constant Long_Float := 1.5707963267948966;
      P : constant G64.Principal_Result := G64.Principal_2D (1.0, 0.0, 2.0);
      Z : constant G32.Principal_Result := G32.Principal_2D (0.0, 0.0, 0.0);
      Q : constant G64.Principal_Result := G64.Principal_2D (1.0, 2.0, 1.0);
      N : constant G64.Principal_Result := G64.Principal_2D (-1.0, 0.0, 1.0);
   begin
      Assert (P.Ok and then P.Value.Angle = Half_Pi, "angle pi/2");
      Assert
        (Z.Ok and then Z.Value.Var_Major = 0.0 and then Z.Value.Var_Minor = 0.0
         and then Z.Value.Angle = 0.0, "zero matrix");
      Assert
        (not Q.Ok and then Q.Err.Kind = Invalid_Input
         and then To_String (Q.Err.Name) = "sxy", "not semidefinite");
      Assert
        (not N.Ok and then To_String (N.Err.Name) = "sxx", "negative sxx");
   end Test_Principal;

   --  Port of encounter_functions_check_their_inputs.
   procedure Test_Encounter (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E : Ty64.Encounter := (1.0, 0.0, 1.0, 1.0, 1.0);
      M : constant G64.Real_Result := G64.Mahalanobis_2D (E);
   begin
      Assert
        (not M.Ok and then To_String (M.Err.Name) = "sxz", "sxz determinant");
      E.SXZ := 0.0;
      declare
         R : constant G64.Real_Result := G64.Pc_Small_Radius (E, 0.0);
      begin
         Assert (not R.Ok and then To_String (R.Err.Name) = "r", "radius");
      end;
   end Test_Encounter;

   overriding procedure Register_Tests (T : in out Alfano_Chan_Case) is
   begin
      Register_Routine (T, Test_Normal'Access, "normal properties");
      Register_Routine (T, Test_Foster'Access, "Foster properties");
      Register_Routine (T, Test_Principal'Access, "principal rules");
      Register_Routine (T, Test_Encounter'Access, "encounter checks");
      Register_Routine (T, Test_Replay_64'Access, "replay f64");
      Register_Routine (T, Test_Replay_32'Access, "replay f32");
      Register_Routine (T, Test_Shared_Example'Access, "alfano shared example");
      Register_Routine (T, Test_Dilution'Access, "dilution scales");
      Register_Routine (T, Test_Errors'Access, "alfano errors");
      Register_Routine (T, Test_Chan_Zero_Miss'Access, "chan zero miss");
      Register_Routine (T, Test_Chan_Small'Access, "chan small radius");
   end Register_Tests;

   overriding function Name (T : Alfano_Chan_Case) return AUnit.Message_String
   is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Alfano and Chan");
   end Name;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Alfano_Chan_Case);
      return Result;
   end Suite;

end Test_Alfano_Chan;
