with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Reader is

   use type Ada.Containers.Count_Type;

   Tab : constant Character := Ada.Characters.Latin_1.HT;

   function Split (Line : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            Result.Append (To_Unbounded_String (Line (First .. I - 1)));
            First := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Line (First .. Line'Last)));
      return Result;
   end Split;

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));

   procedure Add_Line (T : in out Table; Line : String; Number : Positive) is
      Fields : constant Field_Vectors.Vector := Split (Line);
   begin
      if T.Columns.Is_Empty then
         if Line'Length = 0 then
            raise Fixture_Error
              with "fixture line " & Image (Number) & ": missing header";
         end if;
         T.Columns := Fields;
      elsif Fields.Length /= T.Columns.Length then
         raise Fixture_Error
           with "fixture line " & Image (Number) & ": got "
                & Image (Natural (Fields.Length)) & " fields, want "
                & Image (Natural (T.Columns.Length));
      else
         declare
            Item : constant Row := (Line => Number, Fields => Fields);
         begin
            T.Rows.Append (Item);
         end;
      end if;
   end Add_Line;

   function Parse (Text : String) return Table is
      Result : Table;
      First  : Positive := Text'First;
      Number : Positive := 1;

      procedure Take (Last : Natural) is
         Stop : Natural := Last;
      begin
         if Stop >= First and then Text (Stop) = Ada.Characters.Latin_1.CR
         then
            Stop := Stop - 1;
         end if;
         if Stop < First or else Text (First) /= '#' then
            Add_Line (Result, Text (First .. Stop), Number);
         end if;
      end Take;
   begin
      for I in Text'Range loop
         if Text (I) = Ada.Characters.Latin_1.LF then
            Take (I - 1);
            First := I + 1;
            Number := Number + 1;
         end if;
      end loop;
      if First <= Text'Last then
         Take (Text'Last);
      end if;
      if Result.Columns.Is_Empty then
         raise Fixture_Error with "fixture: missing header";
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File));
         Append (Text, Ada.Characters.Latin_1.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (To_String (Text));
   end Read;

   function Column (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if To_String (T.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Field (R : Row; Index : Positive) return String
   is (To_String (R.Fields (Index)));

   function Is_Absent (Text : String) return Boolean
   is (Text = "-" or else Text = "");

   function To_Long (Text : String) return Long_Float is
      --  IEEE NaN and infinity are valid fixture data.
      pragma Suppress (Validity_Check);
      function To_Float is new Ada.Unchecked_Conversion
        (Interfaces.Unsigned_64, Long_Float);
      --  The bits of +infinity.
      Inf : constant Long_Float := To_Float (16#7FF0_0000_0000_0000#);
   begin
      if Text = "nan" or else Text = "NaN" then
         return Inf - Inf;
      elsif Text = "inf" or else Text = "+inf" then
         return Inf;
      elsif Text = "-inf" then
         return -Inf;
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number " & Text;
   end To_Long;

   function Within
     (Got, Want, K, Eps, Scale : Long_Float) return Boolean is
   begin
      if Got = Want then
         return True;
      elsif Got /= Got and then Want /= Want then
         return True;
      end if;
      return abs (Got - Want) <= K * Eps * Scale;
   end Within;

end Fixture_Reader;
