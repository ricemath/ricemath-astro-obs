package Ricemath_Astro_Obs_Status
  with SPARK_Mode => On
is
   --  Status of a result. No float arithmetic here, so SPARK proves it.

   type Status_Kind is (Ok, Invalid_Input, No_Value);

   type Status_Array is array (Positive range <>) of Status_Kind;

   function Is_Failure (Kind : Status_Kind) return Boolean
   is (Kind /= Ok);

   function Count_Failures (Kinds : Status_Array) return Natural
   with Pre => Kinds'Length < Natural'Last;
end Ricemath_Astro_Obs_Status;
