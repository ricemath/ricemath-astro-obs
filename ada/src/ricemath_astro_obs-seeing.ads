--  Seeing estimates and the empirical Dawes double-star limit.

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Seeing with SPARK_Mode => Off is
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
end Ricemath_Astro_Obs.Seeing;
