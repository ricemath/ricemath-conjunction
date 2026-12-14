with Ada.Command_Line;
with AUnit.Assertions;
with Ricemath_Conjunction;
with Ricemath_Conjunction.Types_Float;
with Ricemath_Conjunction.Types_Long_Float;

package body Test_Errors is

   use AUnit.Assertions;
   use Ricemath_Conjunction;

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
      use Ricemath_Conjunction.Types_Float;
      use Ricemath_Conjunction.Types_Long_Float;
      A : constant Ricemath_Conjunction.Types_Float.Pc_Max :=
        (Pc => 0.5, K => 2.0);
      B : constant Ricemath_Conjunction.Types_Long_Float.Pc_Max :=
        (Pc => 0.5, K => 2.0);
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

end Test_Errors;
