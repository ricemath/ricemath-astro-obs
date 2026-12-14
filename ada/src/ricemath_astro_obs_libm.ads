--  Ports of the libm functions that the Rust crate takes from the crate libm 0.2.16.
--  The Ada run time gives other bits for some of them, so each one is ported.
--  Licence: libm (MIT). The ports keep the algorithm and the constants of that crate.

package Ricemath_Astro_Obs_Libm
  with SPARK_Mode => Off
  --  The functions use float arithmetic and bit views.
is
   function Fabs (X : Float) return Float;
   function Fabs (X : Long_Float) return Long_Float;
   --  The absolute value: clears the sign bit, also of a NaN and of -0.0.

   function Sqrt (X : Float) return Float;
   function Sqrt (X : Long_Float) return Long_Float;
   --  The square root, correctly rounded as in libm. A NaN gives a NaN, below -0.0 gives a NaN.
end Ricemath_Astro_Obs_Libm;
