with Ricemath_Conjunction;
with Ricemath_Conjunction.Approach;
with Ricemath_Conjunction.Encounter;
with Ricemath_Conjunction.Gauss2;

package body Example_Report is

   package Ty is new Ricemath_Conjunction.Types (Long_Float);
   package Ap is new Ricemath_Conjunction.Approach (Long_Float, Ty);
   package En is new Ricemath_Conjunction.Encounter (Long_Float, Ty, Ap);
   package Ga is new Ricemath_Conjunction.Gauss2 (Long_Float, Ty);

   function Text return String is
      LF : constant Character := ASCII.LF;
      --  Two states in km and km/s. The velocities differ.
      S1   : constant Ty.State := (R => [0.0, 0.0, 0.0], V => [0.0, 0.0, 0.0]);
      S2   : constant Ty.State := (R => [3.0, 4.0, 0.0], V => [-1.0, 0.0, 0.0]);
      Same : constant Ty.State := (R => [3.0, 4.0, 0.0], V => [0.0, 0.0, 0.0]);
      C    : constant Ty.Cov3 := (1.0, 0.0, 0.0, 1.0, 0.0, 1.0);
      E    : constant Ty.Encounter := (4.0, 0.0, 4.0, 0.0, 1.0);
      Result : String (1 .. 1000);
      Last   : Natural := 0;

      procedure Add (S : String) is
      begin
         Result (Last + 1 .. Last + S'Length) := S;
         Last := Last + S'Length;
      end Add;

      Appr  : constant Ap.Approach_Result := Ap.Closest_Approach (S1, S2);
      Plane : constant Ap.Encounter_Result := En.Encounter_Plane (S1, S2, C, C);
      Axes  : constant Ga.Principal_Result := Ga.Principal_2D (4.0, 0.0, 1.0);
      Dist  : constant Ga.Real_Result := Ga.Mahalanobis_2D (E);
      Bad   : constant Ap.Approach_Result := Ap.Closest_Approach (S1, Same);
   begin
      if Appr.Ok then
         Add ("t s:" & Long_Float'Image (Appr.Value.T) & LF);
         Add ("miss km:" & Long_Float'Image (Appr.Value.Miss) & LF);
      end if;
      if Plane.Ok then
         Add ("plane sxx km2:" & Long_Float'Image (Plane.Value.SXX) & LF);
      end if;
      if Axes.Ok then
         Add ("major variance:" & Long_Float'Image (Axes.Value.Var_Major) & LF);
      end if;
      if Dist.Ok then
         Add ("mahalanobis:" & Long_Float'Image (Dist.Value) & LF);
      end if;
      if not Bad.Ok then
         Add ("error: " & Ricemath_Conjunction.Error_Text (Bad.Err) & LF);
      end if;
      return Result (1 .. Last);
   end Text;

end Example_Report;
