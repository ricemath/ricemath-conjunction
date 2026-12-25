with Ada.Characters.Latin_1;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ada.Text_IO.Unbounded_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Conjunction.Distance3;

package body Test_Distance3 is

   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Conjunction;

   --  NaN and infinity are intentional inputs of the reference files.
   pragma Suppress (Validity_Check);

   package Ty64 is new Ricemath_Conjunction.Types (Long_Float);
   package D64 is new Ricemath_Conjunction.Distance3 (Long_Float, Ty64);
   package Ty32 is new Ricemath_Conjunction.Types (Float);
   package D32 is new Ricemath_Conjunction.Distance3 (Float, Ty32);

   Sqrt_2 : constant Long_Float := 1.41421356237309504880;

   Tab : constant Character := Ada.Characters.Latin_1.HT;

   type Number_Array is array (Positive range <>) of Long_Float;

   --  The fields of Text that Separator splits (empty fields are kept).
   function Split (Text : String; Separator : Character) return Number_Array
   is
      Result : Number_Array (1 .. 200) := [others => 0.0];
      Count  : Natural := 0;
      First  : Positive := Text'First;
   begin
      for I in Text'First .. Text'Last + 1 loop
         if I > Text'Last or else Text (I) = Separator then
            if I > First then
               Count := Count + 1;
               Result (Count) :=
                 (if Fixture_Reader.Is_Absent (Text (First .. I - 1))
                  then 0.0
                  else Fixture_Reader.To_Long (Text (First .. I - 1)));
            end if;
            First := I + 1;
         end if;
      end loop;
      return Result (1 .. Count);
   end Split;

   function Pipe (Text : String) return Natural is
   begin
      for I in Text'Range loop
         if Text (I) = '|' then
            return I;
         end if;
      end loop;
      return 0;
   end Pipe;

   --  The first word of Text.
   function First_Word (Text : String) return String is
   begin
      for I in Text'Range loop
         if Text (I) = ' ' then
            return Text (Text'First .. I - 1);
         end if;
      end loop;
      return Text;
   end First_Word;

   generic
      type Real is digits <>;
      with package Ty is new Ricemath_Conjunction.Types (Real);
      with package D is new Ricemath_Conjunction.Distance3 (Real, Ty);
   package Checks is
      procedure Properties;
      procedure Replay (Path : String);
   end Checks;

   package body Checks is

      function Cov (A : Number_Array; At_Index : Positive) return Ty.Cov3
      is (XX => Real (A (At_Index)), XY => Real (A (At_Index + 1)),
          XZ => Real (A (At_Index + 2)), YY => Real (A (At_Index + 3)),
          YZ => Real (A (At_Index + 4)), ZZ => Real (A (At_Index + 5)));

      function Vec (A : Number_Array; At_Index : Positive) return Ty.Vector3
      is ([Real (A (At_Index)), Real (A (At_Index + 1)),
           Real (A (At_Index + 2))]);

      Identity : constant Ty.Cov3 :=
        (XX => 1.0, XY => 0.0, XZ => 0.0, YY => 1.0, YZ => 0.0, ZZ => 1.0);

      procedure Properties is
         Zero : constant Ty.Vector3 := [0.0, 0.0, 0.0];
         Bad  : constant Ty.Cov3 :=
           (XX => 0.0, XY => 0.0, XZ => 0.0, YY => 0.0, YZ => 0.0, ZZ => 0.0);
         G    : D.Real_Result;
         Out1 : D.Result_Array (1 .. 1);
         Stat : D.Batch_Status;
      begin
         G := D.Mahalanobis_3D (Zero, [3.0, 4.0, 0.0], Identity, Identity);
         Assert (G.Ok, "valid input");
         Assert
           (abs (Long_Float (G.Value) - 5.0 / Sqrt_2)
            <= 64.0 * Long_Float (Real'Epsilon) * 4.0,
            "5 / sqrt 2");
         G := D.Mahalanobis_3D (Zero, [1.0, 2.0, 3.0], Bad, Bad);
         Assert (not G.Ok and then To_String (G.Err.Name) = "c2",
                 "not positive definite names c2");
         G := D.Mahalanobis_3D_Combined ([2.0, 0.0, 0.0], Bad);
         Assert (not G.Ok and then To_String (G.Err.Name) = "c",
                 "combined names c");
         G := D.Mahalanobis_3D_Tail (-1.0);
         Assert (not G.Ok and then To_String (G.Err.Name) = "d",
                 "tail names d");
         G := D.Mahalanobis_3D_Tail (0.0);
         Assert (G.Ok and then G.Value = 1.0, "tail at 0 is 1");
         Stat :=
           D.Mahalanobis_3D_Batch
             ([1 => Zero], [1 .. 0 => Zero], [1 => Identity],
              [1 => Identity], Out1);
         Assert
           (not Stat.Ok and then To_String (Stat.Argument) = "r2"
            and then Stat.Expected = 1 and then Stat.Actual = 0,
            "batch length mismatch");
         Stat :=
           D.Mahalanobis_3D_Batch
             ([1 => Zero], [1 => [0.0, 0.0, 2.0]], [1 => Identity],
              [1 => Identity], Out1);
         Assert (Stat.Ok and then Out1 (1).Ok, "batch lane");
         Assert
           (abs (Long_Float (Out1 (1).Value) - Sqrt_2)
            <= 64.0 * Long_Float (Real'Epsilon) * 2.0,
            "batch lane value");
      end Properties;

      procedure Replay (Path : String) is
         File    : Ada.Text_IO.File_Type;
         Checked : array (Boolean) of Natural := [others => 0];
         Eps     : constant Long_Float := Long_Float (Real'Epsilon);
         Tiny    : constant Long_Float :=
           (if Real'Digits > 10 then 2.0 ** (-1022) else 2.0 ** (-126));
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line  : constant String :=
                 To_String (Ada.Text_IO.Unbounded_IO.Get_Line (File));
               First : Positive := Line'First;
               Name  : Unbounded_String;
               Is_Tail : Boolean;
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  for I in Line'Range loop
                     if Line (I) = Tab then
                        Name := To_Unbounded_String (Line (First .. I - 1));
                        First := I + 1;
                        exit;
                     end if;
                  end loop;
                  Is_Tail := To_String (Name) = "mahalanobis_3d_tail";
                  for I in Line'First .. Line'Last + 1 loop
                     if I > Line'Last or else Line (I) = Tab then
                        if I >= First then
                           declare
                              Cell : constant String := Line (First .. I - 1);
                              Bar  : constant Natural := Pipe (Cell);
                              A    : constant Number_Array :=
                                Split (Cell (Cell'First .. Bar - 1), ' ');
                              Res  : constant String :=
                                Cell (Bar + 1 .. Cell'Last);
                              Got  : D.Real_Result;
                              Want : constant String := First_Word (Res);
                           begin
                              Checked (Is_Tail) := Checked (Is_Tail) + 1;
                              if Is_Tail then
                                 Got := D.Mahalanobis_3D_Tail (Real (A (1)));
                              else
                                 declare
                                    R1  : constant Ty.Vector3 := Vec (A, 1);
                                    R2  : constant Ty.Vector3 := Vec (A, 4);
                                    C1  : constant Ty.Cov3 := Cov (A, 7);
                                    C2  : constant Ty.Cov3 := Cov (A, 13);
                                    Lane : D.Result_Array (1 .. 1);
                                    Stat : D.Batch_Status;
                                 begin
                                    Got := D.Mahalanobis_3D (R1, R2, C1, C2);
                                    Stat :=
                                      D.Mahalanobis_3D_Batch
                                        ([1 => R1], [1 => R2], [1 => C1],
                                         [1 => C2], Lane);
                                    Assert
                                      (Stat.Ok
                                       and then Lane (1).Ok = Got.Ok,
                                       "batch lane agrees: " & Cell);
                                    if To_String (Name)
                                       = "mahalanobis_3d_combined"
                                    then
                                       Got :=
                                         D.Mahalanobis_3D_Combined
                                           ([R2 (1) - R1 (1),
                                             R2 (2) - R1 (2),
                                             R2 (3) - R1 (3)],
                                            (XX => C1.XX + C2.XX,
                                             XY => C1.XY + C2.XY,
                                             XZ => C1.XZ + C2.XZ,
                                             YY => C1.YY + C2.YY,
                                             YZ => C1.YZ + C2.YZ,
                                             ZZ => C1.ZZ + C2.ZZ));
                                    end if;
                                 end;
                              end if;
                              if Want /= "-" then
                                 Assert
                                   (not Got.Ok
                                    and then Got.Err.Kind = Invalid_Input,
                                    "error expected: " & Cell);
                                 if To_String (Name)
                                    /= "mahalanobis_3d_combined"
                                 then
                                    Assert
                                      (Want = "InvalidInput:"
                                       & To_String (Got.Err.Name),
                                       "error name: " & Cell);
                                 end if;
                              else
                                 declare
                                    Parts : constant Number_Array :=
                                      Split (Res (Res'First + 2 .. Res'Last),
                                             ' ');
                                    O     : constant Long_Float := Parts (1);
                                    Scale : constant Long_Float := Parts (2);
                                 begin
                                    Assert (Got.Ok, "value expected: " & Cell);
                                    Assert
                                      (abs (Long_Float (Got.Value) - O)
                                       <= 64.0 * Eps * Scale * abs O + Tiny,
                                       "differs from the reference: " & Cell);
                                 end;
                              end if;
                           end;
                        end if;
                        First := I + 1;
                     end if;
                  end loop;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Checked (False) >= 100 and then Checked (True) >= 10,
                 "reference rows");
      end Replay;
   end Checks;

   package C64 is new Checks (Long_Float, Ty64, D64);
   package C32 is new Checks (Float, Ty32, D32);

   procedure Test_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      C64.Properties;
      C32.Properties;
   end Test_Properties;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      C64.Replay ("tests/data/distance3.tsv");
      C32.Replay ("tests/data/distance3_f32.tsv");
   end Test_Replay;

   overriding
   procedure Register_Tests (T : in out Distance3_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Properties'Access, "mahalanobis_3d results and errors");
      Register_Routine
        (T, Test_Replay'Access, "mahalanobis_3d reference files");
   end Register_Tests;

   overriding
   function Name (T : Distance3_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Distance in three dimensions");
   end Name;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Distance3_Case);
      return Result;
   end Suite;

end Test_Distance3;
