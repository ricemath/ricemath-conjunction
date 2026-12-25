with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Conjunction;
with Ricemath_Conjunction.Chan;
with Ricemath_Conjunction.Chan_Measured;
with Ricemath_Conjunction.Disk_Measured;
with Ricemath_Conjunction.Foster;
with Ricemath_Conjunction.Gauss2;
with Ricemath_Conjunction.Normal;
with Ricemath_Conjunction.Plane_Measured;
with Ricemath_Conjunction.Square;
with Ricemath_Conjunction.Normal_Measured;
with Ricemath_Conjunction.Screen;
with Ricemath_Conjunction.Screen_Measured;
with Ricemath_Conjunction.Uncertain;

package body Test_Uncertain is

   use AUnit.Assertions;
   use AUnit.Test_Cases.Registration;
   use Ricemath_Conjunction;

   package Ty is new Ricemath_Conjunction.Types (Long_Float);
   package Nrm is new Ricemath_Conjunction.Normal (Long_Float);
   package Scr is new Ricemath_Conjunction.Screen (Long_Float, Ty, Nrm);
   package Unc is new Ricemath_Conjunction.Uncertain (Long_Float);
   package Nm is new Ricemath_Conjunction.Normal_Measured
     (Long_Float, Unc, Nrm);
   package Sm is new Ricemath_Conjunction.Screen_Measured
     (Long_Float, Unc, Scr);
   package Chn is new Ricemath_Conjunction.Chan (Long_Float, Ty);
   package Cm is new Ricemath_Conjunction.Chan_Measured
     (Long_Float, Ty, Unc, Chn);
   package G2 is new Ricemath_Conjunction.Gauss2 (Long_Float, Ty);
   package Fst is new Ricemath_Conjunction.Foster (Long_Float, Ty, G2, Nrm);
   package Dm is new Ricemath_Conjunction.Disk_Measured
     (Long_Float, Ty, Unc, G2, Nrm, Fst);
   package Sqr is new Ricemath_Conjunction.Square (Long_Float, Ty, G2, Nrm);
   package Pm is new Ricemath_Conjunction.Plane_Measured
     (Long_Float, Ty, Unc, G2, Nrm, Sqr);
   --  Plain and measured calls side by side, without qualification.
   use Nrm, Nm, Scr, Sm, Unc, Cm, Dm, Pm;

   function Has (Text, Part : String) return Boolean
   is (Ada.Strings.Fixed.Index (Text, Part) > 0);

   function Close (A, B, Tol : Long_Float) return Boolean
   is (abs (A - B) <= Tol * (1.0 + abs B));

   --  The plain calls compile unchanged; the nominal value has the same bits.
   procedure Test_Plain (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      P : constant Nrm.Real_Result := Normal_Interval (-1.0, 2.0);
      M : constant Result := Normal_Interval (Exact (-1.0), Exact (2.0));
      D : constant Nrm.Real_Result := Scr.Encounter_Duration (1.0, 7.0, 3.0);
      N : constant Result :=
        Encounter_Duration (Exact (1.0), Exact (7.0), Exact (3.0));
   begin
      Assert (P.Ok and then M.Ok and then M.Value = P.Value, "interval bits");
      Assert (M.Std_Dev = 0.0, "exact gives zero deviation");
      Assert (N.Ok and then D.Ok and then N.Value = D.Value, "duration bits");
   end Test_Plain;

   --  Gradients against central differences of the plain function.
   procedure Test_Gradients (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      H : constant Long_Float := 1.0E-6;
      function F (X : Long_Float) return Long_Float
      is (Normal_Centred (0.3, X).Value);
      M : constant Result := Normal_Centred (Exact (0.3), Measure (1.2, 0.1));
      U : constant Result := Normal_Upper_Quantile (Measure (0.2, 0.01));
      W : constant Result := Normal_Quantile (Measure (0.2, 0.01));
      Q : constant Result := Normal_Upper_Tail (Measure (0.7, 0.1));
      A : constant Result :=
        Apsis_Gap
          (Measure (7000.0, 1.0), Measure (0.1, 0.001),
           Measure (7100.0, 1.0), Measure (0.05, 0.001));
      E : constant Result :=
        Encounter_Duration
          (Measure (1.0, 0.01), Measure (7.0, 0.1), Measure (3.0, 0.01));
      function Fd (G : Long_Float; Lo, Hi : Long_Float) return Boolean
      is (Close (G, (Hi - Lo) / (2.0 * H), 1.0E-5));
   begin
      Assert (M.Ok and then Fd (M.Gradient (2), F (1.2 - H), F (1.2 + H)),
              "centred half gradient");
      Assert
        (U.Ok
         and then Fd
           (U.Gradient (1),
            Nrm.Normal_Upper_Quantile (0.2 - H).Value,
            Nrm.Normal_Upper_Quantile (0.2 + H).Value),
         "upper quantile gradient");
      Assert
        (W.Ok
         and then Fd
           (W.Gradient (1),
            Nrm.Normal_Quantile (0.2 - H).Value,
            Nrm.Normal_Quantile (0.2 + H).Value),
         "quantile gradient");
      Assert
        (Q.Ok
         and then Fd
           (Q.Gradient (1),
            Nrm.Normal_Upper_Tail (0.7 - H).Value,
            Nrm.Normal_Upper_Tail (0.7 + H).Value),
         "tail gradient");
      Assert
        (A.Ok
         and then Fd
           (A.Gradient (2),
            Scr.Apsis_Gap (7000.0, 0.1 - H, 7100.0, 0.05).Value,
            Scr.Apsis_Gap (7000.0, 0.1 + H, 7100.0, 0.05).Value),
         "apsis gap gradient in e1");
      Assert
        (E.Ok
         and then Fd
           (E.Gradient (1),
            Scr.Encounter_Duration (1.0 - H, 7.0, 3.0).Value,
            Scr.Encounter_Duration (1.0 + H, 7.0, 3.0).Value),
         "duration gradient in miss");
      Assert
        (E.Ok
         and then Fd
           (E.Gradient (3),
            Scr.Encounter_Duration (1.0, 7.0, 3.0 - H).Value,
            Scr.Encounter_Duration (1.0, 7.0, 3.0 + H).Value),
         "duration gradient in d");
   end Test_Gradients;

   procedure Test_Correlation (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Lo : constant Measured := Measure (-1.0, 0.2);
      Hi : constant Measured := Measure (1.0, 0.3);
      Same : constant Result := Normal_Interval (Lo, Hi);
      Id   : constant Result := Normal_Interval (Lo, Hi, Identity (2));
      Full : constant Result :=
        Normal_Interval (Lo, Hi, [[1.0, 1.0], [1.0, 1.0]]);
      Bad  : constant Result :=
        Normal_Interval (Lo, Hi, [[1.0, 2.0], [2.0, 1.0]]);
      Sum  : constant Long_Float :=
        abs (Full.Gradient (1) * 0.2 + Full.Gradient (2) * 0.3);
   begin
      Assert (Same.Std_Dev = Id.Std_Dev, "default is identity");
      Assert (Close (Full.Std_Dev, Sum, 1.0E-12), "full correlation");
      Assert (not Bad.Ok, "bad correlation rejected");
   end Test_Correlation;

   procedure Test_Validation (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      pragma Suppress (Validity_Check);
      pragma Suppress (Division_Check);
      pragma Suppress (Overflow_Check);
      Zero : Long_Float := 0.0;  --  not static: 1/0 is IEEE infinity
      Inf  : constant Long_Float := 1.0 / Zero;
      R : constant Result := Normal_Upper_Tail (Measure (0.0, -1.0));
      N : constant Result := Normal_Upper_Tail (Measure (0.0, Inf));
      Q : constant Result := Normal_Upper_Quantile (Measure (1.5, 0.1));
      P : constant Nrm.Real_Result := Nrm.Normal_Upper_Quantile (1.5);
   begin
      Assert (not R.Ok and then Has (Error_Text (R.Err), "std_dev"),
              "negative std_dev named");
      Assert (not N.Ok and then Has (Error_Text (N.Err), "std_dev"),
              "infinite std_dev named");
      Assert (not Q.Ok and then not P.Ok
              and then Error_Text (Q.Err) = Error_Text (P.Err),
              "nominal error kept");
   end Test_Validation;

   procedure Test_Limits (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Q : constant Result := Normal_Upper_Quantile (Measure (0.9, 0.1));
      Far : constant Result := Normal_Upper_Quantile (Measure (0.5, 0.01));
      E : constant Result :=
        Encounter_Duration
          (Measure (2.99, 0.05), Measure (7.0, 0.1), Measure (3.0, 0.0));
      G : constant Result :=
        Apsis_Gap
          (Measure (7000.0, 50.0), Measure (0.1, 0.001),
           Measure (7000.0, 50.0), Measure (0.1, 0.001));
   begin
      Assert (Q.Ok and then Has (Image (Q), "near_limit: q"), "limit note");
      Assert (Far.Ok and then not Has (Image (Far), "near_limit"), "no note");
      Assert (E.Ok and then Has (Image (E), "near_limit: miss"), "seam note");
      Assert (G.Ok and then Has (Image (G), "near_limit"), "apsis seam note");
   end Test_Limits;

   procedure Test_Unavailable (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Result := Unavailable ("step exceeds the deviation");
      V : Long_Float;
      Raised : Boolean := False;
   begin
      Assert (Has (Image (R), "unavailable: step"), "reason in image");
      begin
         V := Value (R);
         Assert (V = V, "not reached");
      exception
         when Unavailable_Error =>
            Raised := True;
      end;
      Assert (Raised, "reading raises Unavailable_Error");
   end Test_Unavailable;

   --  Pc_Chan: nominal bits, gradient against central differences, errors.
   procedure Test_Chan (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      H : constant Long_Float := 1.0E-6;
      function Plain (R : Long_Float) return Chn.Real_Result
      is (Chn.Pc_Chan
            ((XM => 1.0, ZM => 0.5, SXX => 4.0, SXZ => 0.5, SZZ => 2.0), R));
      P : constant Chn.Real_Result := Plain (0.1);
      M : constant Result :=
        Pc_Chan
          (Exact (1.0), Exact (0.5), Exact (4.0), Exact (0.5), Exact (2.0),
           Exact (0.1));
      U : constant Result :=
        Pc_Chan
          (Measure (1.0, 0.1), Exact (0.5), Exact (4.0), Exact (0.5),
           Exact (2.0), Measure (0.1, 0.01));
      Hi : constant Chn.Real_Result := Plain (0.1 + H);
      Lo : constant Chn.Real_Result := Plain (0.1 - H);
      Bad : constant Result :=
        Pc_Chan
          (Measure (1.0, -0.1), Exact (0.5), Exact (4.0), Exact (0.5),
           Exact (2.0), Exact (0.1));
      Near : constant Result :=
        Pc_Chan
          (Measure (0.1, 0.1), Exact (0.0), Exact (4.0), Exact (0.5),
           Exact (2.0), Exact (0.1));
   begin
      Assert (P.Ok and then M.Ok and then M.Value = P.Value, "chan bits");
      Assert (M.Std_Dev = 0.0, "chan exact");
      Assert (U.Ok and then U.Std_Dev > 0.0, "chan deviation");
      Assert
        (Close (U.Gradient (6), (Hi.Value - Lo.Value) / (2.0 * H), 1.0E-5),
         "chan gradient r");
      Assert
        (not Bad.Ok and then Has (Error_Text (Bad.Err), "std_dev"),
         "chan std_dev error");
      Assert
        (Near.Ok and then Has (Image (Near), "near_limit")
         and then Has (Image (Near), "xm"),
         "chan near limit");
   end Test_Chan;


   --  One row of tests/data/uncertain_reference.tsv: six values, six
   --  deviations, six gradient entries, the output deviation and the value.
   type Row is array (1 .. 20) of Long_Float;

   function Reference_Row (Name, Variant : String) return Row is
      File : Ada.Text_IO.File_Type;
      Res  : Row := [others => 0.0];
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            L   : constant String := Ada.Text_IO.Get_Line (File);
            Tab : Natural := 0;
            Pos : Natural := L'First;
            Col : Natural := 0;
            N   : Natural := 0;
            Fld : Natural;
         begin
            if L'Length > 0 and then L (L'First) /= '#' then
               --  Fields: name, variant, values, deviations, gradient, sd, value.
               Fld := 1;
               for I in L'Range loop
                  if L (I) = ASCII.HT then
                     Fld := Fld + 1;
                     Tab := I;
                     if Fld = 2 and then L (L'First .. I - 1) /= Name then
                        exit;
                     end if;
                  end if;
               end loop;
               if Fld = 7
                 and then Has (L, Name & ASCII.HT & Variant & ASCII.HT)
                 and then L (L'First .. L'First + Name'Length - 1) = Name
               then
                  Pos := L'First + Name'Length + Variant'Length + 2;
                  Col := Pos;
                  for I in Pos .. L'Last + 1 loop
                     if I = L'Last + 1
                       or else L (I) = ' '
                       or else L (I) = ASCII.HT
                     then
                        if I > Col then
                           N := N + 1;
                           Res (N) := Long_Float'Value (L (Col .. I - 1));
                        end if;
                        Col := I + 1;
                     end if;
                  end loop;
                  Ada.Text_IO.Close (File);
                  return Res;
               end if;
            end if;
            pragma Unreferenced (Tab);
         end;
      end loop;
      Ada.Text_IO.Close (File);
      raise Program_Error with "no reference row " & Name;
   end Reference_Row;

   function Corr_Ones (N : Positive := 6) return Correlation
   is ([for I in 1 .. N => [for J in 1 .. N => 1.0]]);

   --  Pc_Small_Radius and Pc_Foster against the reference data: independent
   --  and fully correlated rows, nominal bits, near limit and errors.
   procedure Test_Disk (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Enc : constant Ty.Encounter :=
        (XM => 1.0, ZM => 0.5, SXX => 4.0, SXZ => 0.5, SZZ => 2.0);

      procedure Check (Name : String; Foster : Boolean) is
         I : constant Row := Reference_Row (Name & "_u", "independent");
         L : constant Row := Reference_Row (Name & "_propagate", "linked");
         function Mk (K : Positive) return Measured
         is (Measure (I (K), I (K + 6)));
         A : constant Result :=
           (if Foster
            then Pc_Foster (Mk (1), Mk (2), Mk (3), Mk (4), Mk (5), Mk (6))
            else Pc_Small_Radius
                   (Mk (1), Mk (2), Mk (3), Mk (4), Mk (5), Mk (6)));
         B : constant Result :=
           (if Foster
            then Pc_Foster
                   (Mk (1), Mk (2), Mk (3), Mk (4), Mk (5), Mk (6),
                    Corr_Ones)
            else Pc_Small_Radius
                   (Mk (1), Mk (2), Mk (3), Mk (4), Mk (5), Mk (6),
                    Corr_Ones));
      begin
         Assert (A.Ok and then B.Ok, Name & " ok");
         Assert (Close (A.Value, I (20), 1.0E-9), Name & " value");
         Assert (Close (A.Std_Dev, I (19), 1.0E-9), Name & " deviation");
         Assert (Close (B.Std_Dev, L (19), 1.0E-9), Name & " correlated");
         for K in 1 .. 6 loop
            Assert
              (abs (A.Gradient (K) - I (12 + K)) <= 1.0E-9 * (abs I (12 + K) + 1.0E-12),
               Name & " gradient");
         end loop;
      end Check;

      Near : constant Result :=
        Pc_Small_Radius
          (Exact (1.0), Exact (0.5), Exact (4.0), Exact (0.5), Exact (2.0),
           Measure (0.1, 0.1));
      Bad : constant Result :=
        Pc_Foster
          (Exact (1.0), Exact (0.5), Exact (4.0), Exact (0.5), Exact (2.0),
           Measure (0.1, -1.0));
      Bits : constant Result :=
        Pc_Foster
          (Exact (1.0), Exact (0.5), Exact (4.0), Exact (0.5), Exact (2.0),
           Exact (1.5));
   begin
      Check ("pc_small_radius", False);
      Check ("pc_foster", True);
      Assert (Near.Ok and then Has (Image (Near), "near_limit"), "near limit");
      Assert (not Bad.Ok, "bad std_dev");
      Assert (Bits.Ok and then Bits.Value = Fst.Pc_Foster (Enc, 1.5).Value,
              "foster bits");
   end Test_Disk;


   --  Pc_Equal_Area_Square and Principal_2D against the reference data, a
   --  correlated case, the seam of equal axes and a near-limit case.
   procedure Test_Plane (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      I  : constant Row := Reference_Row ("pc_equal_area_square_u", "independent");
      L  : constant Row :=
        Reference_Row ("pc_equal_area_square_propagate", "linked");
      function Mk (K : Positive) return Measured
      is (Measure (I (K), I (K + 6)));
      A  : constant Result :=
        Pc_Equal_Area_Square (Mk (1), Mk (2), Mk (3), Mk (4), Mk (5), Mk (6));
      B  : constant Result :=
        Pc_Equal_Area_Square
          (Mk (1), Mk (2), Mk (3), Mk (4), Mk (5), Mk (6), Corr_Ones);
      PI : constant Row := Reference_Row ("principal_2d_u", "independent");
      PL : constant Row := Reference_Row ("principal_2d_propagate", "linked");
      function Pk (K : Positive) return Measured
      is (Measure (PI (K), PI (K + 3)));
      P  : constant Principal_Out := Principal_2D (Pk (1), Pk (2), Pk (3));
      Pc : constant Principal_Out :=
        Principal_2D (Pk (1), Pk (2), Pk (3), Corr_Ones (3));
      Seam : constant Result :=
        Pc_Equal_Area_Square
          (Exact (0.0), Exact (0.0), Measure (1.0, 0.1), Exact (0.0),
           Measure (1.0, 0.1), Exact (1.0));
      Tie : constant Principal_Out :=
        Principal_2D (Measure (1.0, 0.1), Exact (0.0), Exact (1.0));
      Near : constant Principal_Out :=
        Principal_2D (Measure (1.0, 0.1), Measure (0.1, 0.1), Exact (1.0));
      Bad : constant Principal_Out :=
        Principal_2D (Measure (1.0, -0.1), Exact (0.0), Exact (1.0));
   begin
      Assert (A.Ok and then B.Ok, "square ok");
      Assert (Close (A.Value, I (20), 1.0E-9), "square value");
      Assert (Close (A.Std_Dev, I (19), 1.0E-9), "square deviation");
      Assert (Close (B.Std_Dev, L (19), 1.0E-9), "square correlated");
      for K in 1 .. 6 loop
         Assert
           (abs (A.Gradient (K) - I (12 + K))
            <= 1.0E-9 * (abs I (12 + K) + 1.0E-12),
            "square gradient");
      end loop;
      Assert (P.Var_Major.Ok and then Pc.Var_Major.Ok, "principal ok");
      Assert (Close (P.Var_Major.Value, PI (11), 1.0E-9), "major value");
      Assert (Close (P.Var_Major.Std_Dev, PI (10), 1.0E-9), "major sd");
      Assert (Close (Pc.Var_Major.Std_Dev, PL (10), 1.0E-9), "major linked");
      Assert (P.Var_Major.Value = G2.Principal_2D (3.0, 0.5, 1.0).Value.Var_Major,
              "major bits");
      Assert (Seam.Ok and then not Seam.Available, "square axes seam");
      Assert (Tie.Var_Major.Ok and then not Tie.Var_Major.Available,
              "principal seam");
      Assert (Has (Image (Near.Var_Major), "near_limit")
              and then not Near.Angle.Available,
              "principal near limit");
      Assert (not Bad.Angle.Ok, "principal std_dev error");
   end Test_Plane;

   overriding procedure Register_Tests (T : in out Uncertain_Case) is
   begin
      Register_Routine (T, Test_Plain'Access, "plain calls unchanged");
      Register_Routine (T, Test_Gradients'Access, "gradients");
      Register_Routine (T, Test_Correlation'Access, "correlation");
      Register_Routine (T, Test_Validation'Access, "validation");
      Register_Routine (T, Test_Limits'Access, "limits and seams");
      Register_Routine (T, Test_Unavailable'Access, "unavailable output");
      Register_Routine (T, Test_Chan'Access, "chan measured");
      Register_Routine (T, Test_Disk'Access, "disk measured");
      Register_Routine (T, Test_Plane'Access, "plane measured");
   end Register_Tests;

   overriding function Name (T : Uncertain_Case) return AUnit.Message_String
   is (AUnit.Format ("Uncertain"));

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Uncertain_Case);
      return Result;
   end Suite;

end Test_Uncertain;
