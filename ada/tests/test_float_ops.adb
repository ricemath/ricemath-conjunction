with AUnit.Assertions;
with Fixture_Replay;
with Ricemath_Conjunction.Float_Ops;

package body Test_Float_Ops is

   use AUnit.Assertions;
   use AUnit.Test_Cases.Registration;

   package Ops64 is new Ricemath_Conjunction.Float_Ops (Long_Float);
   package Ops32 is new Ricemath_Conjunction.Float_Ops (Float);

   procedure Test_Exact (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  This test deliberately checks IEEE NaN.
      pragma Suppress (Validity_Check);
   begin
      Assert (Ops64.Round (2.5) = 3.0, "round 2.5");
      Assert (Ops64.Round (-2.5) = -3.0, "round -2.5");
      Assert (Ops64.Round (0.49999999999999994) = 0.0, "round below half");
      Assert (Ops32.Round (-0.5) = -1.0, "round f32");
      Assert (Ops64.Copysign (3.0, -0.0) = -3.0, "copysign");
      Assert (Ops64.Fabs (-4.0) = 4.0, "fabs");
      Assert (Ops64.Sqrt (2.0) = 1.4142135623730951, "sqrt 2 bits");
      Assert (Ops32.Sqrt (4.0) = 2.0, "sqrt f32");
      declare
         N : constant Long_Float := Ops64.Sqrt (-1.0);
      begin
         Assert (N /= N, "sqrt of a negative is NaN");
      end;
   end Test_Exact;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Replay;
   begin
      Assert (Route_O (1.0, 1.0, 0.0, 0.0, 0.0) = Pass, "equal");
      Assert (Route_O (1.0, 1.1, 1.0, 0.01, 1.0) = Fail_Route_O, "outside");
      Assert (Route_O (1.0, 1.005, 1.0, 0.01, 1.0) = Pass, "inside");
      Assert (Route_X (1.0, 1.0, 5.0, 0.0, 0.0, 0.0), "x equal");
      Assert (not Route_X (1.0, 2.0, 2.0, 0.0, 0.0, 0.0), "x outside");
   end Test_Replay;

   overriding procedure Register_Tests (T : in out Ops_Case) is
   begin
      Register_Routine (T, Test_Exact'Access, "exact float helpers");
      Register_Routine (T, Test_Replay'Access, "replay rules");
   end Register_Tests;

   overriding function Name (T : Ops_Case) return AUnit.Message_String
   is (AUnit.Format ("Float_Ops"));

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Ops_Case);
      return Result;
   end Suite;

end Test_Float_Ops;
