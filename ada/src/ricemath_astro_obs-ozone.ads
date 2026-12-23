--  Ozone optical depth from a caller cross section, the ozone column in
--  Dobson units and the extinction in magnitudes. Port of src/ozone.rs.

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Ozone with SPARK_Mode => Off is
   --  SPARK_Mode is Off: the units use float arithmetic.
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

   function Ozone_Column_From_Dobson (Dobson : Real) return Result;
   --  Molecules per cm^2 from Dobson units: Dobson * 101325e22 /
   --  (1380649 * 27315). Errors: Invalid_Input "dobson" when not finite or
   --  below 0; No_Value when the result is not finite.

   function Ozone_Optical_Depth (Cross_Section, Dobson : Real) return Result;
   --  Formula: sigma N, sigma in cm^2 per molecule, N in Dobson units.
   --  Errors, in order: "cross_section", "dobson" when not finite or below 0;
   --  No_Value when the result is not finite.

   function Ozone_Cross_Section_Interpolated
     (Wavelengths, Cross_Sections : Real_Array; Wavelength : Real)
      return Result;
   --  Linear interpolation in a table, no extrapolation. Errors, in order:
   --  "wavelengths" with fewer than 2 values; "cross_sections" with another
   --  length; "wavelengths" not finite or not strictly increasing;
   --  "cross_sections" not finite or below 0; "wavelength" not finite or
   --  outside the table; No_Value.

   function Ozone_Optical_Depth_From_Table
     (Wavelengths, Cross_Sections : Real_Array; Wavelength, Dobson : Real)
      return Result;
   --  Interpolates the cross section, then Ozone_Optical_Depth. Errors of
   --  both functions.

   function Ozone_Extinction_Magnitude
     (Optical_Depth, Airmass : Real) return Result;
   --  Formula: 2.5 log10 (e) tau X, in magnitudes. Errors, in order:
   --  "optical_depth" not finite or below 0; "airmass" not finite or below
   --  1; No_Value when the result is not finite.
end Ricemath_Astro_Obs.Ozone;
