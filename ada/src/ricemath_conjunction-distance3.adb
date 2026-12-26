with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Conjunction.Float_Ops;
with Ricemath_Conjunction.Normal;
with Ricemath_Conjunction.Support;

package body Ricemath_Conjunction.Distance3
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is

   package Ops is new Ricemath_Conjunction.Float_Ops (Real);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Sup is new Ricemath_Conjunction.Support (Real, Ty);
   package Nm is new Ricemath_Conjunction.Normal (Real);

   Sqrt_2_Over_Pi : constant Real := 0.79788456080286535588;

   function Fail (Name, Reason : String) return Real_Result
   is (Ok => False, Err => Invalid (Name, Reason));

   function Parts_Finite (C : Ty.Cov3) return Boolean
   is (Sup.Is_Finite (C.XX)
       and then Sup.Is_Finite (C.XY)
       and then Sup.Is_Finite (C.XZ)
       and then Sup.Is_Finite (C.YY)
       and then Sup.Is_Finite (C.YZ)
       and then Sup.Is_Finite (C.ZZ));

   function Vector_Finite (V : Ty.Vector3) return Boolean
   is (Sup.Is_Finite (V (1))
       and then Sup.Is_Finite (V (2))
       and then Sup.Is_Finite (V (3)));

   --  The distance for a finite R and a finite C; Name is the argument name
   --  of the covariance in an error.
   function Core
     (R : Ty.Vector3; C : Ty.Cov3; Name : String) return Real_Result
   is
      Reason                                              : constant String :=
        "the covariance must be positive definite";
      L11, L21, L31, L22, L32, L33, P2, P3, Y1, Y2, Y3, D : Real;
   begin
      if not (C.XX > 0.0) then
         return Fail (Name, Reason);
      end if;
      L11 := Ops.Sqrt (C.XX);
      L21 := C.XY / L11;
      L31 := C.XZ / L11;
      P2 := C.YY - L21 * L21;
      if not (P2 > 0.0) then
         return Fail (Name, Reason);
      end if;
      L22 := Ops.Sqrt (P2);
      L32 := (C.YZ - L31 * L21) / L22;
      P3 := C.ZZ - L31 * L31 - L32 * L32;
      if not (P3 > 0.0) then
         return Fail (Name, Reason);
      end if;
      L33 := Ops.Sqrt (P3);
      Y1 := R (1) / L11;
      Y2 := (R (2) - L21 * Y1) / L22;
      Y3 := (R (3) - L31 * Y1 - L32 * Y2) / L33;
      D := Ops.Sqrt (Y1 * Y1 + Y2 * Y2 + Y3 * Y3);
      if Sup.Is_Finite (D) then
         return (Ok => True, Value => D);
      end if;
      return
        (Ok  => False,
         Err =>
           No_Value_Error
             ("the distance is above the largest value of the type"));
   end Core;

   function Mahalanobis_3D
     (R1, R2 : Ty.Vector3; C1, C2 : Ty.Cov3) return Real_Result is
   begin
      if not Vector_Finite (R1) then
         return Fail ("r1", "must be finite");
      elsif not Vector_Finite (R2) then
         return Fail ("r2", "must be finite");
      elsif not Parts_Finite (C1) then
         return Fail ("c1", "must be finite");
      elsif not Parts_Finite (C2) then
         return Fail ("c2", "must be finite");
      end if;
      return
        Core
          ([R2 (1) - R1 (1), R2 (2) - R1 (2), R2 (3) - R1 (3)],
           (XX => C1.XX + C2.XX,
            XY => C1.XY + C2.XY,
            XZ => C1.XZ + C2.XZ,
            YY => C1.YY + C2.YY,
            YZ => C1.YZ + C2.YZ,
            ZZ => C1.ZZ + C2.ZZ),
           "c2");
   end Mahalanobis_3D;

   function Mahalanobis_3D_Combined
     (R : Ty.Vector3; C : Ty.Cov3) return Real_Result is
   begin
      if not Vector_Finite (R) then
         return Fail ("r", "must be finite");
      elsif not Parts_Finite (C) then
         return Fail ("c", "must be finite");
      end if;
      return Core (R, C, "c");
   end Mahalanobis_3D_Combined;

   function Mahalanobis_3D_Batch
     (R1, R2 : Vector3_Array;
      C1, C2 : Cov3_Array;
      Output : in out Result_Array) return Batch_Status
   is
      N : constant Natural := R1'Length;

      function Wrong (Name : String; Actual : Natural) return Batch_Status
      is (Ok       => False,
          Argument => To_Text (Name),
          Expected => N,
          Actual   => Actual);
   begin
      if R2'Length /= N then
         return Wrong ("r2", R2'Length);
      elsif C1'Length /= N then
         return Wrong ("c1", C1'Length);
      elsif C2'Length /= N then
         return Wrong ("c2", C2'Length);
      elsif Output'Length /= N then
         return Wrong ("out", Output'Length);
      end if;
      for I in 1 .. N loop
         Output (I) := Mahalanobis_3D (R1 (I), R2 (I), C1 (I), C2 (I));
      end loop;
      return (Ok => True);
   end Mahalanobis_3D_Batch;

   function Mahalanobis_3D_Tail (D : Real) return Real_Result is
      Q, P : Real;
   begin
      if not (Sup.Is_Finite (D) and then D >= 0.0) then
         return Fail ("d", "must be finite and at least 0");
      end if;
      --  erfc (x / sqrt 2) = 2 Q (x), an exact doubling.
      Q := Nm.Normal_Upper_Tail (D).Value;
      P := 2.0 * Q + Sqrt_2_Over_Pi * D * Fn.Exp (-(D * D) * 0.5);
      return (Ok => True, Value => Real'Min (P, 1.0));
   end Mahalanobis_3D_Tail;

end Ricemath_Conjunction.Distance3;
