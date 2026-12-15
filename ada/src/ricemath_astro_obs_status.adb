package body Ricemath_Astro_Obs_Status
  with SPARK_Mode => On
is
   function Count_Failures (Kinds : Status_Array) return Natural is
      Count : Natural := 0;
   begin
      for I in Kinds'Range loop
         pragma Loop_Invariant (Count <= I - Kinds'First);
         if Is_Failure (Kinds (I)) then
            Count := Count + 1;
         end if;
      end loop;
      return Count;
   end Count_Failures;
end Ricemath_Astro_Obs_Status;
