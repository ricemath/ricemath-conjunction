with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with Ada.Command_Line;
with Test_Alfano_Chan;
with Test_Approach_Encounter;
with Test_Distance3;
with Test_Docs;
with Test_Errors;
with Test_Fixture;
with Test_Float_Ops;
with Test_Geometry_Measured;
with Test_Monte_Carlo;
with Test_Uncertain;

--  Runs the suites. Exit status 1 when a test fails.
procedure Test_Main is
   function All_Tests return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Test_Alfano_Chan.Suite);
      Result.Add_Test (Test_Approach_Encounter.Suite);
      Result.Add_Test (Test_Distance3.Suite);
      Result.Add_Test (Test_Docs.Suite);
      Result.Add_Test (Test_Errors.Suite);
      Result.Add_Test (Test_Fixture.Suite);
      Result.Add_Test (Test_Float_Ops.Suite);
      Result.Add_Test (Test_Geometry_Measured.Suite);
      Result.Add_Test (Test_Monte_Carlo.Suite);
      Result.Add_Test (Test_Uncertain.Suite);
      return Result;
   end All_Tests;
   function Runner is new AUnit.Run.Test_Runner_With_Status (All_Tests);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Runner (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Main;
