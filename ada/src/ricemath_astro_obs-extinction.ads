--  Atmospheric extinction: magnitudes, transmission, optical depth,
--  the Langley fit and the wavelength laws. Port of src/extinction.rs.

with Ricemath_Astro_Obs.Uncertainty;

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Extinction with SPARK_Mode => Off is
   package Unc is new Ricemath_Astro_Obs.Uncertainty (Real);
   --  SPARK_Mode is Off: the units use float arithmetic and math functions.
   package Fits is new Line_Fits (Real);

   type Real_Array is array (Natural range <>) of Real;

   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The value of a call, or its error.

   type Fit_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Fit : Fits.Line_Fit := (Slope => 0.0, Intercept => 0.0);

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The line fit of a call, or its error.

   function Observed_Magnitude
     (Magnitude, Coefficient, Airmass : Real) return Result;
   --  Formula: m + k X. Units: magnitude, magnitude per airmass, airmass.
   --  Errors, in order: Invalid_Input "magnitude", "coefficient" when not
   --  finite; "airmass" when not finite or outside [0, Real'Last];
   --  No_Value when the result is not finite.

   function Extra_Atmospheric_Magnitude
     (Magnitude, Coefficient, Airmass : Real) return Result;
   --  Formula: m - k X. Units and errors as Observed_Magnitude.

   function Transmission (Optical_Depth, Airmass : Real) return Result;
   --  Formula: exp (-(tau X)). Units: tau and X without unit.
   --  Errors, in order: Invalid_Input "optical_depth", "airmass" when not
   --  finite or outside [0, Real'Last]; No_Value when not finite.

   function Extinction_From_Optical_Depth (Optical_Depth : Real) return Result;
   --  Formula: 2.5 log10 (e) tau, in magnitudes per airmass.
   --  Errors: Invalid_Input "optical_depth" when not finite; No_Value.

   function Optical_Depth_From_Extinction (Coefficient : Real) return Result;
   --  Formula: 0.4 ln (10) k. Errors: Invalid_Input "coefficient" when
   --  not finite; No_Value when the result is not finite.

   function Langley_Fit (Airmass, Magnitude : Real_Array) return Fit_Result;
   --  Least-squares line m = intercept + slope X. Units: airmass,
   --  magnitude. Errors, in order: Invalid_Input "magnitude" when the
   --  lengths differ; "airmass" when fewer than two points; "airmass" or
   --  "magnitude" for a value that is not finite; No_Value when the
   --  airmass has no centered variance or a result is not finite.

   function Optical_Depth_Power_Law
     (Tau_Ref, Wavelength, Wavelength_Ref, Exponent : Real) return Result;
   --  Formula: tau_ref exp (-(a ln (w / w_ref))). Errors, in order:
   --  "tau_ref" not finite or below 0; "wavelength", "wavelength_ref"
   --  not finite or not above 0; "exponent" not finite; No_Value.

   function Angstrom_Exponent
     (Tau_1, Wavelength_1, Tau_2, Wavelength_2 : Real) return Result;
   --  Formula: ln (tau_1 / tau_2) / ln (w_2 / w_1). Errors, in order:
   --  "tau_1", "wavelength_1", "tau_2", "wavelength_2" when not finite
   --  or not above 0; No_Value when the result is not finite.

   function Rayleigh_Optical_Depth
     (Tau_Ref, Wavelength, Wavelength_Ref, Pressure, Pressure_Ref : Real)
      return Result;
   --  Formula: tau_ref (p / p_ref) (w_ref / w)^4. Errors, in order:
   --  "tau_ref" not finite or below 0; "wavelength", "wavelength_ref"
   --  not above 0; "pressure" not finite or below 0; "pressure_ref" not
   --  above 0; No_Value when the result is not finite.
   --  Uncertainty overloads: the inputs are Measured, in the plain order.
   --  The value is the plain result. Failures raise the exceptions of Unc.
   function Angstrom_Exponent
     (Tau_1, Wavelength_1, Tau_2, Wavelength_2 : Unc.Measured;
      Correlation                              : Unc.Matrix :=
        Unc.Identity (4)) return Unc.Propagated;
   function Extinction_From_Optical_Depth
     (Optical_Depth : Unc.Measured;
      Correlation   : Unc.Matrix := Unc.Identity (1)) return Unc.Propagated;
   function Extra_Atmospheric_Magnitude
     (Magnitude, Coefficient, Airmass : Unc.Measured;
      Correlation                     : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated;
   --  Uncertainty overloads of part 2: Measured inputs in the plain order.
   function Observed_Magnitude
     (Magnitude, Coefficient, Airmass : Unc.Measured;
      Correlation                     : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated;
   function Transmission
     (Optical_Depth, Airmass : Unc.Measured;
      Correlation            : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
   function Optical_Depth_From_Extinction
     (Coefficient : Unc.Measured; Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated;
   function Optical_Depth_Power_Law
     (Tau_Ref, Wavelength, Wavelength_Ref, Exponent : Unc.Measured;
      Correlation                                   : Unc.Matrix :=
        Unc.Identity (4)) return Unc.Propagated;
   function Rayleigh_Optical_Depth
     (Tau_Ref, Wavelength, Wavelength_Ref, Pressure, Pressure_Ref :
        Unc.Measured;
      Correlation                                                 :
        Unc.Matrix := Unc.Identity (5)) return Unc.Propagated;
end Ricemath_Astro_Obs.Extinction;
