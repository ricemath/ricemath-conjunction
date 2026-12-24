with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Conjunction.Normal_Measured
  with SPARK_Mode => Off  --  float arithmetic that the prover does not model
is
   pragma Suppress (Validity_Check);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Inv_Sqrt_2Pi : constant Real := 0.39894228040143267794;
   No_Lo        : constant Real := -Real'Last;
   No_Hi        : constant Real := Real'Last;

   --  The normal density; zero in the far tail and at infinity.
   function Phi (X : Real) return Real
   is (if abs X > 40.0 then 0.0 else Inv_Sqrt_2Pi * Fn.Exp (-(X * X) * 0.5));

   function Bad (S : Vec; Names : Name_Array) return Result
   is (Ok => False, Err => Bad_Std_Dev (Names (First_Bad_Std_Dev (S))));

   --  Common path: validate, call the plain function, then propagate.
   function Run
     (Plain  : Nrm.Real_Result;
      V, S   : Vec;
      Corr   : Correlation;
      Names  : Name_Array;
      Lo, Hi : Vec;
      Grad   : not null access function return Vec) return Result
   is
      Problem : constant String := Correlation_Problem (Corr, V'Length);
   begin
      if First_Bad_Std_Dev (S) /= 0 then
         return Bad (S, Names);
      elsif Problem /= "" then
         return (Ok => False, Err => Invalid ("correlation", Problem));
      elsif not Plain.Ok then
         return (Ok => False, Err => Plain.Err);
      end if;
      return Finish (Plain.Value, Grad.all, V, S, Corr, Names, Lo, Hi);
   end Run;

   function Normal_Interval
     (Lo, Hi : Measured; Corr : Correlation) return Result
   is
      V : constant Vec := [Lo.Value, Hi.Value];
      function G return Vec
      is ([-Phi (Lo.Value), Phi (Hi.Value)]);
   begin
      return
        Run
          (Nrm.Normal_Interval (Lo.Value, Hi.Value),
           V,
           [Lo.Std_Dev, Hi.Std_Dev],
           Corr,
           [To_Text ("lo"), To_Text ("hi")],
           [No_Lo, No_Lo],
           [No_Hi, No_Hi],
           G'Access);
   end Normal_Interval;

   function Normal_Interval (Lo, Hi : Measured) return Result
   is (Normal_Interval (Lo, Hi, Identity (2)));

   function Normal_Centred
     (Centre, Half : Measured; Corr : Correlation) return Result
   is
      function G return Vec
      is ([Phi (Centre.Value + Half.Value) - Phi (Centre.Value - Half.Value),
           Phi (Centre.Value + Half.Value) + Phi (Centre.Value - Half.Value)]);
   begin
      return
        Run
          (Nrm.Normal_Centred (Centre.Value, Half.Value),
           [Centre.Value, Half.Value],
           [Centre.Std_Dev, Half.Std_Dev],
           Corr,
           [To_Text ("centre"), To_Text ("half")],
           [No_Lo, 0.0],
           [No_Hi, No_Hi],
           G'Access);
   end Normal_Centred;

   function Normal_Centred (Centre, Half : Measured) return Result
   is (Normal_Centred (Centre, Half, Identity (2)));

   function Normal_Upper_Tail (X : Measured; Corr : Correlation) return Result
   is
      function G return Vec
      is ([-Phi (X.Value)]);
   begin
      return
        Run
          (Nrm.Normal_Upper_Tail (X.Value),
           [X.Value],
           [X.Std_Dev],
           Corr,
           [To_Text ("x")],
           [No_Lo],
           [No_Hi],
           G'Access);
   end Normal_Upper_Tail;

   function Normal_Upper_Tail (X : Measured) return Result
   is (Normal_Upper_Tail (X, Identity (1)));

   function Normal_Upper_Quantile
     (Q : Measured; Corr : Correlation) return Result
   is
      Plain : constant Nrm.Real_Result := Nrm.Normal_Upper_Quantile (Q.Value);
      function G return Vec
      is ([-1.0 / Phi (Plain.Value)]);
   begin
      return
        Run
          (Plain,
           [Q.Value],
           [Q.Std_Dev],
           Corr,
           [To_Text ("q")],
           [0.0],
           [1.0],
           G'Access);
   end Normal_Upper_Quantile;

   function Normal_Upper_Quantile (Q : Measured) return Result
   is (Normal_Upper_Quantile (Q, Identity (1)));

   function Normal_Quantile (P : Measured; Corr : Correlation) return Result is
      Plain : constant Nrm.Real_Result := Nrm.Normal_Quantile (P.Value);
      function G return Vec
      is ([1.0 / Phi (Plain.Value)]);
   begin
      return
        Run
          (Plain,
           [P.Value],
           [P.Std_Dev],
           Corr,
           [To_Text ("p")],
           [0.0],
           [1.0],
           G'Access);
   end Normal_Quantile;

   function Normal_Quantile (P : Measured) return Result
   is (Normal_Quantile (P, Identity (1)));
end Ricemath_Conjunction.Normal_Measured;
