with Ada.Command_Line;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Conjunction;

--  Runs the suite. Exit status 1 when a test fails.
procedure Test_Main is

   use AUnit.Assertions;
   use Ricemath_Conjunction;

   package Types_Float is new Ricemath_Conjunction.Types (Float);
   package Types_Long is new Ricemath_Conjunction.Types (Long_Float);

   type Error_Case is new AUnit.Test_Cases.Test_Case with null record;

   --  The gate passes the version of Cargo.toml as the first argument.
   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      if Ada.Command_Line.Argument_Count >= 1 then
         Assert
           (Version = Ada.Command_Line.Argument (1),
            "Version differs from Cargo.toml");
      end if;
      Assert (Version'Length > 0, "Version is empty");
   end Test_Version;

   --  The texts are the Display texts of src/error.rs.
   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Error_Text (Invalid ("r", "must be finite"))
         = "invalid input r: must be finite",
         "invalid input text");
      Assert
        (Error_Text (No_Value_Error ("closing speed is 0"))
         = "no value: closing speed is 0",
         "no value text");
      Assert
        (Error_Text (No_Convergence_Error ("step limit"))
         = "no convergence: step limit",
         "no convergence text");
   end Test_Texts;

   --  The generic types exist for both float types and hold values.
   procedure Test_Types (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A : constant Types_Float.Pc_Max := (Pc => 0.5, K => 2.0);
      B : constant Types_Long.Pc_Max := (Pc => 0.5, K => 2.0);
   begin
      Assert (A.K = 2.0 and then B.K = 2.0, "Pc_Max fields");
   end Test_Types;

   overriding procedure Register_Tests (T : in out Error_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Texts'Access, "error texts equal Rust");
      Register_Routine (T, Test_Types'Access, "types for both floats");
   end Register_Tests;

   overriding function Name (T : Error_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Errors");
   end Name;

   Result : aliased AUnit.Test_Suites.Test_Suite;
   Cases  : aliased Error_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      AUnit.Test_Suites.Add_Test
        (Result'Unchecked_Access, Cases'Unchecked_Access);
      return Result'Unchecked_Access;
   end Suite;

   procedure Runner is new AUnit.Run.Test_Runner (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Runner (Reporter);
end Test_Main;
