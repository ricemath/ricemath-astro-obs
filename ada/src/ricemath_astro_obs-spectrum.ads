--  Air and vacuum wavelengths, velocity and redshift conventions, line
--  widths and the power-law k-correction. Port of src/spectrum.rs.

with Ricemath_Astro_Obs.Settings;

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Spectrum with SPARK_Mode => Off is
   Speed_Of_Light_Km_S : constant Real := 299_792.458;

   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The value of a call, or its error.

   type Air_Formula is (Vacuum_Two_Term, Air_Inverse_Powers);
   --  Vacuum_Two_Term: n - 1 = a + b1/(c1 - s) + b2/(c2 - s), with
   --  s = 1/L^2 and L the vacuum wavelength in micrometres.
   --  Air_Inverse_Powers: n - 1 = a0 + a2 s + a4 s^2, L the air wavelength.

   type Air_Coefficients is array (1 .. 5) of Real;

   type Air_Index_Set is record
      Formula : Air_Formula := Vacuum_Two_Term;
      Coef    : Air_Coefficients := [others => 0.0];
      --  Vacuum_Two_Term: a, b1, c1, b2, c2. Air_Inverse_Powers: a0, a2,
      --  a4 in the first three places.
   end record;

   function Air_Set (Id : Settings.Air_Id) return Air_Index_Set;
   --  The cited set of the Rust crate (ciddor1996 and the others).

   function Air_Set (Item : Settings.Settings_Record) return Air_Index_Set;
   --  The set of a settings record, with its own coefficients.

   type Velocity_Convention is (Radio, Optical, Relativistic);

   function Air_Refractivity
     (Set : Air_Index_Set; Vacuum_Wavelength : Real) return Result;
   --  n - 1 at a vacuum wavelength in angstrom (at least 2000).
   function Air_Wavelength_From_Vacuum
     (Set : Air_Index_Set; Vacuum_Wavelength : Real) return Result;
   function Vacuum_Wavelength_From_Air
     (Set : Air_Index_Set; Air_Wavelength : Real) return Result;
   function Velocity_From_Redshift
     (Convention : Velocity_Convention; Redshift : Real) return Result;
   --  Velocity in km/s. Errors: "redshift" not finite or at most -1.
   function Redshift_From_Velocity
     (Convention : Velocity_Convention; Velocity_Km_S : Real) return Result;
   function Velocity_From_Wavelength
     (Convention      : Velocity_Convention;
      Wavelength      : Real;
      Rest_Wavelength : Real) return Result;
   function Line_Width_Km_S (Width, Wavelength : Real) return Result;
   function Line_Width_Intrinsic
     (Observed_Width, Instrumental_Width : Real) return Result;
   function K_Correction_Power_Law
     (Redshift, Spectral_Index : Real) return Result;
   function Log10_Nu_L_Nu
     (Flux_Density_Jy, Wavelength, Luminosity_Distance_Pc : Real)
      return Result;
   --  log10 of nu L_nu in erg/s: flux density in Jy, wavelength in
   --  angstrom, distance in parsec.

   --  The forms that take the settings record.
   function Air_Refractivity_With
     (Item : Settings.Settings_Record; Vacuum_Wavelength : Real)
      return Result;
   function Air_Wavelength_From_Vacuum_With
     (Item : Settings.Settings_Record; Vacuum_Wavelength : Real)
      return Result;
   function Vacuum_Wavelength_From_Air_With
     (Item : Settings.Settings_Record; Air_Wavelength : Real) return Result;
   function Velocity_From_Redshift_With
     (Item : Settings.Settings_Record; Redshift : Real) return Result;
   function Redshift_From_Velocity_With
     (Item : Settings.Settings_Record; Velocity_Km_S : Real) return Result;
   function Velocity_From_Wavelength_With
     (Item            : Settings.Settings_Record;
      Wavelength      : Real;
      Rest_Wavelength : Real) return Result;
end Ricemath_Astro_Obs.Spectrum;
