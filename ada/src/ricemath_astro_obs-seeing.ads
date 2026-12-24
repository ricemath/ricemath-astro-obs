--  Seeing estimates and the empirical Dawes double-star limit.

with Ricemath_Astro_Obs.Uncertainty;

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Seeing with SPARK_Mode => Off is
   package Unc is new Ricemath_Astro_Obs.Uncertainty (Real);
   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   function Dawes_Limit (Aperture : Real) return Result;
   --  Aperture is a diameter in millimetres; result is radians.
   function Seeing_Fwhm_Fried (Wavelength, R0 : Real) return Result;
   --  Wavelength and Fried parameter use one length unit; result is radians.
   function Seeing_Fwhm_Power
     (Fwhm_Ref, Wavelength, Reference_Wavelength : Real) return Result;
   --  Scales a reference FWHM in radians by wavelength to power -1/5.

   --  Uncertainty overloads: the inputs are Measured, in the plain order.
   --  The value is the plain result. Failures raise the exceptions of Unc.
   function Dawes_Limit (Aperture : Unc.Measured) return Unc.Propagated;
   function Seeing_Fwhm_Fried
     (Wavelength, R0 : Unc.Measured;
      Correlation    : Unc.Matrix := Unc.Identity (2)) return Unc.Propagated;
   function Seeing_Fwhm_Power
     (Fwhm_Ref, Wavelength, Reference_Wavelength : Unc.Measured;
      Correlation                                : Unc.Matrix :=
        Unc.Identity (3)) return Unc.Propagated;
end Ricemath_Astro_Obs.Seeing;
