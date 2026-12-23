with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Conjunction.Monte_Carlo;

package body Test_Monte_Carlo is

   use AUnit.Assertions;
   use Ricemath_Conjunction;

   package Ty64 is new Ricemath_Conjunction.Types (Long_Float);
   package M64 is new Ricemath_Conjunction.Monte_Carlo (Long_Float, Ty64);
   package Ty32 is new Ricemath_Conjunction.Types (Float);
   package M32 is new Ricemath_Conjunction.Monte_Carlo (Float, Ty32);

   generic
      type Real is digits <>;
      with package Ty is new Ricemath_Conjunction.Types (Real);
      with package M is new Ricemath_Conjunction.Monte_Carlo (Real, Ty);
   package Checks is
      procedure Properties;
      procedure Replay;
   end Checks;

   package body Checks is

      function Unit_Covariance return M.Covariance6 is
         C : M.Covariance6 := [others => [others => 0.0]];
      begin
         for I in 1 .. 3 loop
            C (I, I) := 1.0;
         end loop;
         return C;
      end Unit_Covariance;

      Mean : constant Ty.State :=
        (R => [0.0, 0.0, 0.0], V => [0.0, 1.0, 0.0]);

      Z : constant M.Draws (1 .. 18) :=
        [7 => 2.0, 13 => 1.0, others => 0.0];

      procedure Expect_Invalid
        (Got : M.Monte_Carlo_Result; Name : String; Label : String) is
      begin
         Assert
           (not Got.Ok
            and then Got.Err.Kind = Invalid_Input
            and then To_String (Got.Err.Name) = Name,
            Label & ": expected Invalid_Input " & Name);
      end Expect_Invalid;

      procedure Properties is
         pragma Suppress (Validity_Check);  --  IEEE infinity is a value
         First  : constant M.Monte_Carlo_Result :=
           M.Pc_Monte_Carlo (Mean, Unit_Covariance, 1.0, Z, 0.05);
         Second : constant M.Monte_Carlo_Result :=
           M.Pc_Monte_Carlo (Mean, Unit_Covariance, 1.0, Z, 0.05);
         Bad    : Ty.State := Mean;
         C      : M.Covariance6 := Unit_Covariance;
      begin
         Assert (First.Ok, "valid input");
         Assert
           (First.Value.Hits = 1 and then First.Value.Samples = 3,
            "counts of the tangent case");
         Assert
           (First.Value.Hits = Second.Value.Hits
            and then First.Value.Pc = Second.Value.Pc
            and then First.Value.Low = Second.Value.Low
            and then First.Value.High = Second.Value.High,
            "same inputs give the same result");
         Expect_Invalid
           (M.Pc_Monte_Carlo (Mean, Unit_Covariance, 0.0, Z, 0.5), "r", "r");
         Expect_Invalid
           (M.Pc_Monte_Carlo (Mean, Unit_Covariance, 1.0, Z, 1.0),
            "alpha",
            "alpha");
         Expect_Invalid
           (M.Pc_Monte_Carlo (Mean, Unit_Covariance, 1.0, Z (1 .. 5), 0.5),
            "normals",
            "normals");
         Bad.V (3) := Real'Last;
         Bad.V (3) := Bad.V (3) * Bad.V (3);
         Expect_Invalid
           (M.Pc_Monte_Carlo (Bad, Unit_Covariance, 1.0, Z, 0.5),
            "relative",
            "relative");
         C (1, 2) := 1.0;
         Expect_Invalid
           (M.Pc_Monte_Carlo (Mean, C, 1.0, Z, 0.5),
            "covariance",
            "covariance");
      end Properties;

      procedure Replay is
         pragma Suppress (Validity_Check);
         use Fixture_Reader;
         Table   : constant Fixture_Reader.Table :=
           Read ("tests/data/monte_carlo.tsv");
         Checked : Natural := 0;
      begin
         for Row of Table.Rows loop
            declare
               Variant : constant String := Field (Row, 2);
               Args    : constant String := Field (Row, 3);
               Want_O  : constant Long_Float := To_Long (Field (Row, 5));
               Want_X  : constant Long_Float := To_Long (Field (Row, 8));
               Values  : M.Draws (1 .. 200);
               Count   : Natural := 0;
               First   : Positive := Args'First;
            begin
               for I in Args'First .. Args'Last + 1 loop
                  if I > Args'Last or else Args (I) = ' ' then
                     if I > First then
                        Count := Count + 1;
                        Values (Count) :=
                          Real (To_Long (Args (First .. I - 1)));
                     end if;
                     First := I + 1;
                  end if;
               end loop;
               declare
                  Cov : M.Covariance6;
                  Got : M.Monte_Carlo_Result;
                  Y   : Long_Float;
               begin
                  for I in 1 .. 6 loop
                     for J in 1 .. 6 loop
                        Cov (I, J) := Values (6 + 6 * (I - 1) + J);
                     end loop;
                  end loop;
                  Got :=
                    M.Pc_Monte_Carlo
                      ((R => [Values (1), Values (2), Values (3)],
                        V => [Values (4), Values (5), Values (6)]),
                       Cov,
                       Values (43),
                       Values (45 .. Count),
                       Values (44));
                  Assert (Got.Ok, "reference row is valid");
                  if Variant = "hits" then
                     Assert
                       (Long_Float (Got.Value.Hits) = Long_Float'Rounding (Want_O),
                        "hits");
                  else
                     Y :=
                       Long_Float
                         (if Variant = "pc"
                          then Got.Value.Pc
                          elsif Variant = "low"
                          then Got.Value.Low
                          else Got.Value.High);
                     Assert
                       (abs (Y - Want_O) <= 64.0 * Long_Float (Real'Epsilon)
                        and then abs (Y - Want_X)
                                 <= 64.0 * Long_Float (Real'Epsilon),
                        Variant & " differs from the reference");
                  end if;
                  Checked := Checked + 1;
               end;
            end;
         end loop;
         Assert (Checked = 48, "48 reference rows");
      end Replay;
   end Checks;

   package C64 is new Checks (Long_Float, Ty64, M64);
   package C32 is new Checks (Float, Ty32, M32);

   procedure Test_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      C64.Properties;
      C32.Properties;
   end Test_Properties;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      C64.Replay;
      C32.Replay;
   end Test_Replay;

   overriding
   procedure Register_Tests (T : in out Monte_Carlo_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Properties'Access, "pc_monte_carlo counts and errors");
      Register_Routine
        (T, Test_Replay'Access, "pc_monte_carlo reference file");
   end Register_Tests;

   overriding
   function Name (T : Monte_Carlo_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Monte Carlo");
   end Name;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Monte_Carlo_Case);
      return Result;
   end Suite;

end Test_Monte_Carlo;
