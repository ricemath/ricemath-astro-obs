--  c=(2/5) ln 10; g=5/2. Invalid_Input: nonfinite arguments (in order),
--  ratio/distance_pc/pixel_area/snr <= 0, or empty magnitudes.
--  Error names are lower-case arguments. No_Value: nonfinite result.

with Ricemath_Astro_Obs.Uncertainty;

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Magnitude with SPARK_Mode => Off is
   package Unc is new Ricemath_Astro_Obs.Uncertainty (Real);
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
   --  -2.5 log10(ratio), in magnitudes. Unitless ratio; errors as above.
   function Flux_Ratio_From_Magnitude
     (Magnitude_Difference : Real) return Result;
   --  exp(-c dm), dm in mag, ratio unitless; errors as above.
   function Magnitude_Sum
     (Magnitude_1 : Real; Magnitude_2 : Real) return Result;
   --  min(m1,m2) - g log10(e) ln(1+exp(-c |m1-m2|)), in magnitudes.
   function Distance_Modulus (Distance_Pc : Real) return Result;
   --  5 log10(d)-5 mag, d in pc. Errors as above.
   function Distance_From_Modulus (Modulus : Real) return Result;
   --  10 exp(c/2 mu) pc, mu in mag. Errors as above.
   function Absolute_Magnitude
     (Magnitude : Real; Distance_Pc : Real) return Result;
   --  m - (5 log10(d) - 5). Magnitudes and parsecs in, magnitudes out.
   function Magnitude_Per_Pixel
     (Surface_Brightness : Real; Pixel_Area : Real) return Result;
   --  mu - 2.5 log10(area), in magnitudes. Brightness in mag/arcsec^2;
   --  area in arcsec^2. Any shared solid-angle unit also works.
   function Count_Rate (Magnitude : Real; Zero_Point : Real) return Result;
   --  exp(-c (m-zp)). Magnitudes in; counts per zero-point time unit out.
   function Surface_Brightness
     (Magnitude : Real; Pixel_Area : Real) return Result;
   --  m + 2.5 log10(area). Magnitudes and arcsec^2 in, mag/arcsec^2 out.
   function Apparent_Magnitude
     (Absolute : Real; Distance_Pc : Real) return Result;
   --  M + (5 log10(d) - 5). Magnitudes and parsecs in, magnitudes out.
   function Magnitude_Error_From_Snr (Snr : Real) return Result;
   --  2.5 log10(e)/snr mag. Unitless snr; errors as above.
   function Magnitude_Total (Magnitudes : Real_Array) return Result;
   --  lo - g log10(e) ln(1+s), s sums exp(-c (m-lo)), skipping one lo.
   --  Inputs and result are magnitudes in the same system.
   --  Uncertainty overloads: the inputs are Measured, in the plain order.
   --  The value is the plain result. Failures raise the exceptions of Unc.
   function Absolute_Magnitude
     (Magnitude, Distance_Pc : Unc.Measured;
      Correlation            : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
   function Apparent_Magnitude
     (Absolute, Distance_Pc : Unc.Measured;
      Correlation           : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
   function Count_Rate
     (Magnitude, Zero_Point : Unc.Measured;
      Correlation           : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
   function Distance_From_Modulus
     (Modulus : Unc.Measured; Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated;
   function Distance_Modulus
     (Distance_Pc : Unc.Measured; Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated;
   function Flux_Ratio_From_Magnitude
     (Magnitude_Difference : Unc.Measured;
      Correlation          : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated;
   function Magnitude_Error_From_Snr
     (Snr : Unc.Measured; Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated;
   --  Uncertainty overloads of part 2: Measured inputs in the plain order.
   function Magnitude_From_Flux_Ratio
     (Ratio : Unc.Measured; Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated;
   function Magnitude_Sum
     (Magnitude_1, Magnitude_2 : Unc.Measured;
      Correlation              : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
   function Magnitude_Per_Pixel
     (Surface_Brightness, Pixel_Area : Unc.Measured;
      Correlation                    : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
   function Surface_Brightness
     (Magnitude, Pixel_Area : Unc.Measured;
      Correlation           : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
end Ricemath_Astro_Obs.Magnitude;
