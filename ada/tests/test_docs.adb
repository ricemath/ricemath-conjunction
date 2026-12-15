with Ada.Containers.Indefinite_Vectors;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Example_Report;

--  Checks of docs/ada.md and ada/alire.toml. The gate runs the tests
--  from the root of the repository.
package body Test_Docs is

   use AUnit.Assertions;

   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   subtype Lines is Line_Vectors.Vector;

   function Read (Path : String) return Lines is
      File   : Ada.Text_IO.File_Type;
      Result : Lines;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   function Has_Line (L : Lines; Text : String) return Boolean is
   begin
      for Line of L loop
         if Line = Text then
            return True;
         end if;
      end loop;
      return False;
   end Has_Line;

   function Starts (Line, Prefix : String) return Boolean
   is (Line'Length >= Prefix'Length
       and then Line (Line'First .. Line'First + Prefix'Length - 1) = Prefix);

   --  The lines between the first fence that starts with Fence, after the
   --  first line that equals Heading, and the next closing fence.
   function Block (L : Lines; Heading, Fence : String) return Lines is
      Result : Lines;
      Seen   : Boolean := False;
      Inside : Boolean := False;
   begin
      for Line of L loop
         if Inside then
            exit when Line = "```";
            Result.Append (Line);
         elsif Seen and then Line = Fence then
            Inside := True;
         elsif Line = Heading then
            Seen := True;
         end if;
      end loop;
      return Result;
   end Block;

   --  Each line of Want must equal the line of Got; the message names it.
   procedure Same (Got, Want : Lines; What : String) is
      use Ada.Strings.Fixed;
   begin
      for I in 1 .. Natural'Max (Natural (Got.Length), Natural (Want.Length))
      loop
         declare
            G : constant String :=
              (if I <= Natural (Got.Length) then Got (I) else "<none>");
            W : constant String :=
              (if I <= Natural (Want.Length) then Want (I) else "<none>");
         begin
            Assert
              (G = W,
               What & " differs at line " & Trim (I'Image, Ada.Strings.Left)
               & ": page has [" & W & "], file has [" & G & "]");
         end;
      end loop;
   end Same;

   function Split (Text : String) return Lines is
      Result : Lines;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.LF then
            Result.Append (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      if First <= Text'Last then
         Result.Append (Text (First .. Text'Last));
      end if;
      return Result;
   end Split;

   procedure Test_Example_Code (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Page : constant Lines := Read ("docs/ada.md");
   begin
      Same
        (Read ("ada/examples/example_report.adb"),
         Block (Page, "## Example program", "```ada"),
         "example code");
   end Test_Example_Code;

   procedure Test_Example_Output (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Page : constant Lines := Read ("docs/ada.md");
   begin
      Same
        (Split (Example_Report.Text),
         Block (Page, "## Example program", "```text"),
         "example output");
   end Test_Example_Output;

   --  Every function of a child package is a section of the page.
   procedure Test_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ada.Directories;
      Page   : constant Lines := Read ("docs/ada.md");
      Search : Search_Type;
      Item   : Directory_Entry_Type;
      Count  : Natural := 0;
   begin
      Start_Search (Search, "ada/src", "ricemath_conjunction-*.ads");
      while More_Entries (Search) loop
         Get_Next_Entry (Search, Item);
         for Line of Read (Full_Name (Item)) loop
            if Starts (Line, "   function ") then
               declare
                  Rest : constant String := Line (13 .. Line'Last);
                  Stop : Natural := Rest'First;
               begin
                  while Stop <= Rest'Last and then Rest (Stop) /= ' '
                    and then Rest (Stop) /= ';'
                  loop
                     Stop := Stop + 1;
                  end loop;
                  Count := Count + 1;
                  Assert
                    (Has_Line
                       (Page, "### `" & Rest (Rest'First .. Stop - 1) & "`"),
                     "docs/ada.md has no section for "
                     & Rest (Rest'First .. Stop - 1));
               end;
            end if;
         end loop;
      end loop;
      End_Search (Search);
      Assert (Count > 20, "the check found the public functions");
   end Test_Functions;

   procedure Test_Alire (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Toml : constant Lines := Read ("ada/alire.toml");
      Desc : constant String := "description = ";
      procedure Need (Key : String) is
         Found : Boolean := False;
      begin
         for Line of Toml loop
            Found := Found or else Starts (Line, Key);
         end loop;
         Assert (Found, "ada/alire.toml has no field " & Key);
      end Need;
   begin
      Need (Desc);
      Need ("long-description = ");
      Need ("website = ");
      Need ("authors = ");
      Need ("maintainers = ");
      Need ("maintainers-logins = ");
      Need ("licenses = ");
      Need ("tags = ");
      Assert (Has_Line (Toml, "authors = [""Kevin J. Rice""]"), "authors");
      Assert
        (Has_Line
           (Toml, "maintainers = [""Kevin J. Rice <info@ricemath.com>""]"),
         "maintainers");
      Assert (Has_Line (Toml, "maintainers-logins = [""justanyone""]"), "login");
      for Line of Toml loop
         if Starts (Line, Desc) then
            Assert (Line'Length - Desc'Length - 2 <= 72, "description > 72");
         end if;
      end loop;
   end Test_Alire;

   overriding procedure Register_Tests (T : in out Docs_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Example_Code'Access, "example code equals page");
      Register_Routine
        (T, Test_Example_Output'Access, "example output equals page");
      Register_Routine
        (T, Test_Functions'Access, "page has every public function");
      Register_Routine (T, Test_Alire'Access, "alire fields and length");
   end Register_Tests;

   overriding function Name (T : Docs_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Docs");
   end Name;

   Result : aliased AUnit.Test_Suites.Test_Suite;
   Cases  : aliased Docs_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      AUnit.Test_Suites.Add_Test (Result'Access, Cases'Access);
      return Result'Access;
   end Suite;

end Test_Docs;
