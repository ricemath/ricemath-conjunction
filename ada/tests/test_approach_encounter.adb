with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Conjunction.Approach;
with Ricemath_Conjunction.Encounter;

package body Test_Approach_Encounter is
   use AUnit.Assertions;
   use AUnit.Test_Cases.Registration;
   use Fixture_Reader;
   use Ricemath_Conjunction;
   generic
      type Real is digits <>;
   package Checks is
      procedure Replay (Path : String);
      procedure Properties;
   end Checks;
   package body Checks is
      pragma Suppress (Validity_Check); --  Exercise IEEE nonfinite inputs.
      package Ty is new Types (Real);
      package A is new Ricemath_Conjunction.Approach (Real, Ty);
      package E is new Ricemath_Conjunction.Encounter (Real, Ty, A);
      use type Ty.Vector3;
      use type Ty.Encounter;
      use type Fixture_Replay.Outcome;
      type Numbers is array (1 .. 24) of Real;
      function Evaluate (Fn, Var : String; N : Numbers) return A.Real_Result is
         S1 : constant Ty.State := (Ty.Vector3 (N (1 .. 3)), Ty.Vector3 (N (4 .. 6)));
         S2 : constant Ty.State := (Ty.Vector3 (N (7 .. 9)), Ty.Vector3 (N (10 .. 12)));
         C1 : constant Ty.Cov3 := (N (13), N (14), N (15), N (16), N (17), N (18));
         C2 : constant Ty.Cov3 := (N (19), N (20), N (21), N (22), N (23), N (24));
         P : A.Approach_Result;
         F : A.Frame_Result;
         Q : A.Encounter_Result;
         C : A.Cov_Result;
         S : A.State_Result;
         V : A.Vector_Result;
         Axis : Ty.Vector3;
         I : Positive;
      begin
         if Fn = "closest_approach" then
            P := A.Closest_Approach (S1, S2);
            return (if not P.Ok then (False, P.Err) else
              (True, (if Var = "t" then P.Value.T elsif Var = "miss" then P.Value.Miss else P.Value.Speed)));
         elsif Fn in "encounter_plane" | "encounter_plane_rtn" then
            Q := (if Fn = "encounter_plane" then E.Encounter_Plane (S1, S2, C1, C2)
                  else A.Encounter_Plane_Rtn (S1, S2, C1, C2));
            return (if not Q.Ok then (False, Q.Err) else (True,
              (if Var = "xm" then Q.Value.XM elsif Var = "zm" then Q.Value.ZM
               elsif Var = "sxx" then Q.Value.SXX elsif Var = "sxz" then Q.Value.SXZ else Q.Value.SZZ)));
         elsif Fn in "cov_rtn_to_inertial" | "cov_inertial_to_rtn" then
            C := (if Fn = "cov_rtn_to_inertial" then A.Cov_Rtn_To_Inertial (S1, (N (7), N (8), N (9), N (10), N (11), N (12)))
                  else A.Cov_Inertial_To_Rtn (S1, (N (7), N (8), N (9), N (10), N (11), N (12))));
            return (if not C.Ok then (False, C.Err) else (True,
              (if Var = "xx" then C.Value.XX elsif Var = "xy" then C.Value.XY
               elsif Var = "xz" then C.Value.XZ elsif Var = "yy" then C.Value.YY
               elsif Var = "yz" then C.Value.YZ else C.Value.ZZ)));
         elsif Fn = "relative_state_rtn" then
            S := A.Relative_State_Rtn (S1, S2);
            if not S.Ok then return (False, S.Err); end if;
            Axis := (if Var (Var'First) = 'r' then S.Value.R else S.Value.V);
         elsif Fn = "miss_vector_rtn" then
            V := A.Miss_Vector_Rtn (S1, S2);
            if not V.Ok then return (False, V.Err); end if;
            Axis := V.Value;
         else
            F := (if Fn = "rtn_frame" then A.Rtn_Frame (S1) else A.Encounter_Frame (S1, S2));
            if not F.Ok then return (False, F.Err); end if;
            Axis := (if Var (Var'First) = 'x' then F.Value.X
                     elsif Var (Var'First) = 'y' then F.Value.Y else F.Value.Z);
         end if;
         I := (if Var (Var'Last) = 'x' then 1 elsif Var (Var'Last) = 'y' then 2 else 3);
         return (True, Axis (I));
      end Evaluate;
      procedure Replay (Path : String) is
         Tab : constant Table := Read (Path);
         N : Numbers;
         First, Count : Natural;
         P : A.Real_Result;
         Seen, Errors : Natural := 0;
      begin
         for R of Tab.Rows loop
            declare
               function Col (Key : String) return String is (Field (R, Column (Tab, Key)));
               function Num (Key : String) return Long_Float is (To_Long (Col (Key)));
               Fn : constant String := Col ("function");
               Args : constant String := Col ("args");
            begin
               if Fn in "closest_approach" | "encounter_frame" | "encounter_plane" |
                 "rtn_frame" | "cov_rtn_to_inertial" | "cov_inertial_to_rtn" |
                 "encounter_plane_rtn" | "relative_state_rtn" | "miss_vector_rtn"
               then
                  N := [others => 0.0]; First := Args'First; Count := 0;
                  for I in Args'First .. Args'Last + 1 loop
                     if I > Args'Last or else Args (I) = ' ' then
                        Count := Count + 1;
                        N (Count) := Real (To_Long (Args (First .. I - 1)));
                        First := I + 1;
                     end if;
                  end loop;
                  P := Evaluate (Fn, Col ("variant"), N);
                  if Is_Absent (Col ("error")) then
                     Assert (P.Ok, Fn & " unexpected error" & R.Line'Image);
                     Assert (Fixture_Replay.Route_O (Long_Float (P.Value), Num ("o"), Num ("k"),
                       Long_Float (Real'Model_Epsilon), Num ("scale")) = Fixture_Replay.Pass,
                       Fn & " route O" & R.Line'Image);
                     if not Is_Absent (Col ("x")) then
                        Assert (Fixture_Replay.Route_X (Long_Float (P.Value), Num ("x"), Num ("o"),
                          Num ("k"), Long_Float (Real'Model_Epsilon), Num ("scale")), Fn & " route X" & R.Line'Image);
                     end if;
                  else
                     Assert (not P.Ok, Fn & " expected error" & R.Line'Image);
                     Assert ((if P.Err.Kind = Invalid_Input then "InvalidInput:" & To_String (P.Err.Name)
                       else "NoValue") = Col ("error"), Fn & " wrong error" & R.Line'Image);
                     Errors := Errors + 1;
                  end if;
                  Seen := Seen + 1;
               end if;
            end;
         end loop;
         Assert (Seen > 100 and then Errors > 0, "geometry fixture coverage");
      end Replay;
      procedure Properties is
         S1 : constant Ty.State := ([7000.0, 12.0, 3.0], [1.0, 7.0, 1.0]);
         S2 : Ty.State := ([7001.0, 2.0, 5.0], [-1.0, 6.0, 0.5]);
         C : constant Ty.Cov3 := (4.0, 0.5, 0.0, 2.0, 0.5, 1.0);
         Q, Expected : A.Encounter_Result;
         M : A.Vector_Result;
         P : A.Approach_Result;
         R : A.State_Result;
      begin
         for I in 1 .. 40 loop
            S2.R (2) := Real (I);
            Q := A.Encounter_Plane_Rtn (S1, S2, C, C);
            Expected := E.Encounter_Plane (S1, S2, A.Cov_Rtn_To_Inertial (S1, C).Value,
                                          A.Cov_Rtn_To_Inertial (S2, C).Value);
            Assert (Q.Ok and then Expected.Ok and then Q.Value = Expected.Value, "RTN composition");
            M := A.Miss_Vector_Rtn (S1, S2); P := A.Closest_Approach (S1, S2);
            Assert (M.Ok and then P.Ok and then abs (A.Norm (M.Value) - P.Value.Miss) <=
              64.0 * Real'Model_Epsilon * (1.0 + P.Value.Miss), "miss norm");
         end loop;
         R := A.Relative_State_Rtn (S1, S1);
         Assert (R.Ok and then R.Value.R = [0.0, 0.0, 0.0] and then R.Value.V = [0.0, 0.0, 0.0], "equal states");
      end Properties;
   end Checks;
   package C64 is new Checks (Long_Float);
   package C32 is new Checks (Float);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      C64.Replay ("tests/fixtures/values.tsv"); C32.Replay ("tests/fixtures/values_f32.tsv");
      C64.Replay ("tests/data/rtn.tsv"); C32.Replay ("tests/data/rtn_f32.tsv");
      C64.Replay ("tests/data/encounter_rtn.tsv"); C32.Replay ("tests/data/encounter_rtn_f32.tsv");
      C64.Properties; C32.Properties;
   end Run;
   overriding procedure Register_Tests (T : in out Geometry_Case) is
   begin
      Register_Routine (T, Run'Access, "approach and encounter O X P, f64 and f32");
   end Register_Tests;
   overriding function Name (T : Geometry_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("approach and encounter");
   end Name;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (new Geometry_Case); return S;
   end Suite;
end Test_Approach_Encounter;
