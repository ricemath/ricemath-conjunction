--  Conjunction analysis. Errors are values, not exceptions.
package Ricemath_Conjunction
  with SPARK_Mode => On
is

   Version : constant String := "0.1.1";

   Max_Text : constant := 96;

   --  A short text of fixed capacity, so that an error needs no allocation.
   type Text is record
      Length : Natural range 0 .. Max_Text := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function To_String (T : Text) return String;

   type Status_Kind is (Ok, Invalid_Input, No_Value, No_Convergence);

   subtype Error_Kind is Status_Kind range Invalid_Input .. No_Convergence;

   --  One error of the Rust Error enum; Name is used by Invalid_Input only.
   type Error (Kind : Error_Kind := Invalid_Input) is record
      Reason : Text;
      case Kind is
         when Invalid_Input =>
            Name : Text;
         when others =>
            null;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   function No_Convergence_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   --  The text of the Rust Display of the error.
   --  SPARK_Mode Off: the prover cannot bound the length of the joined text.
   function Error_Text (E : Error) return String
   with SPARK_Mode => Off;

end Ricemath_Conjunction;
