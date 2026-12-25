with Ricemath_Conjunction.Alfano;
with Ricemath_Conjunction.Approach;
with Ricemath_Conjunction.Encounter;
with Ricemath_Conjunction.Screen;
with Ricemath_Conjunction.Uncertain;

--  Measured overloads of the geometry and Alfano functions with several
--  outputs. Each takes the inputs flat, in the argument order of the plain
--  function (a state is rx ry rz vx vy vz, a covariance is xx xy xz yy yz zz;
--  the Alfano functions take xm zm sxx sxz szz r, then k or the threshold).
--  The slope of each output is a five-point central difference of the plain
--  function. The deviations are propagated to first order, with an optional
--  correlation matrix. A wrong number of inputs gives Invalid_Input.

generic
   type Real is digits <>;
   with package Ty is new Ricemath_Conjunction.Types (Real);
   with package Unc is new Ricemath_Conjunction.Uncertain (Real);
   with package A is new Ricemath_Conjunction.Approach (Real, Ty);
   with package En is new Ricemath_Conjunction.Encounter (Real, Ty, A);
   with package Scr is new
     Ricemath_Conjunction.Screen (Real, Ty, others => <>);
   with package Alf is new
     Ricemath_Conjunction.Alfano (Real, Ty, others => <>);
package Ricemath_Conjunction.Geometry_Measured with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   use Unc;

   Max_In  : constant := 24;
   Max_Out : constant := 9;

   type Measured_Array is array (Positive range <>) of Measured;
   type Out_Array is array (1 .. Max_Out) of Real;
   type Jacobian_Array is array (1 .. Max_Out, 1 .. Max_In) of Real;
   type Covariance_Array is array (1 .. Max_Out, 1 .. Max_Out) of Real;

   --  A failed call holds the error of the plain function. A successful call
   --  holds the outputs (Outs of them), the deviation of each, the Jacobian
   --  (Outs rows, Ins columns), the output covariance and a note, or a reason
   --  why the outputs are unavailable.
   type Multi_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Available  : Boolean := True;
            Outs, Ins  : Natural := 0;
            Value      : Out_Array := [others => 0.0];
            Std_Dev    : Out_Array := [others => 0.0];
            Jacobian   : Jacobian_Array := [others => [others => 0.0]];
            Covariance : Covariance_Array := [others => [others => 0.0]];
            Note       : Note_Kind := No_Note;
            Input      : Text;
            Reason     : Text;

         when False =>
            Err : Error;
      end case;
   end record;

   --  t, miss, speed (12 inputs).
   function Closest_Approach (In_Values : Measured_Array) return Multi_Result;
   function Closest_Approach
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   --  x, y, z axes of the encounter frame, nine numbers (12 inputs).
   function Encounter_Frame (In_Values : Measured_Array) return Multi_Result;
   function Encounter_Frame
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   --  x, y, z axes of the RTN frame, nine numbers (6 inputs).
   function Rtn_Frame (In_Values : Measured_Array) return Multi_Result;
   function Rtn_Frame
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   --  Six covariance entries (12 inputs: state, covariance).
   function Cov_Rtn_To_Inertial
     (In_Values : Measured_Array) return Multi_Result;
   function Cov_Rtn_To_Inertial
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   function Cov_Inertial_To_Rtn
     (In_Values : Measured_Array) return Multi_Result;
   function Cov_Inertial_To_Rtn
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   --  xm, zm, sxx, sxz, szz (24 inputs: two states, two covariances).
   function Encounter_Plane_Rtn
     (In_Values : Measured_Array) return Multi_Result;
   function Encounter_Plane_Rtn
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   function Encounter_Plane (In_Values : Measured_Array) return Multi_Result;
   function Encounter_Plane
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   --  Six numbers (12 inputs).
   function Relative_State_Rtn
     (In_Values : Measured_Array) return Multi_Result;
   function Relative_State_Rtn
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   --  Three numbers (12 inputs).
   function Miss_Vector_Rtn (In_Values : Measured_Array) return Multi_Result;
   function Miss_Vector_Rtn
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   --  One number (5 inputs: xm zm sxx sxz szz).
   function Mahalanobis_2D (In_Values : Measured_Array) return Multi_Result;
   function Mahalanobis_2D
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   --  Entry and exit time (9 inputs: dr, dv, axes).
   function Ellipsoid_Entry_Exit
     (In_Values : Measured_Array) return Multi_Result;
   function Ellipsoid_Entry_Exit
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   --  One number (9 inputs).
   function Ellipsoid_Duration
     (In_Values : Measured_Array) return Multi_Result;
   function Ellipsoid_Duration
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;

   --  pc and k (6 inputs: xm zm sxx sxz szz r).
   function Pc_Max_Small_Radius
     (In_Values : Measured_Array) return Multi_Result;
   function Pc_Max_Small_Radius
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   function Pc_Max_Major_Axis (In_Values : Measured_Array) return Multi_Result;
   function Pc_Max_Major_Axis
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   function Pc_Max_Orientation_Scale
     (In_Values : Measured_Array) return Multi_Result;
   function Pc_Max_Orientation_Scale
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   --  Lower and upper Pc over orientations (6 inputs).
   function Pc_Orientation_Bounds
     (In_Values : Measured_Array) return Multi_Result;
   function Pc_Orientation_Bounds
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   --  One number (7 inputs: xm zm sxx sxz szz r k).
   function Pc_Small_Radius_Scaled
     (In_Values : Measured_Array) return Multi_Result;
   function Pc_Small_Radius_Scaled
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
   --  Low and high scale (7 inputs: xm zm sxx sxz szz r threshold).
   function Pc_Dilution_Scales
     (In_Values : Measured_Array) return Multi_Result;
   function Pc_Dilution_Scales
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result;
end Ricemath_Conjunction.Geometry_Measured;
