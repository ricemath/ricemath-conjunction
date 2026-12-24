with Ricemath_Conjunction.Normal;
with Ricemath_Conjunction.Uncertain;

--  Measured overloads of the Normal functions: same names, one Measured per
--  input in the plain order, an optional correlation matrix.

generic
   type Real is digits <>;
   with package Unc is new Ricemath_Conjunction.Uncertain (Real);
   with package Nrm is new Ricemath_Conjunction.Normal (Real);
package Ricemath_Conjunction.Normal_Measured with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   use Unc;

   function Normal_Interval (Lo, Hi : Measured) return Result;
   function Normal_Interval
     (Lo, Hi : Measured; Corr : Correlation) return Result;
   function Normal_Centred (Centre, Half : Measured) return Result;
   function Normal_Centred
     (Centre, Half : Measured; Corr : Correlation) return Result;
   function Normal_Upper_Tail (X : Measured) return Result;
   function Normal_Upper_Tail (X : Measured; Corr : Correlation) return Result;
   function Normal_Upper_Quantile (Q : Measured) return Result;
   function Normal_Upper_Quantile
     (Q : Measured; Corr : Correlation) return Result;
   function Normal_Quantile (P : Measured) return Result;
   function Normal_Quantile (P : Measured; Corr : Correlation) return Result;
end Ricemath_Conjunction.Normal_Measured;
