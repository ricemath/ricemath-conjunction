with Ada.Exceptions;
with AUnit.Assertions;
with Fixture_Reader;

package body Test_Fixture is

   use AUnit.Assertions;
   use Fixture_Reader;

   --  The data rows of the files, as the Go reader counts them
   --  (go/internal/fixture): all lines but comments and the column line.
   Rows_F64 : constant := 757;
   Rows_F32 : constant := 743;

   procedure Test_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A : constant Table := Read ("tests/fixtures/values.tsv");
      B : constant Table := Read ("tests/fixtures/values_f32.tsv");
   begin
      Assert (Natural (A.Rows.Length) = Rows_F64, "rows of values.tsv");
      Assert (Natural (B.Rows.Length) = Rows_F32, "rows of values_f32.tsv");
      Assert (Column (A, "function") = 1, "column function");
      Assert (Column (A, "nothing") = 0, "absent column");
   end Test_Counts;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab  : constant Character := Character'Val (9);
      Bad  : constant String :=
        "# comment" & ASCII.LF & "a" & Tab & "b" & ASCII.LF
        & "1" & Tab & "2" & ASCII.LF & "3" & ASCII.LF;
   begin
      declare
         Unused : constant Table := Parse (Bad);
      begin
         null;
      end;
      Assert (False, "a bad row raises an error");
   exception
      when E : Fixture_Error =>
         Assert
           (Ada.Exceptions.Exception_Message (E)
            = "fixture line 4: got 1 fields, want 2",
            "the error names the line");
   end Test_Bad_Row;

   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  NaN and infinity are intentional inputs to this test.
      pragma Suppress (Validity_Check);
   begin
      Assert (To_Long ("inf") > Long_Float'Last, "inf");
      Assert (To_Long ("-inf") < -Long_Float'Last, "-inf");
      Assert (To_Long ("nan") /= To_Long ("nan"), "nan");
      Assert (Is_Absent ("-") and then Is_Absent (""), "absent");
      Assert (Within (1.0, 1.0, 0.0, 0.0, 0.0), "equal passes");
      Assert (not Within (1.0, 2.0, 1.0, 0.1, 1.0), "outside fails");
      Assert (Within (1.0, 1.05, 1.0, 0.1, 1.0), "inside passes");
   end Test_Numbers;

   overriding procedure Register_Tests (T : in out Fixture_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Counts'Access, "row counts equal Go");
      Register_Routine (T, Test_Bad_Row'Access, "bad row names the line");
      Register_Routine (T, Test_Numbers'Access, "numbers and tolerance");
   end Register_Tests;

   overriding function Name (T : Fixture_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fixture reader");
   end Name;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Fixture_Case);
      return Result;
   end Suite;

end Test_Fixture;
