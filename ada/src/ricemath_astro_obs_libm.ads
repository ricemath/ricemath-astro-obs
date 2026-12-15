--  Ports of the libm functions of the Rust crate libm 0.2.16.
--  The Ada run time gives other bits for some of them.
--  Licence: libm (MIT). A port keeps the algorithm and the constants.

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
   --  The square root, correctly rounded as in libm.
   --  A NaN, or a value below -0.0, gives a NaN.
end Ricemath_Astro_Obs_Libm;
