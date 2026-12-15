with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Conjunction.Float_Ops;
with Ricemath_Conjunction.Support;

package body Ricemath_Conjunction.Screen
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   pragma Suppress (Validity_Check);  --  IEEE infinity and NaN are values
   package Sup is new Ricemath_Conjunction.Support (Real, Ty);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Ops is new Ricemath_Conjunction.Float_Ops (Real);
   function Fail (E : Error) return Nrm.Real_Result
   is (False, E);
   function Overflow return Error
   is (No_Value_Error (Sup.Overflow_Text));

   function Eccentricity (Name : String; E : Real) return Error
   is (Invalid (Name, "must be finite, at least 0 and less than 1"));

   function Apsis_Gap (A1, E1, A2, E2 : Real) return Nrm.Real_Result is
      Ok                      : Boolean;
      Err                     : Error;
      Q1, Apo1, Q2, Apo2, Gap : Real;
   begin
      Sup.Check_Positive ("a1", A1, Ok, Err);
      if not Ok then
         return Fail (Err);
      end if;
      if not (Sup.Is_Finite (E1) and then E1 >= 0.0 and then E1 < 1.0) then
         return Fail (Eccentricity ("e1", E1));
      end if;
      Sup.Check_Positive ("a2", A2, Ok, Err);
      if not Ok then
         return Fail (Err);
      end if;
      if not (Sup.Is_Finite (E2) and then E2 >= 0.0 and then E2 < 1.0) then
         return Fail (Eccentricity ("e2", E2));
      end if;
      Q1 := A1 * (1.0 - E1);
      Apo1 := A1 * (1.0 + E1);
      Q2 := A2 * (1.0 - E2);
      Apo2 := A2 * (1.0 + E2);
      if Q1 >= Q2 and then Apo1 <= Apo2 then
         Gap := -(A1 * E1) * 2.0;
      elsif Q2 >= Q1 and then Apo2 <= Apo1 then
         Gap := -(A2 * E2) * 2.0;
      else
         Gap := Real'Max (Q1, Q2) - Real'Min (Apo1, Apo2);
      end if;
      return Nrm.Value (Gap);
   end Apsis_Gap;

   function Encounter_Duration (Miss, Speed, D : Real) return Nrm.Real_Result
   is
      Ok  : Boolean;
      Err : Error;
   begin
      if not (Sup.Is_Finite (Miss) and then Miss >= 0.0) then
         return Fail (Invalid ("miss", "must be finite and at least 0"));
      end if;
      Sup.Check_Positive ("speed", Speed, Ok, Err);
      if not Ok then
         return Fail (Err);
      end if;
      Sup.Check_Positive ("d", D, Ok, Err);
      if not Ok then
         return Fail (Err);
      end if;
      return
        Nrm.Value
          (if Miss >= D
           then 0.0
           else 2.0 * Fn.Sqrt ((D - Miss) * (D + Miss)) / Speed);
   end Encounter_Duration;

   function Dot (A, B : Ty.Vector3) return Real
   is (A (1) * B (1) + A (2) * B (2) + A (3) * B (3));
   function Cross (A, B : Ty.Vector3) return Ty.Vector3
   is (A (2) * B (3) - A (3) * B (2),
       A (3) * B (1) - A (1) * B (3),
       A (1) * B (2) - A (2) * B (1));
   function Norm (A : Ty.Vector3) return Real is
      M       : constant Real :=
        Real'Max (Real'Max (abs A (1), abs A (2)), abs A (3));
      X, Y, Z : Real;
   begin
      for V of A loop
         if V /= V then
            return V;
         end if;
      end loop;
      if M = 0.0 or else not Sup.Is_Finite (M) then
         return M;
      end if;
      X := A (1) / M;
      Y := A (2) / M;
      Z := A (3) / M;
      return M * Fn.Sqrt (X * X + Y * Y + Z * Z);
   end Norm;
   type Path_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            P, Q        : Ty.Vector3;
            Speed, Root : Real;
            Intersects  : Boolean;

         when False =>
            Err : Error;
      end case;
   end record;
   procedure Check_Vectors
     (Dr, Dv, Axes : Ty.Vector3; Ok : out Boolean; Err : out Error) is
   begin
      Ok := False;
      for V of Dr loop
         if not Sup.Is_Finite (V) then
            Err := Invalid ("dr", "must be finite");
            return;
         end if;
      end loop;
      for V of Dv loop
         if not Sup.Is_Finite (V) then
            Err := Invalid ("dv", "must be finite");
            return;
         end if;
      end loop;
      for V of Axes loop
         Sup.Check_Positive ("axes", V, Ok, Err);
         if not Ok then
            return;
         end if;
      end loop;
   end Check_Vectors;
   function Make_Path (Dr, Dv, Axes : Ty.Vector3) return Path_Result is
      Ok                             : Boolean;
      Err                            : Error;
      P, Q                           : Ty.Vector3;
      Speed, Length, Magnitude, Root : Real;
   begin
      Check_Vectors (Dr, Dv, Axes, Ok, Err);
      if not Ok then
         return (False, Err);
      end if;
      for I in 1 .. 3 loop
         P (I) := Dr (I) / Axes (I);
         Q (I) := Dv (I) / Axes (I);
      end loop;
      Speed := Real'Max (Real'Max (abs Q (1), abs Q (2)), abs Q (3));
      if not Sup.Is_Finite (Speed) then
         return (False, Overflow);
      end if;
      if Speed = 0.0 then
         return (False, No_Value_Error ("the relative velocity is zero"));
      end if;
      for V of Q loop
         V := V / Speed;
      end loop;
      Length := Norm (Cross (P, Q));
      if not Sup.Is_Finite (Length) then
         return (False, Overflow);
      end if;
      Magnitude := Fn.Sqrt (Dot (Q, Q));
      Root :=
        (if Length > Magnitude
         then 0.0
         else Fn.Sqrt ((Magnitude - Length) * (Magnitude + Length)));
      if not Sup.Is_Finite (Root) then
         return (False, Overflow);
      end if;
      return (True, P, Q, Speed, Root, Length <= Magnitude);
   end Make_Path;

   function Ellipsoid_Entry_Exit (Dr, Dv, Axes : Ty.Vector3) return Pair_Result
   is
      Path                            : constant Path_Result :=
        Make_Path (Dr, Dv, Axes);
      A, B, Stable, Length, C, R1, R2 : Real;
      Lo, Hi                          : Nrm.Real_Result;
   begin
      if not Path.Ok then
         return (False, Path.Err);
      end if;
      A := Dot (Path.Q, Path.Q);
      B := Dot (Path.P, Path.Q);
      if not Sup.Is_Finite (B) then
         return (False, Overflow);
      end if;
      if not Path.Intersects then
         return (False, No_Value_Error ("the path misses the ellipsoid"));
      end if;
      Stable := -B - Ops.Copysign (Path.Root, B);
      if Stable = 0.0 then
         R1 := 0.0;
         R2 := 0.0;
      elsif Path.Root = 0.0 then
         R1 := Stable / A;
         R2 := Stable / A;
      else
         Length := Norm (Path.P);
         C := (Length - 1.0) * (Length + 1.0);
         R1 := Stable / A;
         R2 := C / Stable;
      end if;
      Lo := Nrm.Value (Real'Min (R1, R2) / Path.Speed);
      if not Lo.Ok then
         return (False, Lo.Err);
      end if;
      Hi := Nrm.Value (Real'Max (R1, R2) / Path.Speed);
      if not Hi.Ok then
         return (False, Hi.Err);
      end if;
      return (True, (Lo.Value, Hi.Value));
   end Ellipsoid_Entry_Exit;

   function Ellipsoid_Duration
     (Dr, Dv, Axes : Ty.Vector3) return Nrm.Real_Result
   is
      Path : constant Path_Result := Make_Path (Dr, Dv, Axes);
   begin
      if not Path.Ok then
         return Fail (Path.Err);
      end if;
      return
        Nrm.Value
          (if Path.Intersects
           then (2.0 * Path.Root / Dot (Path.Q, Path.Q)) / Path.Speed
           else 0.0);
   end Ellipsoid_Duration;
end Ricemath_Conjunction.Screen;
