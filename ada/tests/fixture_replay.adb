package body Fixture_Replay is

   function Route_O (Y, O, K, Eps, Scale : Long_Float) return Outcome is
   begin
      if Y = O or else (Y /= Y and then O /= O) then
         return Pass;
      elsif Y /= Y or else O /= O then
         return Fail_Route_O;
      elsif abs (Y - O) <= K * Eps * Scale then
         return Pass;
      end if;
      return Fail_Route_O;
   end Route_O;

   function Route_X (Y, X, O, K, Eps, Scale : Long_Float) return Boolean is
   begin
      if Y = X then
         return True;
      end if;
      return abs (Y - X) <= K * Eps * Scale + abs (X - O);
   end Route_X;

end Fixture_Replay;
