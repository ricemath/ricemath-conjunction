--  Linear encounter and epoch RTN geometry. Positions use L, velocities L/t.

generic
   type Real is digits <>;
   with package Ty is new Types (Real);
package Ricemath_Conjunction.Approach with
    SPARK_Mode =>
      Off  --  Floating point arithmetic is outside the proof model.
is
   type Real_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Err : Error;
      end case;
   end record;
   type Vector_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Ty.Vector3;

         when False =>
            Err : Error;
      end case;
   end record;
   type State_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Ty.State;

         when False =>
            Err : Error;
      end case;
   end record;
   type Cov_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Ty.Cov3;

         when False =>
            Err : Error;
      end case;
   end record;
   type Approach_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Ty.Approach;

         when False =>
            Err : Error;
      end case;
   end record;
   type Frame_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Ty.Frame;

         when False =>
            Err : Error;
      end case;
   end record;
   type Encounter_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Ty.Encounter;

         when False =>
            Err : Error;
      end case;
   end record;
   --  t = -dot(dr, dv/|dv|)/|dv|; miss = |dr cross (dv/|dv|)|.
   --  Results use t, L, L/t. Invalid_Input checks s1 then s2 for finiteness.
   --  No_Value: zero relative speed or nonfinite result.
   function Closest_Approach (S1, S2 : Ty.State) return Approach_Result;
   --  y = unit(dv), z = unit(dr cross y), x = y cross z (unitless).
   --  At zero miss, x projects the first least aligned Cartesian axis.
   --  Errors: as Closest_Approach; nonfinite cross product gives No_Value.
   function Encounter_Frame (S1, S2 : Ty.State) return Frame_Result;
   --  x = unit(r), z = unit(r cross v), y = z cross x (unitless).
   --  Scale inputs before crossing. Invalid_Input names s for nonfinite input.
   --  No_Value: zero position, zero angular momentum, or nonfinite result.
   function Rtn_Frame (S : Ty.State) return Frame_Result;
   --  F^T C F in L^2, with F the RTN rows. Invalid_Input checks s then c
   --  (finite entries, nonnegative variances). No_Value: undefined axes or
   --  overflow.
   function Cov_Rtn_To_Inertial (S : Ty.State; C : Ty.Cov3) return Cov_Result;
   --  F C F^T in L^2. Errors: same as Cov_Rtn_To_Inertial.
   function Cov_Inertial_To_Rtn (S : Ty.State; C : Ty.Cov3) return Cov_Result;
   --  Rotate each covariance by its own RTN frame, then project onto the
   --  encounter plane. Miss uses L, covariance L^2. Invalid_Input checks
   --  s1 then s2, then rotations (c) and projection (c1, c2).
   --  No_Value: undefined frames, equal velocities, nonfinite results.
   function Encounter_Plane_Rtn
     (S1, S2 : Ty.State; C1, C2 : Ty.Cov3) return Encounter_Result;
   --  F1 dr and F1 dv in L and L/t, without rotating-frame correction.
   --  Invalid_Input checks s1 then s2; No_Value: undefined axes/overflow.
   function Relative_State_Rtn (S1, S2 : Ty.State) return State_Result;
   --  F1 (dr + t dv) at closest approach, in L.
   --  Errors: Relative_State_Rtn and Closest_Approach, in that order.
   function Miss_Vector_Rtn (S1, S2 : Ty.State) return Vector_Result;
   --  Shared projection for the Encounter package: xm = miss, zm = 0;
   --  sxx, sxz, szz = a^T C1 b + a^T C2 b, with nine ordered products.
   --  Units: L and L^2. Invalid_Input checks s1, s2, c1, c2 (finite,
   --  nonnegative diagonals and 2x2 minors); No_Value: geometry/overflow.
   function Project_Plane
     (S1, S2 : Ty.State; C1, C2 : Ty.Cov3) return Encounter_Result;
   --  Scaled Euclidean norm, in the input unit. Nonfinite inputs propagate.
   function Norm (V : Ty.Vector3) return Real;
end Ricemath_Conjunction.Approach;
