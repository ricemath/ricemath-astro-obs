--  Dust extinction curves, the extinction of a flux and the colour excess.
--  Port of src/dust.rs.

with Ricemath_Astro_Obs.Settings;

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Dust with SPARK_Mode => Off is
   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The value of a call, or its error.

   type Curve_Kind is (Ccm, Calzetti, Uv);

   type Coefficients is array (1 .. 43) of Real;

   type Dust_Curve is record
      Kind : Curve_Kind := Ccm;
      Coef : Coefficients := [others => 0.0];
      --  The order is that of the Rust fields and of the settings record:
      --  Ccm: ir_a, ir_b, ir_power, opt_a (9), opt_b (9), uv_a (7),
      --  uv_b (7), fuv_a (4), fuv_b (4). Calzetti: scale, red (2),
      --  blue (4), lambda_min, lambda_join, lambda_max. Uv: c1, c2, c3,
      --  c4, x0, gamma, f_form (3).
   end record;

   function Curve (Id : Settings.Curve_Id) return Dust_Curve;
   --  The cited curve of the Rust crate (ccm89, calzetti00 and the others).

   function Curve (Item : Settings.Settings_Record) return Dust_Curve;
   --  The curve of a settings record, with its own coefficients.

   function Dust_Extinction_Ratio
     (Item : Dust_Curve; Wavelength_Um, R_V : Real) return Result;
   --  A(lambda) / A(V). Errors: "wavelength_um", "r_v" not finite or not
   --  above 0; "wavelength_um" outside the range of the curve.

   function Dust_Extinction_Coefficient
     (Item : Dust_Curve; Wavelength_Um, R_V : Real) return Result;
   --  R_V times the ratio, in magnitudes per unit of E(B-V).

   function Dust_Extinction_Magnitude
     (Item : Dust_Curve; Wavelength_Um, R_V, Colour_Excess : Real)
      return Result;
   --  The coefficient times E(B-V). Error: "colour_excess" not finite.

   function Flux_Corrected_For_Extinction
     (Flux, Extinction_Magnitude : Real) return Result;
   --  flux 10^(0.4 A). Errors: "flux", "extinction_magnitude".

   function Colour_Excess_From_Line_Ratio
     (Observed_Ratio, Intrinsic_Ratio, K_Numerator, K_Denominator : Real)
      return Result;
   --  2.5 log10 (observed / intrinsic) / (k_den - k_num). No_Value when
   --  the two coefficients are equal.

   function Stellar_Colour_Excess
     (Nebular_Colour_Excess, Stellar_To_Nebular : Real) return Result;
   --  The product. Errors: "nebular_colour_excess", "stellar_to_nebular".

   --  The forms that take the settings record.
   function Dust_Extinction_Ratio_With
     (Item : Settings.Settings_Record; Wavelength_Um : Real) return Result;
   function Dust_Extinction_Coefficient_With
     (Item : Settings.Settings_Record; Wavelength_Um : Real) return Result;
   function Dust_Extinction_Magnitude_With
     (Item : Settings.Settings_Record; Wavelength_Um, Colour_Excess : Real)
      return Result;
   function Stellar_Colour_Excess_With
     (Item : Settings.Settings_Record; Nebular_Colour_Excess : Real)
      return Result;
end Ricemath_Astro_Obs.Dust;
