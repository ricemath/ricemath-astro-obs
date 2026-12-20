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
end Ricemath_Astro_Obs.Seeing;
