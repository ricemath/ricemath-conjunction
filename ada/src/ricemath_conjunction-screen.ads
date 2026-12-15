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
   --  max(q1,q2)-min(Q1,Q2), q=a(1-e), Q=a(1+e), in length units L.
   --  Containment uses -2*a*e to avoid cancellation.
   --  Errors: Invalid_Input a1, e1, a2, e2 in order: finite a>0,
   --  finite 0<=e<1; No_Value for a nonfinite result.
   function Apsis_Gap (A1, E1, A2, E2 : Real) return Nrm.Real_Result;
   --  2*sqrt((d-miss)*(d+miss))/speed in time units; zero if miss>=d.
   --  Lengths use L; speed uses L/time. Errors: Invalid_Input miss
   --  (finite, >=0), speed, d (finite, >0), in order; No_Value on overflow.
   function Encounter_Duration
     (Miss, Speed, D : Real) return Nrm.Real_Result;
   --  Roots of sum(((dr+t*dv)/axes)^2)=1, ordered, in time units.
   --  dr and axes use L; dv uses L/time. A tangent has equal roots.
   --  Errors: Invalid_Input dr, dv (finite), axes (finite, >0), in order;
   --  No_Value for zero velocity, a miss, or a nonfinite intermediate.
   function Ellipsoid_Entry_Exit
     (Dr, Dv, Axes : Ty.Vector3) return Pair_Result;
   --  2*sqrt(discriminant)/A in time units; zero for a miss or tangent.
   --  Units and errors as above, except a miss is a value, not an error.
   function Ellipsoid_Duration
     (Dr, Dv, Axes : Ty.Vector3) return Nrm.Real_Result;
end Ricemath_Conjunction.Screen;
