--  CCD signal to noise and its quadratic inverses. Rates use electrons/time
--  (sky and dark per pixel), noise electrons rms/pixel, exposure time units.

with Ricemath_Astro_Obs.Uncertainty;

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Snr with SPARK_Mode => Off is
   package Unc is new Ricemath_Astro_Obs.Uncertainty (Real);
   --  Float arithmetic and elementary functions require SPARK Off.
   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  All functions check finite inputs in argument order. Rates and noises
   --  are nonnegative; snr, exposure and pixel counts are positive. Inverses
   --  require a positive source. Invalid_Input names the first bad input.
   --  No_Value means nonfinite effective noise/result or zero variance.
   function Signal_To_Noise
     (Source_Rate, Sky_Rate, Dark_Rate, Read_Noise, Pixels, Exposure : Real)
      return Result;
   --  S*t/sqrt(S*t+n*((B+D)*t+R*R)), dimensionless; errors as above.
   function Exposure_Time
     (Snr, Source_Rate, Sky_Rate, Dark_Rate, Read_Noise, Pixels : Real)
      return Result;
   --  (a+hypot(a,b))/(2*S*S), a=q*q*(S+n*(B+D)), b=2*S*q*R*sqrt(n).
   --  Result in time units; errors as above.
   function Limiting_Source_Rate
     (Snr, Exposure, Sky_Rate, Dark_Rate, Read_Noise, Pixels : Real)
      return Result;
   --  q*(q+hypot(q,2*sqrt(N)))/(2*t), N=n*((B+D)*t+R*R).
   --  Result in electrons/time; errors as above.
   function Signal_To_Noise_Ccd
     (Source_Rate, Sky_Rate, Dark_Rate, Read_Noise     : Real;
      Digitization_Noise, Pixels, Sky_Pixels, Exposure : Real) return Result;
   --  Forward ratio with n*(1+n/nB), hypot(R,G); dimensionless; errors above.
   function Exposure_Time_Ccd
     (Snr, Source_Rate, Sky_Rate, Dark_Rate              : Real;
      Read_Noise, Digitization_Noise, Pixels, Sky_Pixels : Real) return Result;
   --  Exposure inverse with n*(1+n/nB), hypot(R,G); time units; errors above.
   function Limiting_Source_Rate_Ccd
     (Snr, Exposure, Sky_Rate, Dark_Rate                 : Real;
      Read_Noise, Digitization_Noise, Pixels, Sky_Pixels : Real) return Result;
   --  Rate inverse with n*(1+n/nB), hypot(R,G); electrons/time; errors above.
   --  Uncertainty overloads: the inputs are Measured, in the plain order.
   --  The value is the plain result. Failures raise the exceptions of Unc.
   function Exposure_Time
     (Snr, Source_Rate, Sky_Rate, Dark_Rate, Read_Noise, Pixels : Unc.Measured;
      Correlation                                               : Unc.Matrix :=
        Unc.Identity (6)) return Unc.Propagated;
   function Limiting_Source_Rate
     (Snr, Exposure, Sky_Rate, Dark_Rate, Read_Noise, Pixels : Unc.Measured;
      Correlation                                            : Unc.Matrix :=
        Unc.Identity (6)) return Unc.Propagated;
   function Exposure_Time_Ccd
     (Snr, Source_Rate, Sky_Rate, Dark_Rate              : Unc.Measured;
      Read_Noise, Digitization_Noise, Pixels, Sky_Pixels : Unc.Measured;
      Correlation                                        : Unc.Matrix :=
        Unc.Identity (8)) return Unc.Propagated;
   function Limiting_Source_Rate_Ccd
     (Snr, Exposure, Sky_Rate, Dark_Rate                 : Unc.Measured;
      Read_Noise, Digitization_Noise, Pixels, Sky_Pixels : Unc.Measured;
      Correlation                                        : Unc.Matrix :=
        Unc.Identity (8)) return Unc.Propagated;
   --  Uncertainty overloads of part 2: Measured inputs in the plain order.
   function Signal_To_Noise
     (Source_Rate, Sky_Rate, Dark_Rate, Read_Noise, Pixels, Exposure :
        Unc.Measured;
      Correlation                                                    :
        Unc.Matrix := Unc.Identity (6)) return Unc.Propagated;
   function Signal_To_Noise_Ccd
     (Source_Rate,
      Sky_Rate,
      Dark_Rate,
      Read_Noise,
      Digitization_Noise,
      Pixels,
      Sky_Pixels,
      Exposure    : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (8)) return Unc.Propagated;
end Ricemath_Astro_Obs.Snr;
