with Ada.Numerics.Elementary_Functions;
with Ada.Numerics.Long_Elementary_Functions;
with Interfaces;
with Ada.Unchecked_Conversion;

package body Ricemath_Astro_Obs_Libm
  with
    SPARK_Mode => Off
    --  The functions use float arithmetic and bit views.
is
   use type Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_64;

   function To_Bits is new
     Ada.Unchecked_Conversion (Float, Interfaces.Unsigned_32);
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
   function To_Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Fabs (X : Float) return Float
   is (From_Bits (To_Bits (X) and 16#7FFF_FFFF#));

   function Fabs (X : Long_Float) return Long_Float
   is (From_Bits (To_Bits (X) and 16#7FFF_FFFF_FFFF_FFFF#));

   function Sqrt (X : Float) return Float is
   begin
      if X /= X or else X < 0.0 then
         return From_Bits (16#7FC0_0000#);
      end if;
      return Ada.Numerics.Elementary_Functions.Sqrt (X);
   end Sqrt;

   function Sqrt (X : Long_Float) return Long_Float is
   begin
      if X /= X or else X < 0.0 then
         return From_Bits (16#7FF8_0000_0000_0000#);
      end if;
      return Ada.Numerics.Long_Elementary_Functions.Sqrt (X);
   end Sqrt;
end Ricemath_Astro_Obs_Libm;
