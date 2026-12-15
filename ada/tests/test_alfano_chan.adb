with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Conjunction.Alfano;
with Ricemath_Conjunction.Chan;
with Ricemath_Conjunction.Gauss2;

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
      Path : String;
   procedure Replay;

   procedure Replay is
      --  The fixtures include IEEE NaN and infinity for input errors.
      pragma Suppress (Validity_Check);
      Tab : constant Table := Read (Path);
      C_Fn : constant Natural := Column (Tab, "function");
      C_Var : constant Natural := Column (Tab, "variant");
      C_Args : constant Natural := Column (Tab, "args");
      C_Err : constant Natural := Column (Tab, "error");
      C_O : constant Natural := Column (Tab, "o");
      C_Sc : constant Natural := Column (Tab, "scale");
      C_K : constant Natural := Column (Tab, "k");
      Seen : Natural := 0;
   begin
      for R of Tab.Rows loop
         declare
            Fn : constant String := Field (R, C_Fn);
            Var : constant String := Field (R, C_Var);
            N : Numbers;
            Count : Natural;
            Got : Long_Float := 0.0;
            Err : Unbounded_String := Null_Unbounded_String;
         begin
            if Fn in "pc_chan" | "pc_max_small_radius" then
               Seen := Seen + 1;
               Split (Field (R, C_Args), N, Count);
               declare
                  E : constant Ty.Encounter :=
                    (XM => Real (N (1)), ZM => Real (N (2)),
                     SXX => Real (N (3)), SXZ => Real (N (4)),
                     SZZ => Real (N (5)));
               begin
                  if Fn = "pc_chan" then
                     declare
                        P : constant C.Real_Result :=
                          C.Pc_Chan (E, Real (N (6)));
                     begin
                        if P.Ok then
                           Got := Long_Float (P.Value);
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
               if Is_Absent (Field (R, C_Err)) then
                  Assert (Err = Null_Unbounded_String,
                          "line" & R.Line'Image & " error " & To_String (Err));
                  Assert
                    (Within
                       (Got, To_Long (Field (R, C_O)),
                        To_Long (Field (R, C_K)), Eps,
                        To_Long (Field (R, C_Sc))),
                     "line" & R.Line'Image & " " & Fn & " " & Var
                     & " got" & Got'Image);
               else
                  Assert (To_String (Err) = Field (R, C_Err),
                          "line" & R.Line'Image & " want "
                          & Field (R, C_Err) & " got " & To_String (Err));
               end if;
            end if;
         end;
      end loop;
      Assert (Seen > 0, "rows replayed");
   end Replay;

   procedure Replay_64 is new Replay
     (Long_Float, Ty64, G64, A64, C64, 2.0 ** (-52), "tests/fixtures/values.tsv");
   procedure Replay_32 is new Replay
     (Float, Ty32, G32, A32, C32, 2.0 ** (-23), "tests/fixtures/values_f32.tsv");

   procedure Test_Replay_64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_64;
   end Test_Replay_64;

   procedure Test_Replay_32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_32;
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

   overriding procedure Register_Tests (T : in out Alfano_Chan_Case) is
   begin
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
