with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Conjunction.Gauss2;

package body Test_Gauss2 is

   use AUnit.Assertions;
   use AUnit.Test_Cases.Registration;
   use Ada.Strings.Unbounded;
   use Fixture_Reader;
   use Ricemath_Conjunction;

   package Ty64 is new Ricemath_Conjunction.Types (Long_Float);
   package G64 is new Ricemath_Conjunction.Gauss2 (Long_Float, Ty64);
   package Ty32 is new Ricemath_Conjunction.Types (Float);
   package G32 is new Ricemath_Conjunction.Gauss2 (Float, Ty32);

   --  Splits the args field into numbers.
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

   --  One replay for one float type. Got is the result of the row as a
   --  Long_Float, or Failed with the error text "Kind:name".
   generic
      type Real is digits <>;
      with package Ty is new Ricemath_Conjunction.Types (Real);
      with package G is new Ricemath_Conjunction.Gauss2 (Real, Ty);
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
            A : Numbers;
            Count : Natural;
            Got : Long_Float := 0.0;
            Err : Unbounded_String := Null_Unbounded_String;
         begin
            if Fn in "principal_2d" | "mahalanobis_2d" | "pc_small_radius"
            then
               Seen := Seen + 1;
               Split (Field (R, C_Args), A, Count);
               if Fn = "principal_2d" then
                  declare
                     P : constant G.Principal_Result :=
                       G.Principal_2D
                         (Real (A (1)), Real (A (2)), Real (A (3)));
                  begin
                     if P.Ok then
                        Got :=
                          Long_Float
                            (if Var = "var_major" then P.Value.Var_Major
                             elsif Var = "var_minor" then P.Value.Var_Minor
                             else P.Value.Angle);
                     else
                        Err := To_Unbounded_String
                          ((if P.Err.Kind = Invalid_Input
                            then "InvalidInput:" & To_String (P.Err.Name)
                            else "NoValue"));
                     end if;
                  end;
               else
                  declare
                     E : constant Ty.Encounter :=
                       (XM => Real (A (1)), ZM => Real (A (2)),
                        SXX => Real (A (3)), SXZ => Real (A (4)),
                        SZZ => Real (A (5)));
                     P : constant G.Real_Result :=
                       (if Fn = "mahalanobis_2d" then G.Mahalanobis_2D (E)
                        else G.Pc_Small_Radius (E, Real (A (6))));
                  begin
                     if P.Ok then
                        Got := Long_Float (P.Value);
                     else
                        Err := To_Unbounded_String
                          ((if P.Err.Kind = Invalid_Input
                            then "InvalidInput:" & To_String (P.Err.Name)
                            else "NoValue"));
                     end if;
                  end;
               end if;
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
     (Long_Float, Ty64, G64, 2.0 ** (-52), "tests/fixtures/values.tsv");
   procedure Replay_32 is new Replay
     (Float, Ty32, G32, 2.0 ** (-23), "tests/fixtures/values_f32.tsv");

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

   overriding procedure Register_Tests (T : in out Gauss2_Case) is
   begin
      Register_Routine (T, Test_Replay_64'Access, "replay f64");
      Register_Routine (T, Test_Replay_32'Access, "replay f32");
      Register_Routine (T, Test_Principal'Access, "principal rules");
      Register_Routine (T, Test_Encounter'Access, "encounter checks");
   end Register_Tests;

   overriding function Name (T : Gauss2_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Gauss2");
   end Name;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Gauss2_Case);
      return Result;
   end Suite;

end Test_Gauss2;
