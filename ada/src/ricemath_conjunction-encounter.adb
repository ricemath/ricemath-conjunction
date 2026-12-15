package body Ricemath_Conjunction.Encounter
  with
    SPARK_Mode =>
      Off  --  Floating point arithmetic is outside the proof model.
is
   function Encounter_Plane
     (S1, S2 : Ty.State; C1, C2 : Ty.Cov3) return A.Encounter_Result
   is (A.Project_Plane (S1, S2, C1, C2));
end Ricemath_Conjunction.Encounter;
