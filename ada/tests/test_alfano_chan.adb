with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Conjunction.Alfano;
with Ricemath_Conjunction.Chan;
with Ricemath_Conjunction.Gauss2;
with Ricemath_Conjunction.Normal;
with Ricemath_Conjunction.Foster;
with Fixture_Replay;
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
   package F64 is new Ricemath_Conjunction.Foster (Long_Float, Ty64, G64, N64);

   type Numbers is array (1 .. 6) of Long_Float;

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
   procedure Replay (Path : String);

   procedure Replay (Path : String) is
      package Nrm is new Ricemath_Conjunction.Normal (Real);
      package F is new Ricemath_Conjunction.Foster (Real, Ty, G, Nrm);
      --  The fixtures include IEEE NaN and infinity for input errors.
      pragma Suppress (Validity_Check);
      Tab : constant Table := Read (Path);
      Seen, Errors : Natural := 0;
   begin
      for R of Tab.Rows loop
         declare
            function Col (Name : String) return String is
              (Field (R, Column (Tab, Name)));
            function Num (Name : String) return Long_Float is
              (To_Long (Col (Name)));
            Fn : constant String := Col ("function");
            Var : constant String := Col ("variant");
            N : Numbers;
            Count : Natural;
            Got : Long_Float := 0.0;
            Err : Unbounded_String := Null_Unbounded_String;
         begin
            if Fn in "pc_chan" | "pc_max_small_radius" | "pc_foster"
              | "principal_2d" | "mahalanobis_2d" | "pc_small_radius"
              | "normal_interval" | "normal_centred" | "normal_upper_tail"
              | "normal_quantile" | "normal_upper_quantile"
            then
               Seen := Seen + 1;
               Split (Col ("args"), N, Count);
               declare
                  E : constant Ty.Encounter :=
                    (XM => Real (N (1)), ZM => Real (N (2)),
                     SXX => Real (N (3)), SXZ => Real (N (4)),
                     SZZ => Real (N (5)));
               begin
                  if Fn = "principal_2d" then
                     declare
                        P : constant G.Principal_Result :=
                          G.Principal_2D (Real (N (1)), Real (N (2)), Real (N (3)));
                     begin
                        if P.Ok then
                           Got := Long_Float
                             (if Var = "var_major" then P.Value.Var_Major
                              elsif Var = "var_minor" then P.Value.Var_Minor
                              else P.Value.Angle);
                        else
                           Err := Err_Text (P.Err);
                        end if;
                     end;
                  elsif Fn /= "pc_max_small_radius" then
                     declare
                        function Evaluate return Nrm.Real_Result is
                           P : G.Real_Result;
                           Q : C.Real_Result;
                        begin
                           if Fn = "pc_chan" then
                              Q := C.Pc_Chan (E, Real (N (6)));
                              return (if Q.Ok then (True, Q.Value) else (False, Q.Err));
                           elsif Fn in "mahalanobis_2d" | "pc_small_radius" then
                              P := (if Fn = "mahalanobis_2d" then G.Mahalanobis_2D (E)
                                    else G.Pc_Small_Radius (E, Real (N (6))));
                              return (if P.Ok then (True, P.Value) else (False, P.Err));
                           elsif Fn = "pc_foster" then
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
                        P : constant Nrm.Real_Result := Evaluate;
                     begin
                        if P.Ok then
                           Got := Long_Float (P.Value);
                           if Fn = "pc_foster" then
                              Assert (Got >= 0.0 and then Got <= 1.0, "Pc bounds");
                           elsif Fn in "normal_quantile" | "normal_upper_quantile" then
                              declare
                                 Q : constant Nrm.Real_Result :=
                                   (if Fn = "normal_quantile" then
                                    Nrm.Normal_Interval (Real (To_Long ("-inf")), P.Value)
                                    else Nrm.Normal_Upper_Tail (P.Value));
                              begin
                                 Assert (Q.Ok and then abs (Long_Float (Q.Value) - N (1))
                                   <= 64.0 * Eps * (N (1) + abs Got *
                                     Math.Exp (-Got * Got / 2.0) /
                                     Math.Sqrt (2.0 * Ada.Numerics.Pi)), "round trip");
                              end;
                           end if;
                        else
                           Err := Err_Text (P.Err);
                        end if;
                     end;
                  else
                     declare
                        P : constant A.Pc_Max_Result :=
                          A.Pc_Max_Small_Radius (E, Real (N (6)));
                     begin
                        if P.Ok then
                           Got := Long_Float
                             (if Var = "k" then P.Value.K else P.Value.Pc);
                        else
                           Err := Err_Text (P.Err);
                        end if;
                     end;
                  end if;
               end;
               if Is_Absent (Col ("error")) then
                  Assert (Err = Null_Unbounded_String,
                          "line" & R.Line'Image & " error " & To_String (Err));
                  Assert (Within (Got, Num ("o"), Num ("k"), Eps, Num ("scale")),
                          "route O line" & R.Line'Image & " " & Fn & " " & Var);
                  if not Is_Absent (Col ("x")) then
                     Assert (Fixture_Replay.Route_X
                       (Got, Num ("x"),
                        Num ("o"), Num ("k"),
                        Eps, Num ("scale")), "route X" & R.Line'Image);
                  end if;
               else
                  Errors := Errors + 1;
                  Assert (To_String (Err) = Col ("error"),
                          "line" & R.Line'Image & " want "
                          & Col ("error") & " got " & To_String (Err));
               end if;
            end if;
         end;
      end loop;
      if Path = "tests/fixtures/values.tsv" then
         Assert (Seen = 316 and then Errors = 133, "f64 rows");
      elsif Path = "tests/fixtures/values_f32.tsv" then
         Assert (Seen = 309 and then Errors = 133, "f32 rows");
      else
         Assert (Seen = (if Real'Digits = Float'Digits then 106 else 112)
                 and then Errors = 15, "quantile rows");
      end if;
   end Replay;

   procedure Replay_64 is new Replay
     (Long_Float, Ty64, G64, A64, C64, 2.0 ** (-52));
   procedure Replay_32 is new Replay
     (Float, Ty32, G32, A32, C32, 2.0 ** (-23));

   procedure Test_Replay_64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_64 ("tests/fixtures/values.tsv");
      Replay_64 ("tests/data/quantile.tsv");
   end Test_Replay_64;

   procedure Test_Replay_32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_32 ("tests/fixtures/values_f32.tsv");
      Replay_32 ("tests/data/quantile_f32.tsv");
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
