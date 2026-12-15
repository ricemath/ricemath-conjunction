with AUnit.Test_Cases;
with AUnit.Test_Suites;

--  Replay of the gauss2 fixture rows and ports of the Rust tests.
package Test_Gauss2 is

   type Gauss2_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Gauss2_Case);

   overriding function Name (T : Gauss2_Case) return AUnit.Message_String;

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

end Test_Gauss2;
