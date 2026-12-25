with AUnit.Test_Cases;
with AUnit.Test_Suites;

package Test_Geometry_Measured is

   type Geometry_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Geometry_Case);

   overriding function Name (T : Geometry_Case) return AUnit.Message_String;

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

end Test_Geometry_Measured;
