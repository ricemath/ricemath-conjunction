with Test_Errors;

package body Test_Suite is

   Result : aliased AUnit.Test_Suites.Test_Suite;
   Cases  : aliased Test_Errors.Error_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      AUnit.Test_Suites.Add_Test (Result'Access, Cases'Access);
      return Result'Access;
   end Suite;

end Test_Suite;
