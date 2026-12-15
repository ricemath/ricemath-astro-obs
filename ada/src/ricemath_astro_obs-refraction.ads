--  Snell refraction. Angles and series coefficients are radians.
--  Inputs are checked in argument order. Invalid_Input names the first
--  nonfinite or out-of-range input. No_Value means a nonfinite result.

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Refraction with SPARK_Mode => Off is
   --  Float arithmetic and elementary functions require SPARK Off.
   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  asin(n sin z) - z, evaluated without cancellation, in radians.
   --  z in [0, pi/2], n >= 1. No_Value if n sin z > 1.
   function Refraction_From_Apparent
     (Apparent_Zenith, Index : Real) return Result;
   --  z - asin(sin z / n), stable, radians; same input ranges.
   function Refraction_From_True (True_Zenith, Index : Real) return Result;
   --  asin(sin z/n1) - asin(sin z/n2), stable, radians.
   --  z in [0, pi/2]; both indices >= 1.
   function Differential_Refraction
     (True_Zenith, Index_1, Index_2 : Real) return Result;
   --  t (a + b t t), t = tan z, radians; z in [0, pi/2), a,b finite.
   function Refraction_Tan_Series (Apparent_Zenith, A, B : Real) return Result;
   --  asin(n v) - asin(v), v = sin(z) r/(r+1), stable, radians.
   --  z in [0, pi/2], n >= 1, 0 < r <= Real'Last/4, dimensionless.
   --  No_Value if the outgoing sine exceeds 1.
   function Refraction_Shell_From_Apparent
     (Apparent_Zenith, Index, Radius_Ratio : Real) return Result;
   --  Bisect z + shell(z) = true zenith, 200 halvings; return radians.
   --  Same input ranges and Invalid_Input checks as the forward shell.
   function Refraction_Shell_From_True
     (True_Zenith, Index, Radius_Ratio : Real) return Result;
end Ricemath_Astro_Obs.Refraction;
