--  Test code: the replay rules of tests/common/mod.rs.
package Fixture_Replay is

   type Outcome is (Pass, Fail_Route_O);

   --  Route O: |y - o| <= k * eps * scale; a row with scale 0 must give
   --  exactly o. Equal bits pass; two NaN pass; one NaN fails.
   function Route_O (Y, O, K, Eps, Scale : Long_Float) return Outcome;

   --  Route X: |y - x| <= k * eps * scale + |x - o|.
   function Route_X (Y, X, O, K, Eps, Scale : Long_Float) return Boolean;

end Fixture_Replay;
