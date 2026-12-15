with AUnit.Reporter.Text;
with AUnit.Run;
with Test_Errors;

--  Runs the suite. Exit status 1 when a test fails.
procedure Test_Main is
   procedure Runner is new AUnit.Run.Test_Runner (Test_Errors.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Runner (Reporter);
end Test_Main;
