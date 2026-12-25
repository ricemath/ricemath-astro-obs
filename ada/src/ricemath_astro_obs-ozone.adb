package body Ricemath_Astro_Obs.Ozone
  with
    SPARK_Mode => Off
    --  Float arithmetic.
is
   C_Log10_E : constant Long_Float := 0.4342944819032518;
   Log10_E   : constant Real := Real (C_Log10_E);

   Not_Finite  : aliased constant String :=
     "the result is not a finite value of the type";
   At_Least_0  : aliased constant String := "must be finite and at least 0";
   At_Least_1  : aliased constant String := "must be finite and at least 1";
   Finite_Text : aliased constant String := "must be finite";
   Need_Two    : aliased constant String := "needs at least 2 values";
   Same_Length : aliased constant String :=
     "must have the length of wavelengths";
   Increasing  : aliased constant String := "must be strictly increasing";
   In_Table    : aliased constant String := "must be inside the table";

   Dobson_Name  : aliased constant String := "dobson";
   Sigma_Name   : aliased constant String := "cross_section";
   Sigmas_Name  : aliased constant String := "cross_sections";
   Waves_Name   : aliased constant String := "wavelengths";
   Wave_Name    : aliased constant String := "wavelength";
   Depth_Name   : aliased constant String := "optical_depth";
   Airmass_Name : aliased constant String := "airmass";

   function Is_Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);

   function Bad (Name, Reason : Text) return Result
   is (Ok => False, Failure => Invalid (Name, Reason));

   function Value_Of (V : Real) return Result is
   begin
      if Is_Finite (V) then
         return (Ok => True, Value => V);
      end if;
      return (Ok => False, Failure => No_Value_Error (Not_Finite'Access));
   end Value_Of;

   function Not_Nonneg (V : Real) return Boolean
   is (not (Is_Finite (V) and then V >= 0.0));

   function Dobson_Unit return Real is
      Scale : Real := 1.0;
   begin
      for I in 1 .. 22 loop
         Scale := Scale * 10.0;
      end loop;
      return 101325.0 / (1380649.0 * 27315.0) * Scale;
   end Dobson_Unit;

   function Ozone_Column_From_Dobson (Dobson : Real) return Result is
   begin
      if Not_Nonneg (Dobson) then
         return Bad (Dobson_Name'Access, At_Least_0'Access);
      end if;
      return Value_Of (Dobson * Dobson_Unit);
   end Ozone_Column_From_Dobson;

   function Ozone_Optical_Depth (Cross_Section, Dobson : Real) return Result is
   begin
      if Not_Nonneg (Cross_Section) then
         return Bad (Sigma_Name'Access, At_Least_0'Access);
      end if;
      if Not_Nonneg (Dobson) then
         return Bad (Dobson_Name'Access, At_Least_0'Access);
      end if;
      return Value_Of (Cross_Section * (Dobson * Dobson_Unit));
   end Ozone_Optical_Depth;

   function Ozone_Cross_Section_Interpolated
     (Wavelengths, Cross_Sections : Real_Array; Wavelength : Real)
      return Result
   is
      N : constant Natural := Wavelengths'Length;
      F : constant Integer := Wavelengths'First;
      G : constant Integer := Cross_Sections'First;
   begin
      if N < 2 then
         return Bad (Waves_Name'Access, Need_Two'Access);
      end if;
      if Cross_Sections'Length /= N then
         return Bad (Sigmas_Name'Access, Same_Length'Access);
      end if;
      for I in 0 .. N - 2 loop
         declare
            A : constant Real := Wavelengths (F + I);
            B : constant Real := Wavelengths (F + I + 1);
         begin
            if not Is_Finite (A) or else not Is_Finite (B) then
               return Bad (Waves_Name'Access, Finite_Text'Access);
            end if;
            if A >= B then
               return Bad (Waves_Name'Access, Increasing'Access);
            end if;
         end;
      end loop;
      for S of Cross_Sections loop
         if Not_Nonneg (S) then
            return Bad (Sigmas_Name'Access, At_Least_0'Access);
         end if;
      end loop;
      if not Is_Finite (Wavelength) then
         return Bad (Wave_Name'Access, Finite_Text'Access);
      end if;
      for I in 0 .. N - 2 loop
         declare
            X0 : constant Real := Wavelengths (F + I);
            X1 : constant Real := Wavelengths (F + I + 1);
            S0 : constant Real := Cross_Sections (G + I);
            S1 : constant Real := Cross_Sections (G + I + 1);
         begin
            exit when Wavelength < X0;
            if Wavelength <= X1 then
               if Wavelength = X0 then
                  return (Ok => True, Value => S0);
               elsif Wavelength = X1 then
                  return (Ok => True, Value => S1);
               end if;
               return
                 Value_Of (S0 + (S1 - S0) * ((Wavelength - X0) / (X1 - X0)));
            end if;
         end;
      end loop;
      return Bad (Wave_Name'Access, In_Table'Access);
   end Ozone_Cross_Section_Interpolated;

   function Ozone_Optical_Depth_From_Table
     (Wavelengths, Cross_Sections : Real_Array; Wavelength, Dobson : Real)
      return Result
   is
      Sigma : constant Result :=
        Ozone_Cross_Section_Interpolated
          (Wavelengths, Cross_Sections, Wavelength);
   begin
      if not Sigma.Ok then
         return Sigma;
      end if;
      return Ozone_Optical_Depth (Sigma.Value, Dobson);
   end Ozone_Optical_Depth_From_Table;

   function Ozone_Extinction_Magnitude
     (Optical_Depth, Airmass : Real) return Result is
   begin
      if Not_Nonneg (Optical_Depth) then
         return Bad (Depth_Name'Access, At_Least_0'Access);
      end if;
      if not Is_Finite (Airmass) or else Airmass < 1.0 then
         return Bad (Airmass_Name'Access, At_Least_1'Access);
      end if;
      return Value_Of (5.0 * 0.5 * Log10_E * (Optical_Depth * Airmass));
   end Ozone_Extinction_Magnitude;
   function U_Unwrap (R : Result) return Real is
   begin
      if not R.Ok then
         raise Unc.Plain_Error with Message (R.Failure);
      end if;
      return R.Value;
   end U_Unwrap;

   U2_1_1 : aliased constant String := "dobson";
   function Ozone_Column_From_Dobson
     (Dobson : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Ozone_Column_From_Dobson (Dobson.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U2_1_1'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [Dobson_Unit],
           Inputs      =>
             [Dobson.Value],
           Std_Dev     =>
             [Dobson.Std_Dev],
           Correlation => Correlation);
   end Ozone_Column_From_Dobson;

   U2_2_1 : aliased constant String := "cross_section";
   U2_2_2 : aliased constant String := "dobson";
   function Ozone_Optical_Depth
     (Cross_Section, Dobson : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Ozone_Optical_Depth (Cross_Section.Value, Dobson.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U2_2_1'Access, 0.0, Real'Last),
              (U2_2_2'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [Dobson.Value * Dobson_Unit,
              Cross_Section.Value * Dobson_Unit],
           Inputs      =>
             [Cross_Section.Value,
              Dobson.Value],
           Std_Dev     =>
             [Cross_Section.Std_Dev,
              Dobson.Std_Dev],
           Correlation => Correlation);
   end Ozone_Optical_Depth;

   U2_3_1 : aliased constant String := "optical_depth";
   U2_3_2 : aliased constant String := "airmass";
   function Ozone_Extinction_Magnitude
     (Optical_Depth, Airmass : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap
          (Ozone_Extinction_Magnitude
             (Optical_Depth.Value,
               Airmass.Value));
      K : constant Real := 2.5 * Log10_E;
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U2_3_1'Access, 0.0, Real'Last),
              (U2_3_2'Access, 1.0, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [K * Airmass.Value,
              K * Optical_Depth.Value],
           Inputs      =>
             [Optical_Depth.Value,
              Airmass.Value],
           Std_Dev     =>
             [Optical_Depth.Std_Dev,
              Airmass.Std_Dev],
           Correlation => Correlation);
   end Ozone_Extinction_Magnitude;

end Ricemath_Astro_Obs.Ozone;
