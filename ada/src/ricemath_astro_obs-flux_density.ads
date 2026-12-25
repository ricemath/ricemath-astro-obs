--  The AB and ST magnitude systems, and the conversion between the flux
--  density per unit frequency and per unit wavelength. Port of
--  src/fluxdensity.rs.
--
--  Units: f_nu in jansky, f_lambda in erg s^-1 cm^-2 A^-1, wavelength in
--  angstrom. m_AB = 8.90 - 2.5 log10 (f_nu / Jy);
--  m_ST = -(2.5 log10 (f_lambda) + 21.10); f_nu = f_lambda lambda^2 / c.
--  The magnitude functions need a finite flux density above 0. The
--  conversions need a finite flux density of any sign. A result that is not
--  finite is No_Value.

with Ricemath_Astro_Obs.Uncertainty;

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Flux_Density with SPARK_Mode => Off is
   package Unc is new Ricemath_Astro_Obs.Uncertainty (Real);
   --  SPARK_Mode is Off: the units use float arithmetic and math functions.
   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The value of a call, or its error.

   function AB_Magnitude (Flux_Density : Real) return Result;
   --  m_AB = 89/10 - (5/2) log10 (f). Units: Jy in, magnitude out.
   --  Errors: Invalid_Input "flux_density" when not finite or not above 0;
   --  No_Value when the result is not finite.

   function Flux_Density_From_AB (Magnitude : Real) return Result;
   --  f = exp (c (89/10 - m)), c = 0.4 ln 10. Units: magnitude in, Jy out.
   --  Errors: Invalid_Input "magnitude" when not finite; No_Value when the
   --  result is not finite.

   function ST_Magnitude (Flux_Density : Real) return Result;
   --  m_ST = -((5/2) log10 (f) + 211/10). Units: erg s^-1 cm^-2 A^-1 in.
   --  Errors: as AB_Magnitude.

   function Flux_Density_From_ST (Magnitude : Real) return Result;
   --  f = exp (-(((m + 211/10) ln 10) * 2) / 5). Units: magnitude in,
   --  erg s^-1 cm^-2 A^-1 out. Errors: as Flux_Density_From_AB.

   function Flux_Nu_From_Lambda
     (Flux_Density : Real; Wavelength : Real) return Result;
   --  f_nu = ((f_lambda w) w) K, K = 1e23 / c in A/s. Units: erg s^-1 cm^-2
   --  A^-1 and A in, Jy out. Errors, in order: Invalid_Input
   --  "flux_density" when not finite; Invalid_Input "wavelength" when not
   --  finite or not above 0; No_Value when the result is not finite.

   function Flux_Lambda_From_Nu
     (Flux_Density : Real; Wavelength : Real) return Result;
   --  f_lambda = f_nu / w / w / K. Units: Jy and A in, erg s^-1 cm^-2 A^-1
   --  out. Errors: as Flux_Nu_From_Lambda.
   --  Uncertainty overloads: the inputs are Measured, in the plain order.
   --  The value is the plain result. Failures raise the exceptions of Unc.
   function AB_Magnitude
     (Flux_Density : Unc.Measured;
      Correlation  : Unc.Matrix := Unc.Identity (1)) return Unc.Propagated;
   function Flux_Density_From_AB
     (Magnitude : Unc.Measured; Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated;
   function Flux_Density_From_ST
     (Magnitude : Unc.Measured; Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated;
   function Flux_Lambda_From_Nu
     (Flux_Density, Wavelength : Unc.Measured;
      Correlation              : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
   function Flux_Nu_From_Lambda
     (Flux_Density, Wavelength : Unc.Measured;
      Correlation              : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
   --  Uncertainty overloads of part 2: Measured inputs in the plain order.
   function ST_Magnitude
     (Flux_Density : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated;
end Ricemath_Astro_Obs.Flux_Density;
