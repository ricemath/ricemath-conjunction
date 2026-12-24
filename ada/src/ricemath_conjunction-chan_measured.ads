with Ricemath_Conjunction.Chan;
with Ricemath_Conjunction.Uncertain;

--  Measured overload of Pc_Chan: one Measured per input in the plain order
--  (xm, zm, sxx, sxz, szz, r) and an optional correlation matrix. The
--  near_limit note names xm when the miss is within two standard deviations
--  of zero.

generic
   type Real is digits <>;
   with package Ty is new Ricemath_Conjunction.Types (Real);
   with package Unc is new Ricemath_Conjunction.Uncertain (Real);
   with package Chn is new Ricemath_Conjunction.Chan (Real, Ty);
package Ricemath_Conjunction.Chan_Measured with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   use Unc;

   function Pc_Chan
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured) return Result;
   function Pc_Chan
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured;
      Corr : Correlation) return Result;
end Ricemath_Conjunction.Chan_Measured;
