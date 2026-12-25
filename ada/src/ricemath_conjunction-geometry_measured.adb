with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Conjunction.Geometry_Measured
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   pragma Suppress (Validity_Check);

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   type Kind is
     (K_Closest, K_Frame, K_Rtn, K_To_Inertial, K_To_Rtn, K_Plane_Rtn,
      K_Plane, K_Relative, K_Miss, K_Mahalanobis, K_Entry_Exit, K_Duration,
      K_Max_Small, K_Max_Major, K_Max_Scale, K_Bounds, K_Scaled, K_Dilution);

   subtype Geometry_Kind is Kind range K_Closest .. K_Duration;

   type Group_Array is array (Positive range <>) of Positive;

   --  Number of inputs and of outputs of each function.
   function Inputs (K : Kind) return Positive
   is (case K is
         when K_Closest | K_Frame | K_Relative | K_Miss | K_To_Inertial
            | K_To_Rtn => 12,
         when K_Rtn => 6,
         when K_Plane_Rtn | K_Plane => 24,
         when K_Mahalanobis => 5,
         when K_Entry_Exit | K_Duration => 9,
         when K_Max_Small | K_Max_Major | K_Max_Scale | K_Bounds => 6,
         when K_Scaled | K_Dilution => 7);

   function Outputs (K : Kind) return Positive
   is (case K is
         when K_Frame | K_Rtn => 9,
         when K_Plane_Rtn | K_Plane => 5,
         when K_To_Inertial | K_To_Rtn | K_Relative => 6,
         when K_Closest | K_Miss => 3,
         when K_Entry_Exit | K_Max_Small | K_Max_Major | K_Max_Scale
            | K_Bounds | K_Dilution => 2,
         when K_Mahalanobis | K_Duration | K_Scaled => 1);

   --  Sizes of the groups of inputs; the step of the difference is relative
   --  to the largest input of a group.
   function Groups (K : Kind) return Group_Array
   is (case K is
         when K_Closest | K_Frame | K_Relative | K_Miss => [3, 3, 3, 3],
         when K_Rtn => [3, 3],
         when K_To_Inertial | K_To_Rtn => [3, 3, 6],
         when K_Plane_Rtn | K_Plane => [3, 3, 3, 3, 6, 6],
         when K_Mahalanobis => [1, 1, 1, 1, 1],
         when K_Entry_Exit | K_Duration => [3, 3, 3],
         when K_Max_Small | K_Max_Major | K_Max_Scale | K_Bounds =>
           [1, 1, 1, 1, 1, 1],
         when K_Scaled | K_Dilution => [1, 1, 1, 1, 1, 1, 1]);

   --  Names of the inputs, separated by spaces.
   function Names (K : Kind) return String
   is (case K is
         when K_Closest | K_Frame | K_Relative | K_Miss =>
           "r1x r1y r1z v1x v1y v1z r2x r2y r2z v2x v2y v2z",
         when K_Rtn => "rx ry rz vx vy vz",
         when K_To_Inertial | K_To_Rtn =>
           "rx ry rz vx vy vz xx xy xz yy yz zz",
         when K_Plane_Rtn | K_Plane =>
           "r1x r1y r1z v1x v1y v1z r2x r2y r2z v2x v2y v2z "
           & "c1xx c1xy c1xz c1yy c1yz c1zz c2xx c2xy c2xz c2yy c2yz c2zz",
         when K_Mahalanobis => "xm zm sxx sxz szz",
         when K_Entry_Exit | K_Duration =>
           "dr_x dr_y dr_z dv_x dv_y dv_z a b c",
         when K_Max_Small | K_Max_Major | K_Max_Scale | K_Bounds =>
           "xm zm sxx sxz szz r",
         when K_Scaled => "xm zm sxx sxz szz r k",
         when K_Dilution => "xm zm sxx sxz szz r threshold");

   --  The Index-th word of a text of words separated by single spaces.
   function Word (S : String; Index : Positive) return String is
      First : Positive := S'First;
      Count : Positive := 1;
   begin
      for I in S'Range loop
         if S (I) = ' ' then
            if Count = Index then
               return S (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return S (First .. S'Last);
   end Word;

   type Calc_Out (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Y : Out_Array := [others => 0.0];

         when False =>
            Err : Error;
      end case;
   end record;

   function Fail (E : Error) return Calc_Out
   is ((Ok => False, Err => E));

   function State_At (X : Vec; At : Positive) return Ty.State
   is ((R => [X (At), X (At + 1), X (At + 2)],
        V => [X (At + 3), X (At + 4), X (At + 5)]));

   function Cov_At (X : Vec; At : Positive) return Ty.Cov3
   is ((XX => X (At),
        XY => X (At + 1),
        XZ => X (At + 2),
        YY => X (At + 3),
        YZ => X (At + 4),
        ZZ => X (At + 5)));

   function Vec3_At (X : Vec; At : Positive) return Ty.Vector3
   is ([X (At), X (At + 1), X (At + 2)]);

   function Frame_Out (F : Ty.Frame) return Out_Array
   is ([F.X (1), F.X (2), F.X (3), F.Y (1), F.Y (2), F.Y (3), F.Z (1),
        F.Z (2), F.Z (3)]);

   function Cov_Out (C : Ty.Cov3) return Out_Array
   is ([C.XX, C.XY, C.XZ, C.YY, C.YZ, C.ZZ, others => 0.0]);

   function Encounter_Out (E : Ty.Encounter) return Out_Array
   is ([E.XM, E.ZM, E.SXX, E.SXZ, E.SZZ, others => 0.0]);

   function Real_Calc (R : A.Real_Result) return Calc_Out
   is (if R.Ok then (Ok => True, Y => [R.Value, others => 0.0])
       else Fail (R.Err));

   function Calc_Geometry (K : Geometry_Kind; X : Vec) return Calc_Out is
   begin
      case K is
         when K_Closest =>
            declare
               R : constant A.Approach_Result :=
                 A.Closest_Approach (State_At (X, 1), State_At (X, 7));
            begin
               return
                 (if R.Ok
                  then (True, [R.Value.T, R.Value.Miss, R.Value.Speed,
                               others => 0.0])
                  else Fail (R.Err));
            end;

         when K_Frame =>
            declare
               R : constant A.Frame_Result :=
                 A.Encounter_Frame (State_At (X, 1), State_At (X, 7));
            begin
               return
                 (if R.Ok then (True, Frame_Out (R.Value)) else Fail (R.Err));
            end;

         when K_Rtn =>
            declare
               R : constant A.Frame_Result := A.Rtn_Frame (State_At (X, 1));
            begin
               return
                 (if R.Ok then (True, Frame_Out (R.Value)) else Fail (R.Err));
            end;

         when K_To_Inertial | K_To_Rtn =>
            declare
               R : constant A.Cov_Result :=
                 (if K = K_To_Inertial
                  then A.Cov_Rtn_To_Inertial (State_At (X, 1), Cov_At (X, 7))
                  else A.Cov_Inertial_To_Rtn (State_At (X, 1), Cov_At (X, 7)));
            begin
               return
                 (if R.Ok then (True, Cov_Out (R.Value)) else Fail (R.Err));
            end;

         when K_Plane_Rtn | K_Plane =>
            declare
               S1 : constant Ty.State := State_At (X, 1);
               S2 : constant Ty.State := State_At (X, 7);
               C1 : constant Ty.Cov3 := Cov_At (X, 13);
               C2 : constant Ty.Cov3 := Cov_At (X, 19);
               R  : constant A.Encounter_Result :=
                 (if K = K_Plane_Rtn
                  then A.Encounter_Plane_Rtn (S1, S2, C1, C2)
                  else En.Encounter_Plane (S1, S2, C1, C2));
            begin
               return
                 (if R.Ok then (True, Encounter_Out (R.Value))
                  else Fail (R.Err));
            end;

         when K_Relative =>
            declare
               R : constant A.State_Result :=
                 A.Relative_State_Rtn (State_At (X, 1), State_At (X, 7));
            begin
               return
                 (if R.Ok
                  then (True, [R.Value.R (1), R.Value.R (2), R.Value.R (3),
                               R.Value.V (1), R.Value.V (2), R.Value.V (3),
                               others => 0.0])
                  else Fail (R.Err));
            end;

         when K_Miss =>
            declare
               R : constant A.Vector_Result :=
                 A.Miss_Vector_Rtn (State_At (X, 1), State_At (X, 7));
            begin
               return
                 (if R.Ok
                  then (True, [R.Value (1), R.Value (2), R.Value (3),
                               others => 0.0])
                  else Fail (R.Err));
            end;

         when K_Mahalanobis =>
            return
              Real_Calc
                (A.Real_Result'
                   (declare
                      M : constant Scr.Nrm.Real_Result :=
                        Mahalanobis (X);
                    begin
                      (if M.Ok then (Ok => True, Value => M.Value)
                       else (Ok => False, Err => M.Err))));

         when K_Entry_Exit =>
            declare
               R : constant Scr.Pair_Result :=
                 Scr.Ellipsoid_Entry_Exit
                   (Vec3_At (X, 1), Vec3_At (X, 4), Vec3_At (X, 7));
            begin
               return
                 (if R.Ok then (True, [R.Value (1), R.Value (2),
                                       others => 0.0])
                  else Fail (R.Err));
            end;

         when K_Duration =>
            declare
               R : constant Scr.Nrm.Real_Result :=
                 Scr.Ellipsoid_Duration
                   (Vec3_At (X, 1), Vec3_At (X, 4), Vec3_At (X, 7));
            begin
               return
                 (if R.Ok then (True, [R.Value, others => 0.0])
                  else Fail (R.Err));
            end;
      end case;
   end Calc_Geometry;
end Ricemath_Conjunction.Geometry_Measured;
