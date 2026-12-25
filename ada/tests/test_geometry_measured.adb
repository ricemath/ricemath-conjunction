with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Conjunction;
with Ricemath_Conjunction.Alfano;
with Ricemath_Conjunction.Approach;
with Ricemath_Conjunction.Encounter;
with Ricemath_Conjunction.Gauss2;
with Ricemath_Conjunction.Geometry_Measured;
with Ricemath_Conjunction.Normal;
with Ricemath_Conjunction.Screen;
with Ricemath_Conjunction.Uncertain;

--  Scenario: the geometry and Alfano uncertainty forms of ada/ replay the
--  reference tables (tests/data/uncertain_geometry.tsv and
--  tests/data/uncertain_reference.tsv) and give errors in the way of the folder.
package body Test_Geometry_Measured is

   use AUnit.Assertions;
   use AUnit.Test_Cases.Registration;
   use Ricemath_Conjunction;

   package Ty is new Ricemath_Conjunction.Types (Long_Float);
   package Nrm is new Ricemath_Conjunction.Normal (Long_Float);
   package G2 is new Ricemath_Conjunction.Gauss2 (Long_Float, Ty);
   package Scr is new Ricemath_Conjunction.Screen (Long_Float, Ty, Nrm);
   package Alf is new Ricemath_Conjunction.Alfano (Long_Float, Ty, G2);
   package Apr is new Ricemath_Conjunction.Approach (Long_Float, Ty);
   package Enc is new Ricemath_Conjunction.Encounter (Long_Float, Ty, Apr);
   package Unc is new Ricemath_Conjunction.Uncertain (Long_Float);
   package Gm is new Ricemath_Conjunction.Geometry_Measured
     (Long_Float, Ty, Unc, Apr, Enc, Scr, Alf);
   use Unc;

   --  The tab-separated field N (from 1) of a line.
   function Field (L : String; N : Positive) return String is
      First : Positive := L'First;
      Count : Positive := 1;
   begin
      for I in L'Range loop
         if L (I) = ASCII.HT then
            if Count = N then
               return L (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return (if Count = N then L (First .. L'Last) else "");
   end Field;

   function Numbers (S : String) return Vec is
      Out_V : Vec (1 .. 400) := [others => 0.0];
      N     : Natural := 0;
      First : Positive := S'First;
   begin
      for I in S'First .. S'Last + 1 loop
         if I > S'Last or else S (I) = ' ' then
            if I > First then
               N := N + 1;
               Out_V (N) := Long_Float'Value (S (First .. I - 1));
            end if;
            First := I + 1;
         end if;
      end loop;
      return Out_V (1 .. N);
   end Numbers;

   --  Close to the largest entry of the reference.
   function Close (Got, Want : Vec; Tol : Long_Float) return Boolean is
      Top : Long_Float := 0.0;
   begin
      if Got'Length /= Want'Length then
         return False;
      end if;
      for W of Want loop
         Top := Long_Float'Max (Top, abs W);
      end loop;
      for I in Got'Range loop
         if abs (Got (I) - Want (I - Got'First + Want'First))
           > Tol * Top + 1.0E-300
         then
            return False;
         end if;
      end loop;
      return True;
   end Close;

   function Values (R : Gm.Multi_Result) return Vec
   is ([for I in 1 .. R.Outs => R.Value (I)]);

   function Devs (R : Gm.Multi_Result) return Vec
   is ([for I in 1 .. R.Outs => R.Std_Dev (I)]);

   function Jac (R : Gm.Multi_Result) return Vec is
      Out_V : Vec (1 .. R.Outs * R.Ins);
   begin
      for I in 1 .. R.Outs loop
         for J in 1 .. R.Ins loop
            Out_V ((I - 1) * R.Ins + J) := R.Jacobian (I, J);
         end loop;
      end loop;
      return Out_V;
   end Jac;

   function Cov (R : Gm.Multi_Result) return Vec is
      Out_V : Vec (1 .. R.Outs * R.Outs);
   begin
      for I in 1 .. R.Outs loop
         for J in 1 .. R.Outs loop
            Out_V ((I - 1) * R.Outs + J) := R.Covariance (I, J);
         end loop;
      end loop;
      return Out_V;
   end Cov;

   function Call
     (Name : String; M : Gm.Measured_Array; C : Correlation; Linked : Boolean)
      return Gm.Multi_Result
   is
   begin
      if Name = "closest_approach" then
         return (if Linked then Gm.Closest_Approach (M, C)
                 else Gm.Closest_Approach (M));
      elsif Name = "encounter_frame" then
         return (if Linked then Gm.Encounter_Frame (M, C)
                 else Gm.Encounter_Frame (M));
      elsif Name = "rtn_frame" then
         return (if Linked then Gm.Rtn_Frame (M, C) else Gm.Rtn_Frame (M));
      elsif Name = "cov_rtn_to_inertial" then
         return (if Linked then Gm.Cov_Rtn_To_Inertial (M, C)
                 else Gm.Cov_Rtn_To_Inertial (M));
      elsif Name = "cov_inertial_to_rtn" then
         return (if Linked then Gm.Cov_Inertial_To_Rtn (M, C)
                 else Gm.Cov_Inertial_To_Rtn (M));
      elsif Name = "encounter_plane_rtn" then
         return (if Linked then Gm.Encounter_Plane_Rtn (M, C)
                 else Gm.Encounter_Plane_Rtn (M));
      elsif Name = "encounter_plane" then
         return (if Linked then Gm.Encounter_Plane (M, C)
                 else Gm.Encounter_Plane (M));
      elsif Name = "relative_state_rtn" then
         return (if Linked then Gm.Relative_State_Rtn (M, C)
                 else Gm.Relative_State_Rtn (M));
      elsif Name = "miss_vector_rtn" then
         return (if Linked then Gm.Miss_Vector_Rtn (M, C)
                 else Gm.Miss_Vector_Rtn (M));
      elsif Name = "mahalanobis_2d" then
         return (if Linked then Gm.Mahalanobis_2D (M, C)
                 else Gm.Mahalanobis_2D (M));
      elsif Name = "ellipsoid_entry_exit" then
         return (if Linked then Gm.Ellipsoid_Entry_Exit (M, C)
                 else Gm.Ellipsoid_Entry_Exit (M));
      elsif Name = "ellipsoid_duration" then
         return (if Linked then Gm.Ellipsoid_Duration (M, C)
                 else Gm.Ellipsoid_Duration (M));
      elsif Name = "pc_max_small_radius" then
         return (if Linked then Gm.Pc_Max_Small_Radius (M, C)
                 else Gm.Pc_Max_Small_Radius (M));
      elsif Name = "pc_max_major_axis" then
         return (if Linked then Gm.Pc_Max_Major_Axis (M, C)
                 else Gm.Pc_Max_Major_Axis (M));
      elsif Name = "pc_max_orientation_scale" then
         return (if Linked then Gm.Pc_Max_Orientation_Scale (M, C)
                 else Gm.Pc_Max_Orientation_Scale (M));
      elsif Name = "pc_orientation_bounds" then
         return (if Linked then Gm.Pc_Orientation_Bounds (M, C)
                 else Gm.Pc_Orientation_Bounds (M));
      elsif Name = "pc_small_radius_scaled" then
         return (if Linked then Gm.Pc_Small_Radius_Scaled (M, C)
                 else Gm.Pc_Small_Radius_Scaled (M));
      elsif Name = "pc_dilution_scales" then
         return (if Linked then Gm.Pc_Dilution_Scales (M, C)
                 else Gm.Pc_Dilution_Scales (M));
      end if;
      raise Program_Error with "no Ada form for " & Name;
   end Call;

   function Measure_All (V, S : Vec) return Gm.Measured_Array
   is ([for I in V'Range => (Value => V (I), Std_Dev => S (I - V'First + S'First))]);

   function Rho_Matrix (N : Positive; Rho : Long_Float) return Correlation
   is ([for I in 1 .. N =>
          [for J in 1 .. N =>
             (if I = J then 1.0 else Rho ** abs (I - J))]]);

   Names_Seen : Natural := 0;

   --  The twelve geometry forms against tests/data/uncertain_geometry.tsv.
   procedure Test_Geometry_Replay
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_geometry.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if L'Length > 0 and then L (L'First) /= '#' then
               declare
                  Name : constant String := Field (L, 1);
                  Rho  : constant Long_Float :=
                    Long_Float'Value (Field (L, 2));
                  V    : constant Vec := Numbers (Field (L, 3));
                  S    : constant Vec := Numbers (Field (L, 4));
                  M    : constant Gm.Measured_Array := Measure_All (V, S);
                  C    : constant Correlation :=
                    Rho_Matrix (V'Length, Rho);
                  R    : constant Gm.Multi_Result :=
                    Call (Name, M, C, Rho > 0.0);
               begin
                  Assert (R.Ok and then R.Available, Name & " result");
                  Assert
                    (Close (Values (R), Numbers (Field (L, 5)), 1.0E-12),
                     Name & " value");
                  Assert
                    (Close (Jac (R), Numbers (Field (L, 6)), 1.0E-6),
                     Name & " jacobian");
                  Assert
                    (Close (Cov (R), Numbers (Field (L, 7)), 1.0E-6),
                     Name & " covariance");
                  Assert
                    (Close (Devs (R), Numbers (Field (L, 8)), 1.0E-6),
                     Name & " std_dev");
                  Rows := Rows + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows = 24, "twelve functions, two correlations");
   end Test_Geometry_Replay;

   --  The six Alfano forms against tests/data/uncertain_reference.tsv.
   procedure Check_Pc
     (Name, Variant : String; Output : Positive; Linked : Boolean)
   is
      File  : Ada.Text_IO.File_Type;
      Key   : constant String :=
        Name & (if Linked then "_propagate" else "_u");
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if L'Length > 0
              and then L (L'First) /= '#'
              and then Field (L, 1) = Key
              and then Field (L, 2) = Variant
            then
               declare
                  Row  : constant Vec := Numbers (Field (L, 3));
                  Dev  : constant Vec := Numbers (Field (L, 4));
                  Grad : constant Vec := Numbers (Field (L, 5));
                  Want : constant Vec := Numbers (Field (L, 6) & " " & Field (L, 7));
                  M    : constant Gm.Measured_Array := Measure_All (Row, Dev);
                  C    : constant Correlation :=
                    Rho_Matrix (Row'Length, 1.0);
                  R    : constant Gm.Multi_Result :=
                    Call (Name, M, C, Linked);
                  Jr   : Vec (1 .. Row'Length);
               begin
                  Assert (R.Ok and then R.Available, Name & " result");
                  for J in Jr'Range loop
                     Jr (J) := R.Jacobian (Output, J);
                  end loop;
                  Assert (Close (Jr, Grad, 1.0E-5), Name & " " & Variant & " gradient");
                  Assert
                    (Close ([R.Std_Dev (Output)], [Want (1)], 1.0E-5),
                     Name & " " & Variant & " std_dev");
                  Assert
                    (Close ([R.Value (Output)], [Want (2)], 1.0E-9),
                     Name & " " & Variant & " value");
                  Found := True;
               end;
               exit;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "no reference row " & Key & " " & Variant);
      Names_Seen := Names_Seen + 1;
   end Check_Pc;

   procedure Test_Pc_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for Linked in Boolean loop
         Check_Pc ("pc_max_small_radius", "independent/pc", 1, False);
         exit when Linked;
      end loop;
      Check_Pc ("pc_max_small_radius", "independent/k", 2, False);
      Check_Pc ("pc_max_major_axis", "independent/pc", 1, False);
      Check_Pc ("pc_max_major_axis", "independent/k", 2, False);
      Check_Pc ("pc_max_orientation_scale", "independent/pc", 1, False);
      Check_Pc ("pc_max_orientation_scale", "independent/k", 2, False);
      Check_Pc ("pc_orientation_bounds", "independent/lo", 1, False);
      Check_Pc ("pc_orientation_bounds", "independent/hi", 2, False);
      Check_Pc ("pc_dilution_scales", "independent/lo", 1, False);
      Check_Pc ("pc_dilution_scales", "independent/hi", 2, False);
      Check_Pc ("pc_max_small_radius", "linked/pc", 1, True);
      Check_Pc ("pc_orientation_bounds", "linked/hi", 2, True);
      Check_Pc ("pc_dilution_scales", "linked/lo", 1, True);
   end Test_Pc_Replay;

   --  Invalid input gives the error of the folder; the nominal value has the
   --  bits of the plain call.
   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Good : constant Vec := [7000.0, 0.0, 0.0, 0.0, 7.5, 0.0];
      None : constant Vec := [for I in 1 .. 6 => 0.0];
      Short : constant Gm.Measured_Array := [Exact (1.0)];
      Bad_Sd : constant Gm.Measured_Array :=
        [for I in 1 .. 6 => (Value => Good (I), Std_Dev => (if I = 6 then -1.0 else 0.0))];
      R1 : constant Gm.Multi_Result := Gm.Rtn_Frame (Short);
      R2 : constant Gm.Multi_Result := Gm.Rtn_Frame (Bad_Sd);
      R3 : constant Gm.Multi_Result :=
        Gm.Rtn_Frame (Measure_All (Good, None), [[1.0]]);
      R4 : constant Gm.Multi_Result :=
        Gm.Rtn_Frame (Measure_All ([0.0, 0.0, 0.0, 0.0, 7.5, 0.0], None));
      R5 : constant Gm.Multi_Result :=
        Gm.Rtn_Frame (Measure_All (Good, None));
      P  : constant Apr.Frame_Result :=
        Apr.Rtn_Frame ((R => [7000.0, 0.0, 0.0], V => [0.0, 7.5, 0.0]));
   begin
      Assert (not R1.Ok and then R1.Err.Kind = Invalid_Input, "short input");
      Assert (not R2.Ok and then R2.Err.Kind = Invalid_Input
              and then To_String (R2.Err.Name) = "std_dev", "bad std_dev");
      Assert (not R3.Ok and then To_String (R3.Err.Name) = "correlation",
              "bad correlation");
      Assert (not R4.Ok and then R4.Err.Kind = No_Value, "plain error");
      Assert (R5.Ok and then P.Ok and then R5.Value (1) = P.Value.X (1)
              and then R5.Value (5) = P.Value.Y (2), "nominal bits");
      for I in 1 .. 9 loop
         Assert (R5.Std_Dev (I) = 0.0, "zero deviation");
      end loop;
   end Test_Errors;

   overriding procedure Register_Tests (T : in out Geometry_Case) is
   begin
      Register_Routine
        (T, Test_Geometry_Replay'Access, "geometry forms replay");
      Register_Routine (T, Test_Pc_Replay'Access, "alfano forms replay");
      Register_Routine (T, Test_Errors'Access, "geometry form errors");
   end Register_Tests;

   overriding function Name (T : Geometry_Case) return AUnit.Message_String
   is (AUnit.Format ("Geometry measured"));

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Geometry_Case);
      return Result;
   end Suite;

end Test_Geometry_Measured;
