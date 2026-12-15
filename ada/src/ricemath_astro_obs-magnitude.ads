--  Magnitudes. c = (2/5) ln 10; g = 5/2. Checks follow argument order.
--  Each function returns No_Value if its result is not finite.

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Magnitude with SPARK_Mode => Off is
   --  Float arithmetic and elementary math functions require SPARK Off.
   type Real_Array is array (Natural range <>) of Real;
   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   function Magnitude_From_Flux_Ratio (Ratio : Real) return Result;
   --  -2.5 log10(ratio), in magnitudes. Invalid_Input: ratio not finite or <= 0.
   function Flux_Ratio_From_Magnitude
     (Magnitude_Difference : Real) return Result;
   --  exp(-c dm), unitless. Invalid_Input: nonfinite magnitude_difference.
   function Magnitude_Sum
     (Magnitude_1 : Real; Magnitude_2 : Real) return Result;
   --  min(m1,m2) - g log10(e) ln(1+exp(-c |m1-m2|)), in magnitudes.
   --  Invalid_Input: "magnitude_1", then "magnitude_2", must be finite.
   function Distance_Modulus (Distance_Pc : Real) return Result;
   --  5 log10(d)-5 mag, d in pc. Invalid_Input: distance_pc not finite or <= 0.
   function Distance_From_Modulus (Modulus : Real) return Result;
   --  10 exp(c/2 mu) pc, mu in mag. Invalid_Input: nonfinite modulus.
   function Absolute_Magnitude
     (Magnitude : Real; Distance_Pc : Real) return Result;
   --  m - (5 log10(d) - 5). Magnitudes and parsecs in, magnitudes out.
   --  Invalid_Input: finite "magnitude", then finite positive "distance_pc".
   function Magnitude_Per_Pixel
     (Surface_Brightness : Real; Pixel_Area : Real) return Result;
   --  mu - 2.5 log10(area), in magnitudes. Brightness in mag/arcsec^2;
   --  area in arcsec^2. Any shared solid-angle unit also works.
   --  Invalid_Input: finite "surface_brightness", then positive finite area.
   function Count_Rate (Magnitude : Real; Zero_Point : Real) return Result;
   --  exp(-c (m-zp)). Magnitudes in; counts per zero-point time unit out.
   --  Invalid_Input: "magnitude", then "zero_point", must be finite.
   function Surface_Brightness
     (Magnitude : Real; Pixel_Area : Real) return Result;
   --  m + 2.5 log10(area). Magnitudes and arcsec^2 in, mag/arcsec^2 out.
   --  Invalid_Input: finite "magnitude", then finite positive "pixel_area".
   function Apparent_Magnitude
     (Absolute : Real; Distance_Pc : Real) return Result;
   --  M + (5 log10(d) - 5). Magnitudes and parsecs in, magnitudes out.
   --  Invalid_Input: finite "absolute", then finite positive "distance_pc".
   function Magnitude_Error_From_Snr (Snr : Real) return Result;
   --  2.5 log10(e)/snr mag. Invalid_Input: unitless snr not finite or <= 0.
   function Magnitude_Total (Magnitudes : Real_Array) return Result;
   --  lo - g log10(e) ln(1+s), s sums exp(-c (m-lo)), skipping one lo.
   --  Inputs and result are magnitudes in the same system.
   --  Invalid_Input "magnitudes": empty or a nonfinite element.
end Ricemath_Astro_Obs.Magnitude;
