with Ricemath_Conjunction;
with Ricemath_Conjunction.Approach;
with Ricemath_Conjunction.Chan;
with Ricemath_Conjunction.Encounter;
with Ricemath_Conjunction.Gauss2;

package body Example_Report is

   package Ty is new Ricemath_Conjunction.Types (Long_Float);
   package Ap is new Ricemath_Conjunction.Approach (Long_Float, Ty);
   package En is new Ricemath_Conjunction.Encounter (Long_Float, Ty, Ap);
   package Ga is new Ricemath_Conjunction.Gauss2 (Long_Float, Ty);
   package Ch is new Ricemath_Conjunction.Chan (Long_Float, Ty);

   function Text return String is
      LF : constant Character := ASCII.LF;
      --  Two states in km and km/s. The velocities differ.
      S1 : constant Ty.State := (R => [7000.0, 0.0, 0.0], V => [0.0, 7.5, 0.0]);
      S2 : constant Ty.State := (R => [7000.0, 1.0, 0.5], V => [0.0, -7.5, 1.0]);
      Same : constant Ty.State := (R => [7000.0, 1.0, 0.5], V => [0.0, 7.5, 0.0]);
      C : constant Ty.Cov3 := (0.01, 0.0, 0.0, 0.04, 0.0, 0.01);
      Result : String (1 .. 1000);
      Last   : Natural := 0;

      procedure Add (S : String) is
      begin
         Result (Last + 1 .. Last + S'Length) := S;
         Last := Last + S'Length;
      end Add;

      Appr : constant Ap.Approach_Result := Ap.Closest_Approach (S1, S2);
      Plane : constant Ap.Encounter_Result := En.Encounter_Plane (S1, S2, C, C);
      Axes : constant Ga.Principal_Result := Ga.Principal_2D (4.0, 0.0, 1.0);
      Bad : constant Ap.Approach_Result := Ap.Closest_Approach (S1, Same);
   begin
      if Appr.Ok then
         Add ("miss km:" & Long_Float'Image (Appr.Value.Miss) & LF);
      end if;
      if Axes.Ok then
         Add ("major variance:" & Long_Float'Image (Axes.Value.Var_Major) & LF);
      end if;
      if Plane.Ok then
         declare
            Pc : constant Ch.Real_Result := Ch.Pc_Chan (Plane.Value, 0.01);
         begin
            if Pc.Ok then
               Add ("pc:" & Long_Float'Image (Pc.Value) & LF);
            end if;
         end;
      end if;
      if not Bad.Ok then
         Add ("error: " & Ricemath_Conjunction.Error_Text (Bad.Err) & LF);
      end if;
      return Result (1 .. Last);
   end Text;

end Example_Report;
