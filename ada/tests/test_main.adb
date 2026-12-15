with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with Test_Errors;
with Test_Fixture;
with Test_Float_Ops;

--  Runs the suites. Exit status 1 when a test fails.
procedure Test_Main is
   function All_Tests return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Test_Errors.Suite);
      Result.Add_Test (Test_Fixture.Suite);
      Result.Add_Test (Test_Float_Ops.Suite);
      return Result;
   end All_Tests;
   procedure Runner is new AUnit.Run.Test_Runner (All_Tests);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Runner (Reporter);
end Test_Main;
