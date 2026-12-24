with Ricemath_Conjunction.Screen;
with Ricemath_Conjunction.Uncertain;

--  Measured overloads of Apsis_Gap and Encounter_Duration. A seam within two
--  standard deviations of the input gives the near_limit note.

generic
   type Real is digits <>;
   with package Unc is new Ricemath_Conjunction.Uncertain (Real);
   with package Scr is new Ricemath_Conjunction.Screen (Real, others => <>);
package Ricemath_Conjunction.Screen_Measured with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   use Unc;

   function Apsis_Gap (A1, E1, A2, E2 : Measured) return Result;
   function Apsis_Gap
     (A1, E1, A2, E2 : Measured; Corr : Correlation) return Result;
   function Encounter_Duration (Miss, Speed, D : Measured) return Result;
   function Encounter_Duration
     (Miss, Speed, D : Measured; Corr : Correlation) return Result;
end Ricemath_Conjunction.Screen_Measured;
