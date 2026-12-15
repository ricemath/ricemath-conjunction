with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Conjunction.Normal;
with Ricemath_Conjunction.Foster;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Conjunction.Gauss2;
package body Test_Normal_Foster is
   use AUnit.Assertions;
   use AUnit.Test_Cases.Registration;
   use Fixture_Reader;
   use Ricemath_Conjunction;
   package Math renames Ada.Numerics.Long_Elementary_Functions;
   package Ty64 is new Ricemath_Conjunction.Types (Long_Float);
   package G64 is new Ricemath_Conjunction.Gauss2 (Long_Float, Ty64);
   package N64 is new Ricemath_Conjunction.Normal (Long_Float);
   package F64 is new Ricemath_Conjunction.Foster (Long_Float, Ty64, G64, N64);
   procedure Test_Normal (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Suppress (Validity_Check);  --  test infinite interval bounds
      pragma Unreferenced (T);
      A, B, C : N64.Real_Result;
      type Pair is array (1 .. 2) of Long_Float;
      type Pairs is array (Positive range <>) of Pair;
   begin
      for P of Pairs'[(0.5, 0.25), (-3.0, 0.125), (6.0, 0.5),
                      (0.0, 4.0), (20.0, 1.0)] loop
         A := N64.Normal_Centred (P (1), P (2));
         B := N64.Normal_Interval (P (1) - P (2), P (1) + P (2));
         C := N64.Normal_Interval (-P (1) - P (2), -P (1) + P (2));
         Assert (A.Ok and then B.Ok and then C.Ok, "masses exist");
         Assert (abs (A.Value - B.Value) <= 4.0 * 2.0 ** (-52) * B.Value,
                 "centred agrees");
         Assert (B.Value = C.Value, "mirror");
      end loop;
      for P of Pairs'[(0.5, 0.125), (0.625, 0.125)] loop
         A := N64.Normal_Centred (P (1), P (2));
         B := N64.Normal_Interval (P (1) - P (2), P (1));
         C := N64.Normal_Interval (P (1), P (1) + P (2));
         Assert (abs (B.Value + C.Value - A.Value) <=
                 16.0 * 2.0 ** (-52) * A.Value, "series join and additivity");
      end loop;
      for X in -2 .. 3 loop
         A := N64.Normal_Interval (To_Long ("-inf"), Long_Float (X));
         B := N64.Normal_Interval (Long_Float (X), To_Long ("inf"));
         Assert (abs (A.Value + B.Value - 1.0) <= 4.0 * 2.0 ** (-52),
                 "whole line mass");
      end loop;
      Assert (N64.Normal_Quantile (0.5).Value = 0.0, "midpoint");
      Assert (N64.Normal_Centred
        (Long_Float'Last, Long_Float'Model_Small / 8.0).Err.Kind = No_Value,
        "overflow is a value");
   end Test_Normal;
   procedure Test_Foster (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      type Values is array (Positive range <>) of Long_Float;
      E : Ty64.Encounter := (0.0, 0.0, 1.0, 0.0, 1.0);
      P, Q : N64.Real_Result;
      Small : G64.Real_Result;
      Previous, Want : Long_Float;
   begin
      for S of Values'[0.25, 1.0, 4.0] loop
         E := (0.0, 0.0, S * S, 0.0, S * S);
         for R of Values'[0.1, 1.0, 3.0] loop
            P := F64.Pc_Foster (E, S * R);
            Want := 1.0 - Math.Exp (-R * R / 2.0);
            Assert (P.Ok and then abs (P.Value - Want) <= 1.0e-13 * Want,
                    "isotropic closed form");
         end loop;
      end loop;
      E := (0.0, 0.0, 2.0, 0.4, 1.5);
      for X of Values'[0.0, 1.0, 3.0] loop
         E.XM := X;
         E.ZM := (if X = 1.0 then -2.0 else 0.0);
         P := F64.Pc_Foster (E, 1.0e-3);
         Small := G64.Pc_Small_Radius (E, 1.0e-3);
         Assert (P.Ok and then Small.Ok and then
                 abs (P.Value - Small.Value) <= 1.0e-5 * Small.Value,
                 "density limit");
      end loop;
      E := (0.0, 0.0, 1.0, 0.0, 1.0);
      Previous := F64.Pc_Foster (E, 0.5).Value;
      for X of Values'[0.5, 1.0, 2.0] loop
         E.XM := X;
         P := F64.Pc_Foster (E, 0.5);
         Assert (P.Ok and then P.Value < Previous, "miss decreases Pc");
         Previous := P.Value;
      end loop;
      E.XM := 1.0;
      Previous := F64.Pc_Foster (E, 0.1).Value;
      for R of Values'[0.5, 1.0, 2.0] loop
         P := F64.Pc_Foster (E, R);
         Assert (P.Ok and then P.Value > Previous, "radius increases Pc");
         Previous := P.Value;
      end loop;
      E := (1.0, 2.0, 1.0, 0.5, 1.0);
      P := F64.Pc_Foster (E, 1.5);
      Want := Math.Sqrt (0.5);
      E := (3.0 * Want, Want, 1.5, 0.0, 0.5);
      Q := F64.Pc_Foster (E, 1.5);
      Assert (P.Ok and then Q.Ok and then
              abs (P.Value - Q.Value) <= 1.0e-10 * Q.Value, "rotation");
   end Test_Foster;
   overriding procedure Register_Tests (T : in out Normal_Foster_Case) is
   begin
      Register_Routine (T, Test_Normal'Access, "normal properties");
      Register_Routine (T, Test_Foster'Access, "Foster properties");
   end Register_Tests;
   overriding function Name (T : Normal_Foster_Case) return AUnit.Message_String
   is (AUnit.Format ("Normal and Foster"));
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Normal_Foster_Case);
      return Result;
   end Suite;
end Test_Normal_Foster;
