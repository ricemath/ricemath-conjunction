--  The miss distance in standard deviations in three dimensions (port of
--  src/distance3.rs).

generic
   type Real is digits <>;
   with package Ty is new Types (Real);
package Ricemath_Conjunction.Distance3 with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is

   --  A value or an error. An error is a value, not an exception.
   type Real_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Err : Error;
      end case;
   end record;

   type Vector3_Array is array (Positive range <>) of Ty.Vector3;

   type Cov3_Array is array (Positive range <>) of Ty.Cov3;

   type Result_Array is array (Positive range <>) of Real_Result;

   --  The status of a batch call. Ok = False: the slice Argument has the
   --  length Actual and not Expected, and nothing was written.
   type Batch_Status (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Argument : Text;
            Expected : Natural;
            Actual   : Natural;
      end case;
   end record;

   --  d = sqrt (r^T C^-1 r), r = r2 - r1, C = c1 + c2, by a Cholesky factor
   --  C = L L^T and a forward solve L y = r. No inverse. R1, R2 in L,
   --  C1, C2 in L^2; the result has no unit.
   --  Errors: Invalid_Input "r1", "r2", "c1", "c2" (a part that is not
   --  finite, in this order); "c2" when c1 + c2 is not positive definite;
   --  No_Value when the result is above the largest value.
   function Mahalanobis_3D
     (R1, R2 : Ty.Vector3; C1, C2 : Ty.Cov3) return Real_Result;

   --  The same for one relative position R and one covariance C.
   --  Errors: Invalid_Input "r" or "c" (not finite); "c" when C is not
   --  positive definite; No_Value as above.
   function Mahalanobis_3D_Combined
     (R : Ty.Vector3; C : Ty.Cov3) return Real_Result;

   --  Lane by lane: Output (I) is Mahalanobis_3D of lane I. All slices must
   --  have the length of R1 (checked in the order R2, C1, C2, Output).
   function Mahalanobis_3D_Batch
     (R1, R2 : Vector3_Array;
      C1, C2 : Cov3_Array;
      Output : in out Result_Array) return Batch_Status
   with
     Pre =>
       R1'First = 1
       and then R2'First = 1
       and then C1'First = 1
       and then C2'First = 1
       and then Output'First = 1;

   --  erfc (d / sqrt 2) + sqrt (2 / pi) d exp (-d^2 / 2): the chance that a
   --  three-dimensional normal error is at least d long, no unit. It is not
   --  a collision probability; for one use the Foster function.
   --  Errors: Invalid_Input "d" (not finite or below 0).
   function Mahalanobis_3D_Tail (D : Real) return Real_Result;

end Ricemath_Conjunction.Distance3;
