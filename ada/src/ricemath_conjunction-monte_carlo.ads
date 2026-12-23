generic
   type Real is digits <>;
   with package Ty is new Types (Real);
package Ricemath_Conjunction.Monte_Carlo with
    SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   --  Symmetric 6 by 6 covariance, ordered rx ry rz vx vy vz
   --  (L^2, L^2/t, L^2/t^2).
   type Covariance6 is array (1 .. 6, 1 .. 6) of Real;

   --  Six independent standard normal values for each draw, in order.
   type Draws is array (Positive range <>) of Real;

   --  Hits and Samples are counts; Pc = Hits / Samples; Low and High are
   --  the conservative binomial bounds, in [0, 1].
   type Monte_Carlo_Value is record
      Hits, Samples : Natural;
      Pc, Low, High : Real;
   end record;

   type Monte_Carlo_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Monte_Carlo_Value;

         when False =>
            Err : Error;
      end case;
   end record;

   --  Counts the draws whose minimum distance on the straight relative path
   --  over all time is strictly less than R (L), for the mean state
   --  Relative (L, L/t) and Covariance. Alpha in (0,1) is the two-sided
   --  failure probability. There is no random generator.
   --  Invalid_Input names the first bad argument in call order: relative,
   --  covariance, r, normals, alpha. No_Value: a result is not finite.
   function Pc_Monte_Carlo
     (Relative   : Ty.State;
      Covariance : Covariance6;
      R          : Real;
      Normals    : Draws;
      Alpha      : Real) return Monte_Carlo_Result;
end Ricemath_Conjunction.Monte_Carlo;
