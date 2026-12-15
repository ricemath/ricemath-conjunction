with AUnit.Test_Cases;
with AUnit.Test_Suites;
package Test_Normal_Foster is
   type Normal_Foster_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Normal_Foster_Case);
   overriding function Name (T : Normal_Foster_Case) return AUnit.Message_String;
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Test_Normal_Foster;
