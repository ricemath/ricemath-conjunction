with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Conjunction.Geometry_Measured
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   pragma Suppress (Validity_Check);

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   type Kind is
     (K_Closest,
      K_Frame,
      K_Rtn,
      K_To_Inertial,
      K_To_Rtn,
      K_Plane_Rtn,
      K_Plane,
      K_Relative,
      K_Miss,
      K_Mahalanobis,
      K_Entry_Exit,
      K_Duration,
      K_Max_Small,
      K_Max_Major,
      K_Max_Scale,
      K_Bounds,
      K_Scaled,
      K_Dilution);

   subtype Geometry_Kind is Kind range K_Closest .. K_Duration;

   type Group_Array is array (Positive range <>) of Positive;

   --  Number of inputs and of outputs of each function.
   function Inputs (K : Kind) return Positive
   is (case K is
         when K_Closest
            | K_Frame
            | K_Relative
            | K_Miss
            | K_To_Inertial
            | K_To_Rtn                                           => 12,
         when K_Rtn                                              => 6,
         when K_Plane_Rtn | K_Plane                              => 24,
         when K_Mahalanobis                                      => 5,
         when K_Entry_Exit | K_Duration                          => 9,
         when K_Max_Small | K_Max_Major | K_Max_Scale | K_Bounds => 6,
         when K_Scaled | K_Dilution                              => 7);

   function Outputs (K : Kind) return Positive
   is (case K is
         when K_Frame | K_Rtn                       => 9,
         when K_Plane_Rtn | K_Plane                 => 5,
         when K_To_Inertial | K_To_Rtn | K_Relative => 6,
         when K_Closest | K_Miss                    => 3,
         when K_Entry_Exit
            | K_Max_Small
            | K_Max_Major
            | K_Max_Scale
            | K_Bounds
            | K_Dilution                            => 2,
         when K_Mahalanobis | K_Duration | K_Scaled => 1);

   --  Sizes of the groups of inputs; the step of the difference is relative
   --  to the largest input of a group.
   function Groups (K : Kind) return Group_Array
   is (case K is
         when K_Closest | K_Frame | K_Relative | K_Miss          =>
           [3, 3, 3, 3],
         when K_Rtn                                              => [3, 3],
         when K_To_Inertial | K_To_Rtn                           => [3, 3, 6],
         when K_Plane_Rtn | K_Plane                              =>
           [3, 3, 3, 3, 6, 6],
         when K_Mahalanobis                                      =>
           [1, 1, 1, 1, 1],
         when K_Entry_Exit | K_Duration                          => [3, 3, 3],
         when K_Max_Small | K_Max_Major | K_Max_Scale | K_Bounds =>
           [1, 1, 1, 1, 1, 1],
         when K_Scaled | K_Dilution                              =>
           [1, 1, 1, 1, 1, 1, 1]);

   --  Names of the inputs, separated by spaces.
   function Names (K : Kind) return String
   is (case K is
         when K_Closest | K_Frame | K_Relative | K_Miss          =>
           "r1x r1y r1z v1x v1y v1z r2x r2y r2z v2x v2y v2z",
         when K_Rtn                                              =>
           "rx ry rz vx vy vz",
         when K_To_Inertial | K_To_Rtn                           =>
           "rx ry rz vx vy vz xx xy xz yy yz zz",
         when K_Plane_Rtn | K_Plane                              =>
           "r1x r1y r1z v1x v1y v1z r2x r2y r2z v2x v2y v2z "
           & "c1xx c1xy c1xz c1yy c1yz c1zz c2xx c2xy c2xz c2yy c2yz c2zz",
         when K_Mahalanobis                                      =>
           "xm zm sxx sxz szz",
         when K_Entry_Exit | K_Duration                          =>
           "dr_x dr_y dr_z dv_x dv_y dv_z a b c",
         when K_Max_Small | K_Max_Major | K_Max_Scale | K_Bounds =>
           "xm zm sxx sxz szz r",
         when K_Scaled                                           =>
           "xm zm sxx sxz szz r k",
         when K_Dilution                                         =>
           "xm zm sxx sxz szz r threshold");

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

   function State_At (X : Vec; Pos : Positive) return Ty.State
   is ((R => [X (Pos), X (Pos + 1), X (Pos + 2)],
        V => [X (Pos + 3), X (Pos + 4), X (Pos + 5)]));

   function Cov_At (X : Vec; Pos : Positive) return Ty.Cov3
   is ((XX => X (Pos),
        XY => X (Pos + 1),
        XZ => X (Pos + 2),
        YY => X (Pos + 3),
        YZ => X (Pos + 4),
        ZZ => X (Pos + 5)));

   function Vec3_At (X : Vec; Pos : Positive) return Ty.Vector3
   is ([X (Pos), X (Pos + 1), X (Pos + 2)]);

   function Frame_Out (F : Ty.Frame) return Out_Array
   is ([F.X (1),
        F.X (2),
        F.X (3),
        F.Y (1),
        F.Y (2),
        F.Y (3),
        F.Z (1),
        F.Z (2),
        F.Z (3)]);

   function Cov_Out (C : Ty.Cov3) return Out_Array
   is ([C.XX, C.XY, C.XZ, C.YY, C.YZ, C.ZZ, others => 0.0]);

   function Encounter_Out (E : Ty.Encounter) return Out_Array
   is ([E.XM, E.ZM, E.SXX, E.SXZ, E.SZZ, others => 0.0]);

   function Encounter_At (X : Vec) return Ty.Encounter
   is ((XM => X (1), ZM => X (2), SXX => X (3), SXZ => X (4), SZZ => X (5)));

   function Calc_Ellipsoid (K : Geometry_Kind; X : Vec) return Calc_Out is
   begin
      case K is
         when K_Mahalanobis =>
            declare
               R : constant Alf.G.Real_Result :=
                 Alf.G.Mahalanobis_2D (Encounter_At (X));
            begin
               return
                 (if R.Ok
                  then (True, [R.Value, others => 0.0])
                  else Fail (R.Err));
            end;

         when K_Entry_Exit  =>
            declare
               R : constant Scr.Pair_Result :=
                 Scr.Ellipsoid_Entry_Exit
                   (Vec3_At (X, 1), Vec3_At (X, 4), Vec3_At (X, 7));
            begin
               return
                 (if R.Ok
                  then (True, [R.Value (1), R.Value (2), others => 0.0])
                  else Fail (R.Err));
            end;

         when others        =>
            --  K_Duration
            declare
               R : constant Scr.Nrm.Real_Result :=
                 Scr.Ellipsoid_Duration
                   (Vec3_At (X, 1), Vec3_At (X, 4), Vec3_At (X, 7));
            begin
               return
                 (if R.Ok
                  then (True, [R.Value, others => 0.0])
                  else Fail (R.Err));
            end;
      end case;
   end Calc_Ellipsoid;

   function Calc_Geometry (K : Geometry_Kind; X : Vec) return Calc_Out is
   begin
      case K is
         when K_Closest                                 =>
            declare
               R : constant A.Approach_Result :=
                 A.Closest_Approach (State_At (X, 1), State_At (X, 7));
            begin
               return
                 (if R.Ok
                  then
                    (True,
                     [R.Value.T, R.Value.Miss, R.Value.Speed, others => 0.0])
                  else Fail (R.Err));
            end;

         when K_Frame                                   =>
            declare
               R : constant A.Frame_Result :=
                 A.Encounter_Frame (State_At (X, 1), State_At (X, 7));
            begin
               return
                 (if R.Ok then (True, Frame_Out (R.Value)) else Fail (R.Err));
            end;

         when K_Rtn                                     =>
            declare
               R : constant A.Frame_Result := A.Rtn_Frame (State_At (X, 1));
            begin
               return
                 (if R.Ok then (True, Frame_Out (R.Value)) else Fail (R.Err));
            end;

         when K_To_Inertial | K_To_Rtn                  =>
            declare
               R : constant A.Cov_Result :=
                 (if K = K_To_Inertial
                  then A.Cov_Rtn_To_Inertial (State_At (X, 1), Cov_At (X, 7))
                  else A.Cov_Inertial_To_Rtn (State_At (X, 1), Cov_At (X, 7)));
            begin
               return
                 (if R.Ok then (True, Cov_Out (R.Value)) else Fail (R.Err));
            end;

         when K_Plane_Rtn | K_Plane                     =>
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
                 (if R.Ok
                  then (True, Encounter_Out (R.Value))
                  else Fail (R.Err));
            end;

         when K_Relative                                =>
            declare
               R : constant A.State_Result :=
                 A.Relative_State_Rtn (State_At (X, 1), State_At (X, 7));
            begin
               return
                 (if R.Ok
                  then
                    (True,
                     [R.Value.R (1),
                      R.Value.R (2),
                      R.Value.R (3),
                      R.Value.V (1),
                      R.Value.V (2),
                      R.Value.V (3),
                      others => 0.0])
                  else Fail (R.Err));
            end;

         when K_Miss                                    =>
            declare
               R : constant A.Vector_Result :=
                 A.Miss_Vector_Rtn (State_At (X, 1), State_At (X, 7));
            begin
               return
                 (if R.Ok
                  then
                    (True,
                     [R.Value (1), R.Value (2), R.Value (3), others => 0.0])
                  else Fail (R.Err));
            end;

         when K_Mahalanobis | K_Entry_Exit | K_Duration =>
            return Calc_Ellipsoid (K, X);
      end case;
   end Calc_Geometry;

   function Pc_Max_Out (R : Alf.Pc_Max_Result) return Calc_Out
   is (if R.Ok
       then (True, [R.Value.Pc, R.Value.K, others => 0.0])
       else Fail (R.Err));

   function Pair_Out (R : Alf.Pair_Result) return Calc_Out
   is (if R.Ok
       then (True, [R.Value (1), R.Value (2), others => 0.0])
       else Fail (R.Err));

   function Calc_Pc (K : Kind; X : Vec) return Calc_Out is
      E : constant Ty.Encounter := Encounter_At (X);
   begin
      case K is
         when K_Max_Small   =>
            return Pc_Max_Out (Alf.Pc_Max_Small_Radius (E, X (6)));

         when K_Max_Major   =>
            return Pc_Max_Out (Alf.Pc_Max_Major_Axis (E, X (6)));

         when K_Max_Scale   =>
            return Pc_Max_Out (Alf.Pc_Max_Orientation_Scale (E, X (6)));

         when K_Bounds      =>
            return Pair_Out (Alf.Pc_Orientation_Bounds (E, X (6)));

         when K_Scaled      =>
            declare
               R : constant Alf.Real_Result :=
                 Alf.Pc_Small_Radius_Scaled (E, X (6), X (7));
            begin
               return
                 (if R.Ok
                  then (True, [R.Value, others => 0.0])
                  else Fail (R.Err));
            end;

         when K_Dilution    =>
            return Pair_Out (Alf.Pc_Dilution_Scales (E, X (6), X (7)));

         when Geometry_Kind =>
            return Calc_Geometry (K, X);
      end case;
   end Calc_Pc;

   function Calc (K : Kind; X : Vec) return Calc_Out
   is (Calc_Pc (K, X));

   function Finite (X : Real) return Boolean
   is (abs X <= Real'Last);

   --  Scale of the step of input I: the largest input of its group.
   function Scale (K : Kind; X : Vec; I : Positive) return Real is
      Start : Positive := 1;
      Best  : Real := 0.0;
   begin
      for Size of Groups (K) loop
         if I < Start + Size then
            for J in Start .. Start + Size - 1 loop
               Best := Real'Max (Best, abs X (J));
            end loop;
            exit;
         end if;
         Start := Start + Size;
      end loop;
      return (if Best > 0.0 and then Finite (Best) then Best else 1.0);
   end Scale;

   function Shifted (X : Vec; I : Positive; D : Real) return Vec is
      Y : Vec := X;
   begin
      Y (I) := Y (I) + D;
      return Y;
   end Shifted;

   Stencil_Text : constant String :=
     "no finite derivative: the difference stencil leaves the domain";

   function Unavailable_Multi (Why : String) return Multi_Result
   is (Ok => True, Available => False, Reason => To_Text (Why), others => <>);

   --  The result before any note of the geometry: nominal, slopes, deviations.
   function Core (K : Kind; X, S : Vec; C : Correlation) return Multi_Result is
      N      : constant Positive := Inputs (K);
      M      : constant Positive := Outputs (K);
      Nom    : constant Calc_Out := Calc (K, X);
      Step   : constant Real := (if Real'Digits >= 15 then 1.0E-6 else 1.0E-3);
      R      : Multi_Result (True);
      Frozen : Boolean := False;
   begin
      if not Nom.Ok then
         return (Ok => False, Err => Nom.Err);
      end if;
      R.Outs := M;
      R.Ins := N;
      R.Value := Nom.Y;
      Frozen := K = K_Duration and then Nom.Y (1) = 0.0;
      if Frozen then
         R.Note := Near_Limit;
         R.Input := To_Text ("miss");
      else
         for I in 1 .. N loop
            declare
               H  : constant Real := Step * Scale (K, X, I);
               P1 : constant Calc_Out := Calc (K, Shifted (X, I, H));
               M1 : constant Calc_Out := Calc (K, Shifted (X, I, -H));
               P2 : constant Calc_Out := Calc (K, Shifted (X, I, 2.0 * H));
               M2 : constant Calc_Out := Calc (K, Shifted (X, I, -2.0 * H));
            begin
               if not (P1.Ok and then M1.Ok and then P2.Ok and then M2.Ok) then
                  return Unavailable_Multi (Stencil_Text);
               end if;
               for J in 1 .. M loop
                  R.Jacobian (J, I) :=
                    (8.0 * (P1.Y (J) - M1.Y (J)) - (P2.Y (J) - M2.Y (J)))
                    / (12.0 * H);
               end loop;
            end;
            if S (I) > 0.0 and then R.Note = No_Note then
               declare
                  Up : constant Calc_Out :=
                    Calc (K, Shifted (X, I, 2.0 * S (I)));
                  Dn : constant Calc_Out :=
                    Calc (K, Shifted (X, I, -2.0 * S (I)));
               begin
                  if not (Up.Ok and then Dn.Ok) then
                     R.Note := Near_Limit;
                     R.Input := To_Text (Word (Names (K), I));
                  end if;
               end;
            end if;
         end loop;
      end if;
      for A1 in 1 .. M loop
         for B1 in 1 .. M loop
            declare
               Sum : Real := 0.0;
            begin
               for I in 1 .. N loop
                  for J in 1 .. N loop
                     Sum :=
                       Sum
                       + R.Jacobian (A1, I)
                         * R.Jacobian (B1, J)
                         * S (I)
                         * S (J)
                         * C (C'First (1) + I - 1, C'First (2) + J - 1);
                  end loop;
               end loop;
               R.Covariance (A1, B1) := Sum;
            end;
         end loop;
         if not Finite (R.Covariance (A1, A1)) then
            return Unavailable_Multi ("an input has no finite derivative");
         end if;
         R.Std_Dev (A1) := Fn.Sqrt (Real'Max (R.Covariance (A1, A1), 0.0));
      end loop;
      return R;
   end Core;

   --  Note near_limit when the miss is not above two deviations.
   function With_Miss_Note
     (R : Multi_Result; Miss, Dev : Real) return Multi_Result
   is
      Out_R : Multi_Result := R;
   begin
      if Out_R.Ok
        and then Out_R.Available
        and then Out_R.Note = No_Note
        and then (Miss = 0.0 or else Miss <= 2.0 * Dev)
      then
         Out_R.Note := Near_Limit;
         Out_R.Input := To_Text ("miss");
      end if;
      return Out_R;
   end With_Miss_Note;

   function Post
     (K : Kind; R : Multi_Result; X, S : Vec; C : Correlation)
      return Multi_Result is
   begin
      if not R.Ok or else not R.Available then
         return R;
      end if;
      case K is
         when K_Closest                       =>
            return With_Miss_Note (R, R.Value (2), R.Std_Dev (2));

         when K_Frame | K_Plane_Rtn | K_Plane =>
            declare
               Sub : constant Correlation (1 .. 12, 1 .. 12) :=
                 [for I in 1 .. 12 =>
                    [for J in 1 .. 12 =>
                       C (C'First (1) + I - 1, C'First (2) + J - 1)]];
               Cl  : constant Multi_Result :=
                 Core (K_Closest, X (1 .. 12), S (1 .. 12), Sub);
            begin
               if not Cl.Ok then
                  return (Ok => False, Err => Cl.Err);
               elsif not Cl.Available then
                  return Cl;
               elsif Cl.Value (2) = 0.0 then
                  return
                    Unavailable_Multi
                      ("the miss is zero: the encounter x axis has no slope");
               end if;
               return With_Miss_Note (R, Cl.Value (2), Cl.Std_Dev (2));
            end;

         when K_Mahalanobis                   =>
            declare
               Out_R : Multi_Result := R;
            begin
               if Out_R.Note = No_Note and then Out_R.Value (1) = 0.0 then
                  Out_R.Note := Near_Limit;
                  Out_R.Input := To_Text ("xm");
               end if;
               return Out_R;
            end;

         when others                          =>
            return R;
      end case;
   end Post;

   function Run
     (K : Kind; In_Values : Measured_Array; C : Correlation)
      return Multi_Result
   is
      N : constant Positive := Inputs (K);
   begin
      if In_Values'Length /= N then
         return
           (Ok  => False,
            Err => Invalid ("values", "must have one entry per input"));
      end if;
      declare
         X   : constant Vec :=
           [for I in 1 .. N => In_Values (In_Values'First + I - 1).Value];
         S   : constant Vec :=
           [for I in 1 .. N => In_Values (In_Values'First + I - 1).Std_Dev];
         Bad : constant Natural := First_Bad_Std_Dev (S);
      begin
         if Bad /= 0 then
            return
              (Ok  => False,
               Err => Bad_Std_Dev (To_Text (Word (Names (K), Bad))));
         elsif Correlation_Problem (C, N) /= "" then
            return
              (Ok  => False,
               Err => Invalid ("correlation", Correlation_Problem (C, N)));
         end if;
         return Post (K, Core (K, X, S, C), X, S, C);
      end;
   end Run;

   function Closest_Approach (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Closest, In_Values, Identity (Inputs (K_Closest))));

   function Closest_Approach
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Closest, In_Values, Corr));

   function Encounter_Frame (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Frame, In_Values, Identity (Inputs (K_Frame))));

   function Encounter_Frame
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Frame, In_Values, Corr));

   function Rtn_Frame (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Rtn, In_Values, Identity (Inputs (K_Rtn))));

   function Rtn_Frame
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Rtn, In_Values, Corr));

   function Cov_Rtn_To_Inertial
     (In_Values : Measured_Array) return Multi_Result
   is (Run (K_To_Inertial, In_Values, Identity (Inputs (K_To_Inertial))));

   function Cov_Rtn_To_Inertial
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_To_Inertial, In_Values, Corr));

   function Cov_Inertial_To_Rtn
     (In_Values : Measured_Array) return Multi_Result
   is (Run (K_To_Rtn, In_Values, Identity (Inputs (K_To_Rtn))));

   function Cov_Inertial_To_Rtn
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_To_Rtn, In_Values, Corr));

   function Encounter_Plane_Rtn
     (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Plane_Rtn, In_Values, Identity (Inputs (K_Plane_Rtn))));

   function Encounter_Plane_Rtn
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Plane_Rtn, In_Values, Corr));

   function Encounter_Plane (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Plane, In_Values, Identity (Inputs (K_Plane))));

   function Encounter_Plane
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Plane, In_Values, Corr));

   function Relative_State_Rtn (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Relative, In_Values, Identity (Inputs (K_Relative))));

   function Relative_State_Rtn
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Relative, In_Values, Corr));

   function Miss_Vector_Rtn (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Miss, In_Values, Identity (Inputs (K_Miss))));

   function Miss_Vector_Rtn
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Miss, In_Values, Corr));

   function Mahalanobis_2D (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Mahalanobis, In_Values, Identity (Inputs (K_Mahalanobis))));

   function Mahalanobis_2D
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Mahalanobis, In_Values, Corr));

   function Ellipsoid_Entry_Exit
     (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Entry_Exit, In_Values, Identity (Inputs (K_Entry_Exit))));

   function Ellipsoid_Entry_Exit
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Entry_Exit, In_Values, Corr));

   function Ellipsoid_Duration (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Duration, In_Values, Identity (Inputs (K_Duration))));

   function Ellipsoid_Duration
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Duration, In_Values, Corr));

   function Pc_Max_Small_Radius
     (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Max_Small, In_Values, Identity (Inputs (K_Max_Small))));

   function Pc_Max_Small_Radius
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Max_Small, In_Values, Corr));

   function Pc_Max_Major_Axis (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Max_Major, In_Values, Identity (Inputs (K_Max_Major))));

   function Pc_Max_Major_Axis
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Max_Major, In_Values, Corr));

   function Pc_Max_Orientation_Scale
     (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Max_Scale, In_Values, Identity (Inputs (K_Max_Scale))));

   function Pc_Max_Orientation_Scale
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Max_Scale, In_Values, Corr));

   function Pc_Orientation_Bounds
     (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Bounds, In_Values, Identity (Inputs (K_Bounds))));

   function Pc_Orientation_Bounds
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Bounds, In_Values, Corr));

   function Pc_Small_Radius_Scaled
     (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Scaled, In_Values, Identity (Inputs (K_Scaled))));

   function Pc_Small_Radius_Scaled
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Scaled, In_Values, Corr));

   function Pc_Dilution_Scales (In_Values : Measured_Array) return Multi_Result
   is (Run (K_Dilution, In_Values, Identity (Inputs (K_Dilution))));

   function Pc_Dilution_Scales
     (In_Values : Measured_Array; Corr : Correlation) return Multi_Result
   is (Run (K_Dilution, In_Values, Corr));
end Ricemath_Conjunction.Geometry_Measured;
