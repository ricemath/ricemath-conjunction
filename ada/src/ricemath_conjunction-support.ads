--  Shared helpers of the Alfano and Chan packages: the input checks of
--  src/error.rs, mahalanobis of src/gauss2.rs, and the libm functions that
--  Ada.Numerics does not give (ln_gamma, expm1, ln1p).

generic
   type Real is digits <>;
   with package Ty is new Types (Real);
package Ricemath_Conjunction.Support with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is

   Overflow_Text : constant String :=
     "the result is not a finite value of the type";

   function Is_Finite (X : Real) return Boolean;

   function Hypot (X, Y : Real) return Real;

   --  The checks of check_encounter, in the order of the Rust code.
   --  Ok = False gives the first error in Err.
   procedure Check_Encounter
     (E : Ty.Encounter; Ok : out Boolean; Err : out Error);

   --  check_positive: finite and greater than 0, else Invalid_Input.
   procedure Check_Positive
     (Name : String; V : Real; Ok : out Boolean; Err : out Error);

   --  The Mahalanobis distance of a checked encounter (no finite check).
   function Mahalanobis (E : Ty.Encounter) return Real;

   --  Natural log of the absolute value of the gamma function, for X > 0.
   function Ln_Gamma (X : Real) return Real;

   --  exp (x) - 1 and ln (1 + x) without loss of digits near 0.
   function Exp_M1 (X : Real) return Real;

   function Ln_1P (X : Real) return Real;

end Ricemath_Conjunction.Support;
