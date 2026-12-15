with AUnit.Test_Cases;
with AUnit.Test_Suites;

--  Replay of the alfano and chan fixture rows and ports of the Rust tests.
package Test_Alfano_Chan is

   type Alfano_Chan_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Alfano_Chan_Case);

   overriding function Name (T : Alfano_Chan_Case) return AUnit.Message_String;

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

end Test_Alfano_Chan;
