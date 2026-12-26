with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Conjunction.Support;

package body Ricemath_Conjunction.Monte_Carlo
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   pragma Suppress (Validity_Check);  --  IEEE infinity and NaN are values
   package Sup is new Ricemath_Conjunction.Support (Real, Ty);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   subtype Index is Integer range 1 .. 6;
   type Lower_Matrix is array (Index, Index) of Real;

   function Fail (Err : Error) return Monte_Carlo_Result
   is (Ok => False, Err => Err);

   function Bad_Covariance return Error
   is (Invalid
         ("covariance", "must be finite, symmetric, positive semidefinite"));

   function Not_Finite return Error
   is (No_Value_Error (Sup.Overflow_Text));

   function Symmetric_And_Finite (C : Covariance6) return Boolean is
   begin
      for I in Index loop
         for J in Index loop
            if not Sup.Is_Finite (C (I, J)) or else C (I, J) /= C (J, I) then
               return False;
            end if;
         end loop;
      end loop;
      return True;
   end Symmetric_And_Finite;

   --  Cholesky elimination; an exact zero pivot needs a zero residual.
   procedure Factor
     (C : Covariance6; L : out Lower_Matrix; Ok : out Boolean; Err : out Error)
   is
      Residual, Coefficient : Real;
   begin
      L := [others => [others => 0.0]];
      Ok := False;
      Err := Bad_Covariance;
      for I in Index loop
         for J in 1 .. I loop
            Residual := C (I, J);
            for K in 1 .. J - 1 loop
               Residual := Residual - L (I, K) * L (J, K);
            end loop;
            if not Sup.Is_Finite (Residual) then
               Err := Not_Finite;
               return;
            end if;
            if I = J then
               if Residual < 0.0 then
                  return;
               end if;
               Coefficient := Fn.Sqrt (Residual);
            elsif L (J, J) = 0.0 then
               if Residual /= 0.0 then
                  return;
               end if;
               Coefficient := 0.0;
            else
               Coefficient := Residual / L (J, J);
               if not Sup.Is_Finite (Coefficient) then
                  Err := Not_Finite;
                  return;
               end if;
            end if;
            L (I, J) := Coefficient;
         end loop;
      end loop;
      Ok := True;
   end Factor;

   function Norm (X, Y, Z : Real) return Real is
      M : constant Real := Real'Max (Real'Max (abs X, abs Y), abs Z);
      A : Real;
      B : Real;
      D : Real;
   begin
      if M = 0.0 or else not Sup.Is_Finite (M) then
         return M;
      end if;
      A := X / M;
      B := Y / M;
      D := Z / M;
      return M * Fn.Sqrt (A * A + B * B + D * D);
   end Norm;

   --  Minimum distance of the straight path P + t V over all real t.
   function Distance (P, V : Ty.Vector3) return Real is
      Scale : constant Real :=
        Real'Max (Real'Max (abs V (1), abs V (2)), abs V (3));
      S     : constant Ty.Vector3 :=
        (if Scale = 0.0
         then V
         else [V (1) / Scale, V (2) / Scale, V (3) / Scale]);
      Len   : Real;
   begin
      if Scale = 0.0 then
         return Norm (P (1), P (2), P (3));
      end if;
      Len := Norm (S (1), S (2), S (3));
      declare
         U : constant Ty.Vector3 := [S (1) / Len, S (2) / Len, S (3) / Len];
      begin
         return
           Norm
             (P (2) * U (3) - P (3) * U (2),
              P (3) * U (1) - P (1) * U (3),
              P (1) * U (2) - P (2) * U (1));
      end;
   end Distance;

   --  The distance of one drawn sample; Ok is False when a sum is not finite.
   procedure Sample_Distance
     (Relative : Ty.State;
      L        : Lower_Matrix;
      Normals  : Draws;
      Base     : Integer;
      Dist     : out Real;
      Ok       : out Boolean)
   is
      Sample : array (Index) of Real;
      Sum    : Real;
   begin
      Dist := 0.0;
      Ok := True;
      for I in Index loop
         Sample (I) :=
           (if I <= 3 then Relative.R (I) else Relative.V (I - 3));
         for K in Index loop
            Sum := Sample (I) + L (I, K) * Normals (Base + K - 1);
            if not Sup.Is_Finite (Sum) then
               Ok := False;
               return;
            end if;
            Sample (I) := Sum;
         end loop;
      end loop;
      Dist :=
        Distance
          ([Sample (1), Sample (2), Sample (3)],
           [Sample (4), Sample (5), Sample (6)]);
   end Sample_Distance;

   function Pc_Monte_Carlo
     (Relative   : Ty.State;
      Covariance : Covariance6;
      R          : Real;
      Normals    : Draws;
      Alpha      : Real) return Monte_Carlo_Result
   is
      L        : Lower_Matrix;
      Ok       : Boolean;
      Err      : Error;
      Samples  : constant Natural := Normals'Length / 6;
      Limit    : constant Long_Long_Integer :=
        2**Positive (Real'Machine_Mantissa);
      Hits     : Natural := 0;
      Dist, Pc : Real;
      Count    : Real;
      Width    : Real;
      Base     : Integer;
   begin
      for I in 1 .. 3 loop
         if not Sup.Is_Finite (Relative.R (I))
           or else not Sup.Is_Finite (Relative.V (I))
         then
            return Fail (Invalid ("relative", "must be finite"));
         end if;
      end loop;
      if not Symmetric_And_Finite (Covariance) then
         return Fail (Bad_Covariance);
      end if;
      Factor (Covariance, L, Ok, Err);
      if not Ok then
         return Fail (Err);
      end if;
      Sup.Check_Positive ("r", R, Ok, Err);
      if not Ok then
         return Fail (Err);
      end if;
      if Samples = 0
        or else Normals'Length mod 6 /= 0
        or else Long_Long_Integer (Samples) > Limit
      then
         return
           Fail
             (Invalid
                ("normals",
                 "finite six-component draws with a representable count"));
      end if;
      for Z of Normals loop
         if not Sup.Is_Finite (Z) then
            return
              Fail
                (Invalid
                   ("normals",
                    "finite six-component draws with a representable count"));
         end if;
      end loop;
      if not (Sup.Is_Finite (Alpha) and then Alpha > 0.0 and then Alpha < 1.0)
      then
         return
           Fail
             (Invalid
                ("alpha", "must be finite and strictly between zero and one"));
      end if;
      for D in 0 .. Samples - 1 loop
         Base := Normals'First + 6 * D;
         Sample_Distance (Relative, L, Normals, Base, Dist, Ok);
         if not Ok then
            return Fail (Not_Finite);
         end if;
         if not Sup.Is_Finite (Dist) then
            return Fail (Not_Finite);
         end if;
         if Dist < R then
            Hits := Hits + 1;
         end if;
      end loop;
      Count := Real (Samples);
      Pc := Real (Hits) / Count;
      Width := Fn.Sqrt ((Fn.Log (2.0) - Fn.Log (Alpha)) / Count * 0.5);
      return
        (Ok    => True,
         Value =>
           (Hits    => Hits,
            Samples => Samples,
            Pc      => Pc,
            Low     => Real'Max (Pc - Width, 0.0),
            High    => Real'Min (Pc + Width, 1.0)));
   end Pc_Monte_Carlo;
end Ricemath_Conjunction.Monte_Carlo;
