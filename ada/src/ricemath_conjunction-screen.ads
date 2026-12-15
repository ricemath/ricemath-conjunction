with Ricemath_Conjunction.Normal;

generic
   type Real is digits <>;
   with package Ty is new Types (Real);
   with package Nrm is new Ricemath_Conjunction.Normal (Real);
package Ricemath_Conjunction.Screen with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   type Pair is array (1 .. 2) of Real;
   type Pair_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Pair;

         when False =>
            Err : Error;
      end case;
   end record;
   --  max(q1,q2)-min(Q1,Q2), q=a(1-e), Q=a(1+e), in L; containment -2*a*e.
   --  Invalid_Input: finite a>0, 0<=e<1, in argument order; No_Value: overflow.
   function Apsis_Gap (A1, E1, A2, E2 : Real) return Nrm.Real_Result;
   --  2*sqrt((d-miss)*(d+miss))/speed, or zero if miss>=d, in time units.
   --  Invalid_Input: finite miss>=0, speed>0, d>0, in order; No_Value: overflow.
   function Encounter_Duration (Miss, Speed, D : Real) return Nrm.Real_Result;
   --  Roots of sum(((dr+t*dv)/axes)^2)=1, ordered, in time units.
   --  dr and axes use L; dv uses L/time. Tangent roots are equal.
   --  Invalid_Input: finite dr, dv, then finite axes>0; No_Value:
   --  zero velocity, a miss, or a nonfinite intermediate or result.
   function Ellipsoid_Entry_Exit
     (Dr, Dv, Axes : Ty.Vector3) return Pair_Result;
   --  2*sqrt(discriminant)/A, in time units; zero for a miss or tangent.
   --  Units and errors as above, except a miss returns zero.
   function Ellipsoid_Duration
     (Dr, Dv, Axes : Ty.Vector3) return Nrm.Real_Result;
end Ricemath_Conjunction.Screen;
