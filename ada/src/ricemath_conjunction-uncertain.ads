--  Measured inputs (a value and a standard deviation) and the result record
--  of the measured overloads: value, deviation, gradient and note.

generic
   type Real is digits <>;
package Ricemath_Conjunction.Uncertain with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   Max_Inputs : constant := 7;

   --  Raised when the value of an unavailable output is read.
   Unavailable_Error : exception;

   type Measured is record
      Value   : Real;
      Std_Dev : Real := 0.0;
   end record;

   --  An input with no uncertainty.
   function Exact (Value : Real) return Measured
   is ((Value => Value, Std_Dev => 0.0));

   type Vec is array (Positive range <>) of Real;
   type Correlation is array (Positive range <>, Positive range <>) of Real;
   type Name_Array is array (Positive range <>) of Text;
   type Gradient_Array is array (1 .. Max_Inputs) of Real;

   type Note_Kind is (No_Note, Near_Limit);

   --  A failed call holds the error of the plain function. A successful call
   --  holds the value, the deviation, the gradient and a note, or a reason
   --  why the output is unavailable.
   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Available : Boolean := True;
            Value     : Real := 0.0;
            Std_Dev   : Real := 0.0;
            Count     : Natural range 0 .. Max_Inputs := 0;
            Gradient  : Gradient_Array := [others => 0.0];
            Note      : Note_Kind := No_Note;
            Input     : Text;
            Reason    : Text;

         when False =>
            Err : Error;
      end case;
   end record;

   --  Raises Unavailable_Error when the output is unavailable.
   function Value (R : Result) return Real
   with Pre => R.Ok;
   function Std_Dev (R : Result) return Real
   with Pre => R.Ok;
   function Nominal (R : Result) return Real
   with Pre => R.Ok and then R.Available;

   --  "value +/- std_dev", then " (note: near_limit: input)" if any;
   --  "unavailable: reason" for an unavailable output.
   function Image (R : Result) return String;

   function Unavailable (Reason : String) return Result
   with Pre => Reason'Length <= Max_Text;

   function Identity (N : Positive) return Correlation;

   --  Number of the first input whose std_dev is negative or not finite; 0
   --  if all are valid.
   function First_Bad_Std_Dev (S : Vec) return Natural;

   --  Invalid_Input error with the name std_dev.
   function Bad_Std_Dev (Name : Text) return Error;

   --  Reason text of a correlation matrix that is not usable, or "".
   function Correlation_Problem (C : Correlation; N : Positive) return String;

   --  sqrt (g' D C D g): the propagated deviation.
   function Propagate
     (G : Vec; S : Vec; C : Correlation) return Real;

   --  Build the result: checks the interval of two deviations against the
   --  limits Lo .. Hi of each input (no limit: Real'First / Real'Last).
   function Finish
     (Nominal : Real;
      G, V, S : Vec;
      C       : Correlation;
      Names   : Name_Array;
      Lo, Hi  : Vec) return Result;

   --  Result of a nearby seam: Std_Dev = U + Step (U the largest deviation of
   --  the sides), with the gradient of the winning side.
   function Near_Seam
     (Nominal : Real;
      G       : Vec;
      Input   : Text) return Result;
end Ricemath_Conjunction.Uncertain;
