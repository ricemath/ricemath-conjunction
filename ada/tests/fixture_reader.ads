with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

--  Test code: reads the .tsv files of tests/fixtures/ and compares results.
--  The rules are those of tests/common/mod.rs.
package Fixture_Reader is

   use Ada.Strings.Unbounded;

   Fixture_Error : exception;

   package Field_Vectors is new Ada.Containers.Vectors
     (Positive, Unbounded_String);

   type Row is record
      Line   : Positive;
      Fields : Field_Vectors.Vector;
   end record;

   package Row_Vectors is new Ada.Containers.Vectors (Positive, Row);

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   --  Parses text. Comment lines start with '#'. A row with the wrong number
   --  of fields raises Fixture_Error with the line number in the message.
   function Parse (Text : String) return Table;

   function Read (Path : String) return Table;

   --  Index of a column, or 0 when it is absent.
   function Column (T : Table; Name : String) return Natural;

   function Field (R : Row; Index : Positive) return String;

   --  A dash or an empty field is no value.
   function Is_Absent (Text : String) return Boolean;

   --  Numbers: decimal text, "nan", "inf", "-inf".
   function To_Long (Text : String) return Long_Float;

   --  The route O / route X rule: |y - o| <= k * eps * scale.
   --  Equal values pass, and two NaN pass.
   function Within
     (Got, Want, K, Eps, Scale : Long_Float) return Boolean;

end Fixture_Reader;
