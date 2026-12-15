--  Refraction of a plane-parallel layer, a tan series and a shell. Port of
--  src/refraction.rs. Zenith distances and results are in radians; indices
--  are unitless and at least 1. Invalid_Input: a nonfinite or out-of-range
--  argument, checked in argument order. No_Value: no ray, or a nonfinite
--  result.

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Refraction with SPARK_Mode => Off is
   --  Float arithmetic and elementary math functions require SPARK Off.
   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   function Refraction_From_Apparent
     (Apparent_Zenith : Real; Index : Real) return Result;
   --  asin (s (n-1)(n+1) / (n c + sqrt ((1-u)(1+u)))), u = n s. In rad.
   --  Zenith in [0, pi/2], n >= 1. No ray (u > 1) gives No_Value.
   function Refraction_From_True
     (True_Zenith : Real; Index : Real) return Result;
   --  asin (v (n-1)(n+1) / (root + c)), v = s / n. In rad.
   --  Zenith in [0, pi/2], n >= 1.
   function Differential_Refraction
     (True_Zenith : Real; Index_1 : Real; Index_2 : Real) return Result;
   --  The refraction difference of two indices, in rad.
   --  Zenith in [0, pi/2], both indices >= 1.
   function Refraction_Tan_Series
     (Apparent_Zenith : Real; A : Real; B : Real) return Result;
   --  t (a + b t t), t = tan z, in rad. Zenith in [0, pi/2).
   function Refraction_Shell_From_Apparent
     (Apparent_Zenith : Real; Index : Real; Radius_Ratio : Real)
      return Result;
   --  Refraction of a shell of top radius ratio r, in rad.
   --  Zenith in [0, pi/2], n >= 1, 0 < r <= largest / 4.
   function Refraction_Shell_From_True
     (True_Zenith : Real; Index : Real; Radius_Ratio : Real) return Result;
   --  True zenith minus the apparent zenith, found by bisection, in rad.
end Ricemath_Astro_Obs.Refraction;
