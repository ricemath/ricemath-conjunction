--  The structs of the Rust crate, generic over the float type.
generic
   type Real is digits <>;
package Ricemath_Conjunction.Types
  with SPARK_Mode => On
is

   type Vector3 is array (1 .. 3) of Real;

   type State is record
      R, V : Vector3;
   end record;

   type Cov3 is record
      XX, XY, XZ, YY, YZ, ZZ : Real;
   end record;

   type Approach is record
      T, Miss, Speed : Real;
   end record;

   type Frame is record
      X, Y, Z : Vector3;
   end record;

   type Encounter is record
      XM, ZM, SXX, SXZ, SZZ : Real;
   end record;

   type Principal2 is record
      Var_Major, Var_Minor, Angle : Real;
   end record;

   type Pc_Max is record
      Pc, K : Real;
   end record;

end Ricemath_Conjunction.Types;
