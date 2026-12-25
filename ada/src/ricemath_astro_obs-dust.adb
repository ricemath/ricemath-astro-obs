with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Astro_Obs.Settings_Data;

package body Ricemath_Astro_Obs.Dust
  with SPARK_Mode => Off
is
   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Data renames Ricemath_Astro_Obs.Settings_Data;

   Finite_Text   : aliased constant String := "must be finite";
   Positive_Text : aliased constant String :=
     "must be finite and greater than 0";
   Ccm_Text      : aliased constant String :=
     "must give x = 1/wavelength in 0.3 to 10 per micron";
   Uv_Text       : aliased constant String :=
     "must give x = 1/wavelength in 3.3 to 8.4 per micron";
   Calzetti_Text : aliased constant String := "must be in 0.12 to 2.20 micron";
   Overflow_Text : aliased constant String :=
     "the result is not a finite value of the type";
   Equal_Text    : aliased constant String :=
     "k_numerator equals k_denominator";

   W_Name     : aliased constant String := "wavelength_um";
   R_V_Name   : aliased constant String := "r_v";
   Excess     : aliased constant String := "colour_excess";
   Flux_Name  : aliased constant String := "flux";
   Mag_Name   : aliased constant String := "extinction_magnitude";
   Obs_Name   : aliased constant String := "observed_ratio";
   Int_Name   : aliased constant String := "intrinsic_ratio";
   Num_Name   : aliased constant String := "k_numerator";
   Den_Name   : aliased constant String := "k_denominator";
   Neb_Name   : aliased constant String := "nebular_colour_excess";
   Ratio_Name : aliased constant String := "stellar_to_nebular";

   function Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);

   function Positive_Finite (X : Real) return Boolean
   is (Finite (X) and then X > 0.0);

   function Fail (Name : Text; Reason : Text) return Result
   is (Ok => False, Failure => Invalid (Name, Reason));

   function Make (X : Real) return Result
   is (if Finite (X)
       then (Ok => True, Value => X)
       else (Ok => False, Failure => No_Value_Error (Overflow_Text'Access)));

   function Curve (Id : Settings.Curve_Id) return Dust_Curve is
      Item : Dust_Curve;

      procedure Load (V : Data.Values) is
      begin
         for I in V'Range loop
            Item.Coef (I) := Real (V (I));
         end loop;
      end Load;
   begin
      case Id is
         when Settings.Ccm89            =>
            Item.Kind := Ccm;
            Load (Data.Ccm89);

         when Settings.Ccm89_Odonnell94 =>
            Item.Kind := Ccm;
            Load (Data.Ccm89_Odonnell94);

         when Settings.Calzetti00       =>
            Item.Kind := Calzetti;
            Load (Data.Calzetti00);

         when Settings.Smc_Bar_G03      =>
            Item.Kind := Uv;
            Load (Data.Smc_Bar_G03);
      end case;
      return Item;
   end Curve;

   function Curve (Item : Settings.Settings_Record) return Dust_Curve is
      Result : Dust_Curve :=
        (Kind =>
           (case Item.Curve is
              when Settings.Ccm89 | Settings.Ccm89_Odonnell94 => Ccm,
              when Settings.Calzetti00                        => Calzetti,
              when Settings.Smc_Bar_G03                       => Uv),
         Coef => [others => 0.0]);
   begin
      for I in Result.Coef'Range loop
         Result.Coef (I) := Real (Item.Dust (I));
      end loop;
      return Result;
   end Curve;

   --  Polynomial with the coefficients C (First .. Last), lowest first.
   function Horner
     (C : Coefficients; First, Last : Positive; T : Real) return Real
   is
      Acc : Real := 0.0;
   begin
      for I in reverse First .. Last loop
         Acc := Acc * T + C (I);
      end loop;
      return Acc;
   end Horner;

   function Uv_Part (C : Coefficients; First : Positive; X : Real) return Real
   is
      D    : constant Real := X - C (First + 3);
      Base : constant Real :=
        C (First)
        + C (First + 1) * X
        + C (First + 2) / (D * D + C (First + 4));
      U    : constant Real := X - 5.9;
   begin
      if X >= 5.9 then
         return Base + U * U * (C (First + 5) + C (First + 6) * U);
      end if;
      return Base;
   end Uv_Part;

   function Ccm_Ratio (C : Coefficients; X, R_V : Real) return Result is
      A, B : Real;
   begin
      if not (X >= 0.3 and then X <= 10.0) then
         return Fail (W_Name'Access, Ccm_Text'Access);
      end if;
      if X < 1.1 then
         declare
            P : constant Real := Fns."**" (X, C (3));
         begin
            A := C (1) * P;
            B := C (2) * P;
         end;
      elsif X <= 3.3 then
         A := Horner (C, 4, 12, X - 1.82);
         B := Horner (C, 13, 21, X - 1.82);
      elsif X <= 8.0 then
         A := Uv_Part (C, 22, X);
         B := Uv_Part (C, 29, X);
      else
         A := Horner (C, 36, 39, X - 8.0);
         B := Horner (C, 40, 43, X - 8.0);
      end if;
      return Make (A + B / R_V);
   end Ccm_Ratio;

   function Uv_Ratio (C : Coefficients; X, R_V : Real) return Result is
      X2    : constant Real := X * X;
      X0    : constant Real := C (5);
      Gamma : constant Real := C (6);
      D     : constant Real :=
        X2 / ((X2 - X0 * X0) * (X2 - X0 * X0) + X2 * Gamma * Gamma);
      Start : constant Real := C (9);
      U     : constant Real := X - Start;
      F     : constant Real :=
        (if X >= Start then U * U * (C (7) + C (8) * U) else 0.0);
   begin
      if not (X >= 3.3 and then X < 8.4) then
         return Fail (W_Name'Access, Uv_Text'Access);
      end if;
      return Make (1.0 + (C (1) + C (2) * X + C (3) * D + C (4) * F) / R_V);
   end Uv_Ratio;

   function Calzetti_Ratio (C : Coefficients; Wl, R_V : Real) return Result is
      Inv  : constant Real := 1.0 / Wl;
      Poly : Real;
   begin
      if not (Wl >= C (8) and then Wl <= C (10)) then
         return Fail (W_Name'Access, Calzetti_Text'Access);
      end if;
      if Wl >= C (9) then
         Poly := Horner (C, 2, 3, Inv);
      else
         Poly := Horner (C, 4, 7, Inv);
      end if;
      return Make ((C (1) * Poly + R_V) / R_V);
   end Calzetti_Ratio;

   function Dust_Extinction_Ratio
     (Item : Dust_Curve; Wavelength_Um, R_V : Real) return Result is
   begin
      if not Positive_Finite (Wavelength_Um) then
         return Fail (W_Name'Access, Positive_Text'Access);
      elsif not Positive_Finite (R_V) then
         return Fail (R_V_Name'Access, Positive_Text'Access);
      end if;
      case Item.Kind is
         when Ccm      =>
            return Ccm_Ratio (Item.Coef, 1.0 / Wavelength_Um, R_V);

         when Calzetti =>
            return Calzetti_Ratio (Item.Coef, Wavelength_Um, R_V);

         when Uv       =>
            return Uv_Ratio (Item.Coef, 1.0 / Wavelength_Um, R_V);
      end case;
   end Dust_Extinction_Ratio;

   function Dust_Extinction_Coefficient
     (Item : Dust_Curve; Wavelength_Um, R_V : Real) return Result
   is
      Ratio : constant Result :=
        Dust_Extinction_Ratio (Item, Wavelength_Um, R_V);
   begin
      if not Ratio.Ok then
         return Ratio;
      end if;
      return Make (R_V * Ratio.Value);
   end Dust_Extinction_Coefficient;

   function Dust_Extinction_Magnitude
     (Item : Dust_Curve; Wavelength_Um, R_V, Colour_Excess : Real)
      return Result
   is
      K : constant Result :=
        Dust_Extinction_Coefficient (Item, Wavelength_Um, R_V);
   begin
      if not K.Ok then
         return K;
      elsif not Finite (Colour_Excess) then
         return Fail (Excess'Access, Finite_Text'Access);
      end if;
      return Make (K.Value * Colour_Excess);
   end Dust_Extinction_Magnitude;

   function Flux_Corrected_For_Extinction
     (Flux, Extinction_Magnitude : Real) return Result is
   begin
      if not Finite (Flux) then
         return Fail (Flux_Name'Access, Finite_Text'Access);
      elsif not Finite (Extinction_Magnitude) then
         return Fail (Mag_Name'Access, Finite_Text'Access);
      end if;
      return Make (Flux * Fns."**" (10.0, 0.4 * Extinction_Magnitude));
   end Flux_Corrected_For_Extinction;

   function Colour_Excess_From_Line_Ratio
     (Observed_Ratio, Intrinsic_Ratio, K_Numerator, K_Denominator : Real)
      return Result is
   begin
      if not Positive_Finite (Observed_Ratio) then
         return Fail (Obs_Name'Access, Positive_Text'Access);
      elsif not Positive_Finite (Intrinsic_Ratio) then
         return Fail (Int_Name'Access, Positive_Text'Access);
      elsif not Finite (K_Numerator) then
         return Fail (Num_Name'Access, Finite_Text'Access);
      elsif not Finite (K_Denominator) then
         return Fail (Den_Name'Access, Finite_Text'Access);
      elsif K_Denominator - K_Numerator = 0.0 then
         return (Ok => False, Failure => No_Value_Error (Equal_Text'Access));
      end if;
      return
        Make
          (2.5
           * Fns.Log (Observed_Ratio / Intrinsic_Ratio, 10.0)
           / (K_Denominator - K_Numerator));
   end Colour_Excess_From_Line_Ratio;

   function Stellar_Colour_Excess
     (Nebular_Colour_Excess, Stellar_To_Nebular : Real) return Result is
   begin
      if not Finite (Nebular_Colour_Excess) then
         return Fail (Neb_Name'Access, Finite_Text'Access);
      elsif not Positive_Finite (Stellar_To_Nebular) then
         return Fail (Ratio_Name'Access, Positive_Text'Access);
      end if;
      return Make (Nebular_Colour_Excess * Stellar_To_Nebular);
   end Stellar_Colour_Excess;

   function Dust_Extinction_Ratio_With
     (Item : Settings.Settings_Record; Wavelength_Um : Real) return Result
   is (Dust_Extinction_Ratio (Curve (Item), Wavelength_Um, Real (Item.R_V)));

   function Dust_Extinction_Coefficient_With
     (Item : Settings.Settings_Record; Wavelength_Um : Real) return Result
   is (Dust_Extinction_Coefficient
         (Curve (Item), Wavelength_Um, Real (Item.R_V)));

   function Dust_Extinction_Magnitude_With
     (Item : Settings.Settings_Record; Wavelength_Um, Colour_Excess : Real)
      return Result
   is (Dust_Extinction_Magnitude
         (Curve (Item), Wavelength_Um, Real (Item.R_V), Colour_Excess));

   function Stellar_Colour_Excess_With
     (Item : Settings.Settings_Record; Nebular_Colour_Excess : Real)
      return Result
   is (Stellar_Colour_Excess
         (Nebular_Colour_Excess, Real (Item.Stellar_To_Nebular)));
end Ricemath_Astro_Obs.Dust;
