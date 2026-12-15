with AUnit.Test_Cases;
with AUnit.Test_Suites;

package Test_Errors is

   type Error_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Error_Case);

   overriding function Name (T : Error_Case) return AUnit.Message_String;

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

end Test_Errors;
