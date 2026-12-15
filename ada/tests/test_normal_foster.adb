with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Conjunction.Normal;
with Ricemath_Conjunction.Foster;
with Fixture_Replay;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Conjunction.Gauss2;
package body Test_Normal_Foster is
   use AUnit.Assertions;
   use AUnit.Test_Cases.Registration;
   use Ada.Strings.Unbounded;
   use Fixture_Reader;
   use Ricemath_Conjunction;
   package Ty64 is new Ricemath_Conjunction.Types (Long_Float);
   package G64 is new Ricemath_Conjunction.Gauss2 (Long_Float, Ty64);
   package N64 is new Ricemath_Conjunction.Normal (Long_Float);
   package F64 is new Ricemath_Conjunction.Foster (Long_Float, Ty64, G64, N64);
   package Ty32 is new Ricemath_Conjunction.Types (Float);
   package G32 is new Ricemath_Conjunction.Gauss2 (Float, Ty32);
   package N32 is new Ricemath_Conjunction.Normal (Float);
   package F32 is new Ricemath_Conjunction.Foster (Float, Ty32, G32, N32);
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
      with package Nrm is new Ricemath_Conjunction.Normal (Real);
      with package F is new Ricemath_Conjunction.Foster (Real, Ty, G, Nrm);
      Eps : Long_Float;
      Path : String;
   package Harness is
      procedure Run;
   end Harness;
   package body Harness is
      function Evaluate (Fn : String; N : Numbers) return Nrm.Real_Result is
         pragma Suppress (Validity_Check);  --  replay IEEE nonfinite inputs
      begin
                  if Fn = "pc_foster" then
                     declare
                        E : constant Ty.Encounter :=
                          (Real (N (1)), Real (N (2)), Real (N (3)),
                           Real (N (4)), Real (N (5)));
                     begin
                        return F.Pc_Foster (E, Real (N (6)));
                     end;
                  elsif Fn = "normal_interval" then
                     return Nrm.Normal_Interval (Real (N (1)), Real (N (2)));
                  elsif Fn = "normal_centred" then
                     return Nrm.Normal_Centred (Real (N (1)), Real (N (2)));
                  elsif Fn = "normal_upper_tail" then
                     return Nrm.Normal_Upper_Tail (Real (N (1)));
                  elsif Fn = "normal_upper_quantile" then
                     return Nrm.Normal_Upper_Quantile (Real (N (1)));
                  else
                     return Nrm.Normal_Quantile (Real (N (1)));
                  end if;
      end Evaluate;
      procedure Check_Property
        (Name : String; Args : Numbers; P : Nrm.Real_Result)
      is
         pragma Suppress (Validity_Check);  --  inverse uses an infinite bound
         Fn : constant String := Name;
         N : constant Numbers := Args;
         Got : constant Long_Float := Long_Float (P.Value);
      begin
                     if Fn = "pc_foster" then
                        Assert (Got >= 0.0 and then Got <= 1.0, "Pc bounds");
                     elsif Fn in "normal_quantile" | "normal_upper_quantile" then
                        declare
                           Q : constant Nrm.Real_Result :=
                             (if Fn = "normal_quantile" then
                              Nrm.Normal_Interval (Real (To_Long ("-inf")), P.Value)
                              else Nrm.Normal_Upper_Tail (P.Value));
                           Density : constant Long_Float :=
                             Ada.Numerics.Long_Elementary_Functions.Exp
                               (-Got * Got / 2.0) /
                             Ada.Numerics.Long_Elementary_Functions.Sqrt
                               (2.0 * Ada.Numerics.Pi);
                        begin
                           Assert (Q.Ok and then abs (Long_Float (Q.Value) - N (1))
                             <= 64.0 * Eps * (N (1) + abs Got * Density),
                             "quantile round trip");
                        end;
                     end if;
      end Check_Property;
      procedure Run is
         pragma Suppress (Validity_Check);  --  replay IEEE nonfinite inputs
         Tab : constant Table := Read (Path);
         Seen, Errors : Natural := 0;
         Got : Long_Float;
      begin
         for R of Tab.Rows loop
            declare
               Fn : constant String := Field (R, Column (Tab, "function"));
               N : Numbers;
               Count : Natural;
               P : Nrm.Real_Result;
            begin
               if Fn in "pc_foster" | "normal_interval" | "normal_centred"
                 | "normal_upper_tail" | "normal_upper_quantile" | "normal_quantile"
               then
                  Seen := Seen + 1;
                  Split (Field (R, Column (Tab, "args")), N, Count);
                  Assert (Count = (if Fn = "pc_foster" then 6
                          elsif Fn in "normal_interval" | "normal_centred"
                          then 2 else 1), "argument count");
                  P := Evaluate (Fn, N);
                  if Is_Absent (Field (R, Column (Tab, "error"))) then
                     Assert (P.Ok, "line" & R.Line'Image & " " & Fn);
                     Got := Long_Float (P.Value);
                     Assert (Within (Got,
                       To_Long (Field (R, Column (Tab, "o"))),
                       To_Long (Field (R, Column (Tab, "k"))), Eps,
                       To_Long (Field (R, Column (Tab, "scale")))),
                       "route O line" & R.Line'Image & " got" & Got'Image);
                     if not Is_Absent (Field (R, Column (Tab, "x"))) then
                        Assert (Fixture_Replay.Route_X (Got,
                          To_Long (Field (R, Column (Tab, "x"))),
                          To_Long (Field (R, Column (Tab, "o"))),
                          To_Long (Field (R, Column (Tab, "k"))), Eps,
                          To_Long (Field (R, Column (Tab, "scale")))),
                          "route X line" & R.Line'Image);
                     end if;
                     Check_Property (Fn, N, P);
                  else
                     Errors := Errors + 1;
                     Assert (not P.Ok and then To_String (Err_Text (P.Err)) =
                       Field (R, Column (Tab, "error")),
                       "error line" & R.Line'Image);
                  end if;
               end if;
            end;
         end loop;
         if Path = "tests/fixtures/values.tsv" then
            Assert (Seen = 84 and then Errors = 33, "f64 row counts");
         elsif Path = "tests/fixtures/values_f32.tsv" then
            Assert (Seen = 81 and then Errors = 33, "f32 row counts");
         else
            Assert (Seen = (if Real'Digits = Float'Digits then 106 else 112)
                    and then Errors = 15, "quantile rows");
         end if;
      end Run;
   end Harness;
   package Replay_64 is new Harness
     (Long_Float, Ty64, G64, N64, F64, 2.0 ** (-52), "tests/fixtures/values.tsv");
   package Replay_32 is new Harness
     (Float, Ty32, G32, N32, F32, 2.0 ** (-23), "tests/fixtures/values_f32.tsv");
   package Quantile_64 is new Harness
     (Long_Float, Ty64, G64, N64, F64, 2.0 ** (-52), "tests/data/quantile.tsv");
   package Quantile_32 is new Harness
     (Float, Ty32, G32, N32, F32, 2.0 ** (-23), "tests/data/quantile_f32.tsv");
   procedure Test_Replay_64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_64.Run;
      Quantile_64.Run;
   end Test_Replay_64;
   procedure Test_Replay_32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_32.Run;
      Quantile_32.Run;
   end Test_Replay_32;
   --  Given exact bounds, centred masses agree, mirror and add.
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
   end Test_Normal;
   --  Given isotropic disks, compare the closed form and monotonic limits.
   procedure Test_Foster (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Math renames Ada.Numerics.Long_Elementary_Functions;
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
   overriding procedure Register_Tests (T : in out Normal_Foster_Case) is
   begin
      Register_Routine (T, Test_Replay_64'Access, "replay f64");
      Register_Routine (T, Test_Replay_32'Access, "replay f32");
      Register_Routine (T, Test_Normal'Access, "normal properties");
      Register_Routine (T, Test_Foster'Access, "Foster properties");
   end Register_Tests;
   overriding function Name (T : Normal_Foster_Case) return AUnit.Message_String
   is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Normal and Foster");
   end Name;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Normal_Foster_Case);
      return Result;
   end Suite;
end Test_Normal_Foster;
