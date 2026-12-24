with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Astro_Obs.Seeing
  with SPARK_Mode => Off
is
   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Pi            : constant Real := Real (3.141592653589793);
   Bad_Text      : aliased constant String :=
     "must be finite and greater than 0";
   Overflow_Text : aliased constant String :=
     "the result is not a finite value of the type";
   Aperture_Name : aliased constant String := "aperture";
   Wave_Name     : aliased constant String := "wavelength";
   R0_Name       : aliased constant String := "r0";
   Fwhm_Name     : aliased constant String := "fwhm_ref";
   Ref_Name      : aliased constant String := "reference_wavelength";

   function Good (X : Real) return Boolean
   is (X = X and then X > 0.0 and then X <= Real'Last);

   function Make (X : Real) return Result
   is (if X = X and then abs X <= Real'Last
       then (Ok => True, Value => X)
       else (Ok => False, Failure => No_Value_Error (Overflow_Text'Access)));

   function Dawes_Limit (Aperture : Real) return Result is
   begin
      if not Good (Aperture) then
         return
           (Ok      => False,
            Failure => Invalid (Aperture_Name'Access, Bad_Text'Access));
      end if;
      return Make ((116.0 / Aperture) * (Pi / 648000.0));
   end Dawes_Limit;

   function Seeing_Fwhm_Fried (Wavelength, R0 : Real) return Result is
   begin
      if not Good (Wavelength) then
         return
           (Ok      => False,
            Failure => Invalid (Wave_Name'Access, Bad_Text'Access));
      end if;
      if not Good (R0) then
         return
           (Ok => False, Failure => Invalid (R0_Name'Access, Bad_Text'Access));
      end if;
      return Make ((0.98 * Wavelength) / R0);
   end Seeing_Fwhm_Fried;

   function Seeing_Fwhm_Power
     (Fwhm_Ref, Wavelength, Reference_Wavelength : Real) return Result
   is
      Ratio : Real;
   begin
      if not Good (Fwhm_Ref) then
         return
           (Ok      => False,
            Failure => Invalid (Fwhm_Name'Access, Bad_Text'Access));
      end if;
      if not Good (Wavelength) then
         return
           (Ok      => False,
            Failure => Invalid (Wave_Name'Access, Bad_Text'Access));
      end if;
      if not Good (Reference_Wavelength) then
         return
           (Ok      => False,
            Failure => Invalid (Ref_Name'Access, Bad_Text'Access));
      end if;
      Ratio := Wavelength / Reference_Wavelength;
      return Make (Fwhm_Ref * Fns.Exp (-Fns.Log (Ratio) / 5.0));
   end Seeing_Fwhm_Power;

   function Unwrap (R : Result) return Real is
   begin
      if not R.Ok then
         raise Unc.Plain_Error with Message (R.Failure);
      end if;
      return R.Value;
   end Unwrap;

   Zero_Inf : constant Real := Real'Last;

   function Dawes_Limit (Aperture : Unc.Measured) return Unc.Propagated is
      X : constant Real := Unwrap (Dawes_Limit (Aperture.Value));
   begin
      return
        Unc.Propagate
          (Limits      => [(Aperture_Name'Access, 0.0, Zero_Inf)],
           Plain_Value => X,
           Gradient    => [-X / Aperture.Value],
           Inputs      => [Aperture.Value],
           Std_Dev     => [Aperture.Std_Dev],
           Correlation => Unc.Identity (1));
   end Dawes_Limit;

   function Seeing_Fwhm_Fried
     (Wavelength, R0 : Unc.Measured;
      Correlation    : Unc.Matrix := Unc.Identity (2)) return Unc.Propagated
   is
      X : constant Real :=
        Unwrap (Seeing_Fwhm_Fried (Wavelength.Value, R0.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(Wave_Name'Access, 0.0, Zero_Inf),
              (R0_Name'Access, 0.0, Zero_Inf)],
           Plain_Value => X,
           Gradient    => [X / Wavelength.Value, -X / R0.Value],
           Inputs      => [Wavelength.Value, R0.Value],
           Std_Dev     => [Wavelength.Std_Dev, R0.Std_Dev],
           Correlation => Correlation);
   end Seeing_Fwhm_Fried;

   function Seeing_Fwhm_Power
     (Fwhm_Ref, Wavelength, Reference_Wavelength : Unc.Measured;
      Correlation                                : Unc.Matrix :=
        Unc.Identity (3)) return Unc.Propagated
   is
      X : constant Real :=
        Unwrap
          (Seeing_Fwhm_Power
             (Fwhm_Ref.Value, Wavelength.Value, Reference_Wavelength.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(Fwhm_Name'Access, 0.0, Zero_Inf),
              (Wave_Name'Access, 0.0, Zero_Inf),
              (Ref_Name'Access, 0.0, Zero_Inf)],
           Plain_Value => X,
           Gradient    =>
             [X / Fwhm_Ref.Value,
              -X / (5.0 * Wavelength.Value),
              X / (5.0 * Reference_Wavelength.Value)],
           Inputs      =>
             [Fwhm_Ref.Value, Wavelength.Value, Reference_Wavelength.Value],
           Std_Dev     =>
             [Fwhm_Ref.Std_Dev,
              Wavelength.Std_Dev,
              Reference_Wavelength.Std_Dev],
           Correlation => Correlation);
   end Seeing_Fwhm_Power;
end Ricemath_Astro_Obs.Seeing;
