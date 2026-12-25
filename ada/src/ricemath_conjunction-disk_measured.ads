with Ricemath_Conjunction.Foster;
with Ricemath_Conjunction.Gauss2;
with Ricemath_Conjunction.Normal;
with Ricemath_Conjunction.Uncertain;

--  Measured overloads of Pc_Small_Radius and Pc_Foster: one Measured per
--  input in the plain order (xm, zm, sxx, sxz, szz, r) and an optional
--  correlation matrix. The near_limit note names r when the radius is within
--  two standard deviations of zero.

generic
   type Real is digits <>;
   with package Ty is new Ricemath_Conjunction.Types (Real);
   with package Unc is new Ricemath_Conjunction.Uncertain (Real);
   with package G2 is new Ricemath_Conjunction.Gauss2 (Real, Ty);
   with package Nrm is new Ricemath_Conjunction.Normal (Real);
   with package Fst is new Ricemath_Conjunction.Foster (Real, Ty, G2, Nrm);
package Ricemath_Conjunction.Disk_Measured with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   use Unc;

   function Pc_Small_Radius
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured) return Result;
   function Pc_Small_Radius
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured; Corr : Correlation)
      return Result;

   function Pc_Foster
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured) return Result;
   function Pc_Foster
     (Xm_In, Zm_In, Sxx_In, Sxz_In, Szz_In, R : Measured; Corr : Correlation)
      return Result;
end Ricemath_Conjunction.Disk_Measured;
