--  Initial absolute-value and square-root helpers.
--  Sqrt uses the Ada run time. The full libm ports are not present.

package Ricemath_Astro_Obs_Libm
  with
    SPARK_Mode => Off
    --  The functions use float arithmetic and bit views.
is
   function Fabs (X : Float) return Float;
   function Fabs (X : Long_Float) return Long_Float;
   --  The absolute value: clears the sign bit, also of a NaN and of -0.0.

   function Sqrt (X : Float) return Float;
   function Sqrt (X : Long_Float) return Long_Float;
   --  The square root from the Ada run time.
   --  A NaN, or a value below -0.0, gives a NaN.
end Ricemath_Astro_Obs_Libm;
