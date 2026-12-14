package body Ricemath_Conjunction
  with SPARK_Mode => On
is

   function To_Text (S : String) return Text is
      Result : Text;
   begin
      Result.Length := S'Length;
      Result.Data (1 .. S'Length) := S;
      return Result;
   end To_Text;

   function To_String (T : Text) return String is
   begin
      return T.Data (1 .. T.Length);
   end To_String;

   function Invalid (Name, Reason : String) return Error is
   begin
      return
        (Kind   => Invalid_Input,
         Reason => To_Text (Reason),
         Name   => To_Text (Name));
   end Invalid;

   function No_Value_Error (Reason : String) return Error is
   begin
      return (Kind => No_Value, Reason => To_Text (Reason));
   end No_Value_Error;

   function No_Convergence_Error (Reason : String) return Error is
   begin
      return (Kind => No_Convergence, Reason => To_Text (Reason));
   end No_Convergence_Error;

   function Error_Text (E : Error) return String with SPARK_Mode => Off is
   begin
      case E.Kind is
         when Invalid_Input  =>
            return
              "invalid input "
              & To_String (E.Name)
              & ": "
              & To_String (E.Reason);

         when No_Value       =>
            return "no value: " & To_String (E.Reason);

         when No_Convergence =>
            return "no convergence: " & To_String (E.Reason);
      end case;
   end Error_Text;

end Ricemath_Conjunction;
