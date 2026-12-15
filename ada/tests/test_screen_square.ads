with AUnit.Test_Cases;
with AUnit.Test_Suites;

package Test_Screen_Square is
   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Case_Type);
   overriding function Name (T : Case_Type) return AUnit.Message_String;
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Test_Screen_Square;
