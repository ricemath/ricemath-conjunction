with AUnit.Assertions;
with Ricemath_Conjunction.Gauss2;

package body Test_Gauss2 is

   use AUnit.Assertions;
   use AUnit.Test_Cases.Registration;
   use Ricemath_Conjunction;

   package Ty64 is new Ricemath_Conjunction.Types (Long_Float);
   package G64 is new Ricemath_Conjunction.Gauss2 (Long_Float, Ty64);
   package Ty32 is new Ricemath_Conjunction.Types (Float);
   package G32 is new Ricemath_Conjunction.Gauss2 (Float, Ty32);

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
