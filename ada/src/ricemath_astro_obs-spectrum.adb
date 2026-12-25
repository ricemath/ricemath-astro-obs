with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Astro_Obs.Settings_Data;

package body Ricemath_Astro_Obs.Spectrum
  with SPARK_Mode => Off
is
   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Data renames Ricemath_Astro_Obs.Settings_Data;

   Min_Wavelength : constant Real := 2000.0;
   Max_Steps      : constant := 20;

   Finite_Text   : aliased constant String := "must be finite";
   Positive_Text : aliased constant String :=
     "must be finite and greater than 0";
   Zero_Text     : aliased constant String := "must be 0 or above";
   Short_Text    : aliased constant String := "must be at least 2000 angstrom";
   Above_Minus_1 : aliased constant String := "must be above -1";
   Below_Light   : aliased constant String :=
     "must be below the speed of light";
   Above_Minus_C : aliased constant String :=
     "must be above minus the speed of light";
   Size_Text     : aliased constant String :=
     "must be smaller than the speed of light in size";
   Overflow_Text : aliased constant String :=
     "the result is not a finite value of the type";
   Refract_Text  : aliased constant String :=
     "the refractivity of the set is not finite or is below 0";
   Steps_Text    : aliased constant String :=
     "the iteration did not converge in 20 steps";
   Width_Text    : aliased constant String :=
     "the instrumental width is above the observed width";

   Vac_Name   : aliased constant String := "vacuum_wavelength";
   Air_Name   : aliased constant String := "air_wavelength";
   Z_Name     : aliased constant String := "redshift";
   V_Name     : aliased constant String := "velocity_km_s";
   W_Name     : aliased constant String := "wavelength";
   Rest_Name  : aliased constant String := "rest_wavelength";
   Width_Name : aliased constant String := "width";
   Obs_Name   : aliased constant String := "observed_width";
   Ins_Name   : aliased constant String := "instrumental_width";
   Index_Name : aliased constant String := "spectral_index";
   Flux_Name  : aliased constant String := "flux_density_jy";
   Dist_Name  : aliased constant String := "luminosity_distance_pc";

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

   function Air_Set (Id : Settings.Air_Id) return Air_Index_Set is
      function Two_Term (V : Data.Values) return Air_Index_Set
      is (Formula => Vacuum_Two_Term,
          Coef    =>
            [Real (V (1)),
             Real (V (2)),
             Real (V (3)),
             Real (V (4)),
             Real (V (5))]);
   begin
      case Id is
         when Settings.Ciddor1996      =>
            return Two_Term (Data.Ciddor1996);

         when Settings.Peck_Reeder1972 =>
            return Two_Term (Data.Peck_Reeder1972);

         when Settings.Edlen1953       =>
            return Two_Term (Data.Edlen1953);

         when Settings.Iugg1999        =>
            return
              (Formula => Air_Inverse_Powers,
               Coef    =>
                 [Real (Data.Iugg1999 (1)),
                  Real (Data.Iugg1999 (2)),
                  Real (Data.Iugg1999 (3)),
                  0.0,
                  0.0]);
      end case;
   end Air_Set;

   function Air_Set (Item : Settings.Settings_Record) return Air_Index_Set is
      use type Settings.Air_Id;
      Result : Air_Index_Set :=
        (Formula =>
           (if Item.Air = Settings.Iugg1999
            then Air_Inverse_Powers
            else Vacuum_Two_Term),
         Coef    => [others => 0.0]);
   begin
      for I in Result.Coef'Range loop
         Result.Coef (I) := Real (Item.Air_Coef (I));
      end loop;
      return Result;
   end Air_Set;

   function Refractivity_At (Set : Air_Index_Set; L_Um : Real) return Real is
      S : constant Real := 1.0 / (L_Um * L_Um);
      C : Air_Coefficients renames Set.Coef;
   begin
      case Set.Formula is
         when Vacuum_Two_Term    =>
            return C (1) + C (2) / (C (3) - S) + C (4) / (C (5) - S);

         when Air_Inverse_Powers =>
            return C (1) + C (2) * S + C (3) * S * S;
      end case;
   end Refractivity_At;

   function Check_Air (Name : Text; W : Real) return Result is
   begin
      if not Finite (W) then
         return Fail (Name, Finite_Text'Access);
      elsif W < Min_Wavelength then
         return Fail (Name, Short_Text'Access);
      end if;
      return (Ok => True, Value => W);
   end Check_Air;

   function Refractivity (Set : Air_Index_Set; Angstrom : Real) return Result
   is
      R : constant Real := Refractivity_At (Set, Angstrom / 1.0e4);
   begin
      if Finite (R) and then R >= 0.0 then
         return (Ok => True, Value => R);
      end if;
      return (Ok => False, Failure => No_Value_Error (Refract_Text'Access));
   end Refractivity;

   function Air_Wavelength_From_Vacuum
     (Set : Air_Index_Set; Vacuum_Wavelength : Real) return Result
   is
      Check : constant Result :=
        Check_Air (Vac_Name'Access, Vacuum_Wavelength);
      X     : Real := Vacuum_Wavelength;
   begin
      if not Check.Ok then
         return Check;
      end if;
      if Set.Formula = Vacuum_Two_Term then
         declare
            R : constant Result := Refractivity (Set, Vacuum_Wavelength);
         begin
            if not R.Ok then
               return R;
            end if;
            return Make (Vacuum_Wavelength / (1.0 + R.Value));
         end;
      end if;
      for Step in 1 .. Max_Steps loop
         declare
            R    : constant Result := Refractivity (Set, X);
            Next : Real;
         begin
            if not R.Ok then
               return R;
            end if;
            Next := Vacuum_Wavelength / (1.0 + R.Value);
            if abs (Next - X) <= 4.0 * Real'Model_Epsilon * abs Next then
               return Make (Next);
            end if;
            X := Next;
         end;
      end loop;
      return (Ok => False, Failure => No_Value_Error (Steps_Text'Access));
   end Air_Wavelength_From_Vacuum;

   function Vacuum_Wavelength_From_Air
     (Set : Air_Index_Set; Air_Wavelength : Real) return Result
   is
      Check : constant Result := Check_Air (Air_Name'Access, Air_Wavelength);
      X     : Real := Air_Wavelength;
   begin
      if not Check.Ok then
         return Check;
      end if;
      if Set.Formula = Air_Inverse_Powers then
         declare
            R : constant Result := Refractivity (Set, Air_Wavelength);
         begin
            if not R.Ok then
               return R;
            end if;
            return Make (Air_Wavelength * (1.0 + R.Value));
         end;
      end if;
      for Step in 1 .. Max_Steps loop
         declare
            R    : constant Result := Refractivity (Set, X);
            Next : Real;
         begin
            if not R.Ok then
               return R;
            end if;
            Next := Air_Wavelength * (1.0 + R.Value);
            if abs (Next - X) <= 4.0 * Real'Model_Epsilon * abs Next then
               return Make (Next);
            end if;
            X := Next;
         end;
      end loop;
      return (Ok => False, Failure => No_Value_Error (Steps_Text'Access));
   end Vacuum_Wavelength_From_Air;

   function Air_Refractivity
     (Set : Air_Index_Set; Vacuum_Wavelength : Real) return Result
   is
      Check : constant Result :=
        Check_Air (Vac_Name'Access, Vacuum_Wavelength);
   begin
      if not Check.Ok then
         return Check;
      end if;
      if Set.Formula = Vacuum_Two_Term then
         return Refractivity (Set, Vacuum_Wavelength);
      end if;
      declare
         Air : constant Result :=
           Air_Wavelength_From_Vacuum (Set, Vacuum_Wavelength);
      begin
         if not Air.Ok then
            return Air;
         end if;
         return Refractivity (Set, Air.Value);
      end;
   end Air_Refractivity;

   function Log1p (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if U = 1.0 then
         return X;
      end if;
      return Fns.Log (U) * X / (U - 1.0);
   end Log1p;

   function Expm1 (X : Real) return Real is
      U : constant Real := Fns.Exp (X);
   begin
      if U = 1.0 then
         return X;
      elsif U - 1.0 = -1.0 then
         return -1.0;
      end if;
      return (U - 1.0) * X / Fns.Log (U);
   end Expm1;

   function Velocity_From_Redshift
     (Convention : Velocity_Convention; Redshift : Real) return Result
   is
      Z    : constant Real := Redshift;
      Beta : Real;
   begin
      if not Finite (Z) then
         return Fail (Z_Name'Access, Finite_Text'Access);
      elsif Z <= -1.0 then
         return Fail (Z_Name'Access, Above_Minus_1'Access);
      end if;
      case Convention is
         when Radio        =>
            Beta := Z / (1.0 + Z);

         when Optical      =>
            Beta := Z;

         when Relativistic =>
            declare
               U : constant Real := 1.0 + Z;
               W : Real;
            begin
               if U > 2.0 then
                  W := 1.0 / (U * U);
                  Beta := (1.0 - W) / (1.0 + W);
               else
                  Beta := Z * (2.0 + Z) / (U * U + 1.0);
               end if;
            end;
      end case;
      return Make (Speed_Of_Light_Km_S * Beta);
   end Velocity_From_Redshift;

   function Redshift_From_Velocity
     (Convention : Velocity_Convention; Velocity_Km_S : Real) return Result
   is
      B : Real;
   begin
      if not Finite (Velocity_Km_S) then
         return Fail (V_Name'Access, Finite_Text'Access);
      end if;
      B := Velocity_Km_S / Speed_Of_Light_Km_S;
      case Convention is
         when Radio        =>
            if B >= 1.0 then
               return Fail (V_Name'Access, Below_Light'Access);
            end if;
            return Make (B / (1.0 - B));

         when Optical      =>
            if B <= -1.0 then
               return Fail (V_Name'Access, Above_Minus_C'Access);
            end if;
            return Make (B);

         when Relativistic =>
            if abs B >= 1.0 then
               return Fail (V_Name'Access, Size_Text'Access);
            end if;
            return Make (Expm1 ((Log1p (B) - Log1p (-B)) / 2.0));
      end case;
   end Redshift_From_Velocity;

   function Velocity_From_Wavelength
     (Convention      : Velocity_Convention;
      Wavelength      : Real;
      Rest_Wavelength : Real) return Result
   is
      W    : constant Real := Wavelength;
      R    : constant Real := Rest_Wavelength;
      Beta : Real;
   begin
      if not Positive_Finite (W) then
         return Fail (W_Name'Access, Positive_Text'Access);
      elsif not Positive_Finite (R) then
         return Fail (Rest_Name'Access, Positive_Text'Access);
      end if;
      declare
         D : constant Real := W - R;
      begin
         case Convention is
            when Radio        =>
               Beta := D / W;

            when Optical      =>
               Beta := D / R;

            when Relativistic =>
               declare
                  M : constant Real := Real'Max (W, R);
                  A : constant Real := W / M;
                  B : constant Real := R / M;
               begin
                  Beta := (D / M) * (A + B) / (A * A + B * B);
               end;
         end case;
      end;
      return Make (Speed_Of_Light_Km_S * Beta);
   end Velocity_From_Wavelength;

   function Line_Width_Km_S (Width, Wavelength : Real) return Result is
   begin
      if not Finite (Width) then
         return Fail (Width_Name'Access, Finite_Text'Access);
      elsif Width < 0.0 then
         return Fail (Width_Name'Access, Zero_Text'Access);
      elsif not Positive_Finite (Wavelength) then
         return Fail (W_Name'Access, Positive_Text'Access);
      end if;
      return Make (Speed_Of_Light_Km_S * Width / Wavelength);
   end Line_Width_Km_S;

   function Line_Width_Intrinsic
     (Observed_Width, Instrumental_Width : Real) return Result is
   begin
      if not Positive_Finite (Observed_Width) then
         return Fail (Obs_Name'Access, Positive_Text'Access);
      elsif not Finite (Instrumental_Width) then
         return Fail (Ins_Name'Access, Finite_Text'Access);
      elsif Instrumental_Width < 0.0 then
         return Fail (Ins_Name'Access, Zero_Text'Access);
      elsif Instrumental_Width > Observed_Width then
         return (Ok => False, Failure => No_Value_Error (Width_Text'Access));
      end if;
      return
        Make
          (Fns.Sqrt
             ((Observed_Width - Instrumental_Width)
              * (Observed_Width + Instrumental_Width)));
   end Line_Width_Intrinsic;

   function K_Correction_Power_Law
     (Redshift, Spectral_Index : Real) return Result is
   begin
      if not Finite (Redshift) then
         return Fail (Z_Name'Access, Finite_Text'Access);
      elsif Redshift <= -1.0 then
         return Fail (Z_Name'Access, Above_Minus_1'Access);
      elsif not Finite (Spectral_Index) then
         return Fail (Index_Name'Access, Finite_Text'Access);
      end if;
      return
        Make
          (-2.5
           * (1.0 + Spectral_Index)
           * Log1p (Redshift)
           * Real (0.43429448190325182765));
   end K_Correction_Power_Law;

   function Log10_Nu_L_Nu
     (Flux_Density_Jy, Wavelength, Luminosity_Distance_Pc : Real) return Result
   is
      Pi    : constant Real := Real (3.14159265358979323846);
      Pc_Cm : constant Real := 648_000.0 / Pi * 149_597_870_700.0 * 100.0;
      Nu    : Real;
   begin
      if not Positive_Finite (Flux_Density_Jy) then
         return Fail (Flux_Name'Access, Positive_Text'Access);
      elsif not Positive_Finite (Wavelength) then
         return Fail (W_Name'Access, Positive_Text'Access);
      elsif not Positive_Finite (Luminosity_Distance_Pc) then
         return Fail (Dist_Name'Access, Positive_Text'Access);
      end if;
      Nu := Fns.Log (299_792_458.0, 10.0) + 10.0 - Fns.Log (Wavelength, 10.0);
      return
        Make
          (Fns.Log (4.0 * Pi, 10.0)
           + 2.0
             * (Fns.Log (Luminosity_Distance_Pc, 10.0) + Fns.Log (Pc_Cm, 10.0))
           + Nu
           + Fns.Log (Flux_Density_Jy, 10.0)
           - 23.0);
   end Log10_Nu_L_Nu;

   function Convention_Of
     (Item : Settings.Settings_Record) return Velocity_Convention
   is (case Item.Convention is
         when Settings.Radio        => Radio,
         when Settings.Optical      => Optical,
         when Settings.Relativistic => Relativistic);

   function Air_Refractivity_With
     (Item : Settings.Settings_Record; Vacuum_Wavelength : Real) return Result
   is (Air_Refractivity (Air_Set (Item), Vacuum_Wavelength));

   function Air_Wavelength_From_Vacuum_With
     (Item : Settings.Settings_Record; Vacuum_Wavelength : Real) return Result
   is (Air_Wavelength_From_Vacuum (Air_Set (Item), Vacuum_Wavelength));

   function Vacuum_Wavelength_From_Air_With
     (Item : Settings.Settings_Record; Air_Wavelength : Real) return Result
   is (Vacuum_Wavelength_From_Air (Air_Set (Item), Air_Wavelength));

   function Velocity_From_Redshift_With
     (Item : Settings.Settings_Record; Redshift : Real) return Result
   is (Velocity_From_Redshift (Convention_Of (Item), Redshift));

   function Redshift_From_Velocity_With
     (Item : Settings.Settings_Record; Velocity_Km_S : Real) return Result
   is (Redshift_From_Velocity (Convention_Of (Item), Velocity_Km_S));

   function Velocity_From_Wavelength_With
     (Item            : Settings.Settings_Record;
      Wavelength      : Real;
      Rest_Wavelength : Real) return Result
   is (Velocity_From_Wavelength
         (Convention_Of (Item), Wavelength, Rest_Wavelength));
end Ricemath_Astro_Obs.Spectrum;
