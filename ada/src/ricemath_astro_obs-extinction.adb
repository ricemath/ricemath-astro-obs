with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Astro_Obs.Extinction
  with
    SPARK_Mode => Off
    --  Float arithmetic and float math functions.
is
   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);

   --  Constants that Rust builds from f64 values, rounded to Real.
   C_Log10_E : constant Long_Float := 0.4342944819032518;
   C_Ln_10   : constant Long_Float := 2.302585092994046;
   Log10_E   : constant Real := Real (C_Log10_E);
   Ln_10     : constant Real := Real (C_Ln_10);

   Not_Finite    : aliased constant String :=
     "the result is not a finite value of the type";
   Finite_Text   : aliased constant String := "must be finite";
   Positive_Text : aliased constant String :=
     "must be finite and greater than 0";
   At_Least_0    : aliased constant String := "must be at least 0";
   Same_Length   : aliased constant String :=
     "must have the same length as airmass";
   Two_Points    : aliased constant String :=
     "must contain at least two points";
   No_Variance   : aliased constant String :=
     "airmass must have nonzero centered variance";

   Magnitude_Name    : aliased constant String := "magnitude";
   Coefficient_Name  : aliased constant String := "coefficient";
   Airmass_Name      : aliased constant String := "airmass";
   Depth_Name        : aliased constant String := "optical_depth";
   Tau_Ref_Name      : aliased constant String := "tau_ref";
   Wave_Name         : aliased constant String := "wavelength";
   Wave_Ref_Name     : aliased constant String := "wavelength_ref";
   Exponent_Name     : aliased constant String := "exponent";
   Tau_1_Name        : aliased constant String := "tau_1";
   Wave_1_Name       : aliased constant String := "wavelength_1";
   Tau_2_Name        : aliased constant String := "tau_2";
   Wave_2_Name       : aliased constant String := "wavelength_2";
   Pressure_Name     : aliased constant String := "pressure";
   Pressure_Ref_Name : aliased constant String := "pressure_ref";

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

   --  The checks of src/error.rs. They return True when the input is bad.
   function Not_Ok_Finite (V : Real) return Boolean
   is (not Is_Finite (V));

   function Not_Ok_Positive (V : Real) return Boolean
   is (not (Is_Finite (V) and then V > 0.0));

   function Not_Ok_Closed (V : Real) return Boolean
   is (not Is_Finite (V) or else not (V >= 0.0 and then V <= Real'Last));

   function Magnitude_Result
     (Magnitude, Coefficient, Airmass : Real; Sign : Real) return Result is
   begin
      if Not_Ok_Finite (Magnitude) then
         return Bad (Magnitude_Name'Access, Finite_Text'Access);
      end if;
      if Not_Ok_Finite (Coefficient) then
         return Bad (Coefficient_Name'Access, Finite_Text'Access);
      end if;
      if Not_Ok_Closed (Airmass) then
         return Bad (Airmass_Name'Access, At_Least_0'Access);
      end if;
      return Value_Of (Magnitude + Sign * (Coefficient * Airmass));
   end Magnitude_Result;

   function Observed_Magnitude
     (Magnitude, Coefficient, Airmass : Real) return Result
   is (Magnitude_Result (Magnitude, Coefficient, Airmass, 1.0));

   function Extra_Atmospheric_Magnitude
     (Magnitude, Coefficient, Airmass : Real) return Result
   is (Magnitude_Result (Magnitude, Coefficient, Airmass, -1.0));

   function Transmission (Optical_Depth, Airmass : Real) return Result is
   begin
      if Not_Ok_Closed (Optical_Depth) then
         return Bad (Depth_Name'Access, At_Least_0'Access);
      end if;
      if Not_Ok_Closed (Airmass) then
         return Bad (Airmass_Name'Access, At_Least_0'Access);
      end if;
      return Value_Of (Fns.Exp (-(Optical_Depth * Airmass)));
   end Transmission;

   function Extinction_From_Optical_Depth (Optical_Depth : Real) return Result
   is
   begin
      if Not_Ok_Finite (Optical_Depth) then
         return Bad (Depth_Name'Access, Finite_Text'Access);
      end if;
      return Value_Of (5.0 * 0.5 * Log10_E * Optical_Depth);
   end Extinction_From_Optical_Depth;

   function Optical_Depth_From_Extinction (Coefficient : Real) return Result is
   begin
      if Not_Ok_Finite (Coefficient) then
         return Bad (Coefficient_Name'Access, Finite_Text'Access);
      end if;
      return Value_Of (2.0 / 5.0 * Ln_10 * Coefficient);
   end Optical_Depth_From_Extinction;

   function Langley_Fit (Airmass, Magnitude : Real_Array) return Fit_Result is
      function Fail (Name, Reason : Text) return Fit_Result
      is (Ok => False, Failure => Invalid (Name, Reason));

      Sx, Sy, N, Mx, My, Sxx, Sxy, Dx, Slope, Intercept : Real;
      Varying                                           : Boolean := False;
      Slope_R, Intercept_R                              : Result;
   begin
      if Airmass'Length /= Magnitude'Length then
         return Fail (Magnitude_Name'Access, Same_Length'Access);
      end if;
      if Airmass'Length < 2 then
         return Fail (Airmass_Name'Access, Two_Points'Access);
      end if;
      for X of Airmass loop
         if Not_Ok_Finite (X) then
            return Fail (Airmass_Name'Access, Finite_Text'Access);
         end if;
      end loop;
      for Y of Magnitude loop
         if Not_Ok_Finite (Y) then
            return Fail (Magnitude_Name'Access, Finite_Text'Access);
         end if;
      end loop;
      Sx := 0.0;
      Sy := 0.0;
      N := 0.0;
      for I in 0 .. Airmass'Length - 1 loop
         Sx := Sx + Airmass (Airmass'First + I);
         Sy := Sy + Magnitude (Magnitude'First + I);
         N := N + 1.0;
         if abs (Airmass (Airmass'First + I) - Airmass (Airmass'First)) > 0.0
         then
            Varying := True;
         end if;
      end loop;
      Mx := Sx / N;
      My := Sy / N;
      Sxx := 0.0;
      Sxy := 0.0;
      for I in 0 .. Airmass'Length - 1 loop
         Dx := Airmass (Airmass'First + I) - Mx;
         Sxx := Sxx + Dx * Dx;
         Sxy := Sxy + Dx * (Magnitude (Magnitude'First + I) - My);
      end loop;
      if not Varying or else Sxx <= 0.0 then
         return (Ok => False, Failure => No_Value_Error (No_Variance'Access));
      end if;
      Slope_R := Value_Of (Sxy / Sxx);
      if not Slope_R.Ok then
         return (Ok => False, Failure => Slope_R.Failure);
      end if;
      Slope := Slope_R.Value;
      Intercept_R := Value_Of (My - Slope * Mx);
      if not Intercept_R.Ok then
         return (Ok => False, Failure => Intercept_R.Failure);
      end if;
      Intercept := Intercept_R.Value;
      return (Ok => True, Fit => (Slope => Slope, Intercept => Intercept));
   end Langley_Fit;

   function Optical_Depth_Power_Law
     (Tau_Ref, Wavelength, Wavelength_Ref, Exponent : Real) return Result is
   begin
      if Not_Ok_Closed (Tau_Ref) then
         return Bad (Tau_Ref_Name'Access, At_Least_0'Access);
      end if;
      if Not_Ok_Positive (Wavelength) then
         return Bad (Wave_Name'Access, Positive_Text'Access);
      end if;
      if Not_Ok_Positive (Wavelength_Ref) then
         return Bad (Wave_Ref_Name'Access, Positive_Text'Access);
      end if;
      if Not_Ok_Finite (Exponent) then
         return Bad (Exponent_Name'Access, Finite_Text'Access);
      end if;
      return
        Value_Of
          (Tau_Ref
           * Fns.Exp (-(Exponent * Fns.Log (Wavelength / Wavelength_Ref))));
   end Optical_Depth_Power_Law;

   function Angstrom_Exponent
     (Tau_1, Wavelength_1, Tau_2, Wavelength_2 : Real) return Result is
   begin
      if Not_Ok_Positive (Tau_1) then
         return Bad (Tau_1_Name'Access, Positive_Text'Access);
      end if;
      if Not_Ok_Positive (Wavelength_1) then
         return Bad (Wave_1_Name'Access, Positive_Text'Access);
      end if;
      if Not_Ok_Positive (Tau_2) then
         return Bad (Tau_2_Name'Access, Positive_Text'Access);
      end if;
      if Not_Ok_Positive (Wavelength_2) then
         return Bad (Wave_2_Name'Access, Positive_Text'Access);
      end if;
      return
        Value_Of
          (Fns.Log (Tau_1 / Tau_2) / Fns.Log (Wavelength_2 / Wavelength_1));
   end Angstrom_Exponent;

   function Rayleigh_Optical_Depth
     (Tau_Ref, Wavelength, Wavelength_Ref, Pressure, Pressure_Ref : Real)
      return Result
   is
      R : Real;
   begin
      if Not_Ok_Closed (Tau_Ref) then
         return Bad (Tau_Ref_Name'Access, At_Least_0'Access);
      end if;
      if Not_Ok_Positive (Wavelength) then
         return Bad (Wave_Name'Access, Positive_Text'Access);
      end if;
      if Not_Ok_Positive (Wavelength_Ref) then
         return Bad (Wave_Ref_Name'Access, Positive_Text'Access);
      end if;
      if Not_Ok_Closed (Pressure) then
         return Bad (Pressure_Name'Access, At_Least_0'Access);
      end if;
      if Not_Ok_Positive (Pressure_Ref) then
         return Bad (Pressure_Ref_Name'Access, Positive_Text'Access);
      end if;
      R := Wavelength_Ref / Wavelength;
      return
        Value_Of ((Tau_Ref * (Pressure / Pressure_Ref)) * ((R * R) * (R * R)));
   end Rayleigh_Optical_Depth;
   U_Log10_E : constant Real := Real (0.4342944819032518);

   function U_Unwrap (R : Result) return Real is
   begin
      if not R.Ok then
         raise Unc.Plain_Error with Message (R.Failure);
      end if;
      return R.Value;
   end U_Unwrap;

   U_N_Angstrom_Exponent_1 : aliased constant String := "tau_1";
   U_N_Angstrom_Exponent_2 : aliased constant String := "wavelength_1";
   U_N_Angstrom_Exponent_3 : aliased constant String := "tau_2";
   U_N_Angstrom_Exponent_4 : aliased constant String := "wavelength_2";
   function Angstrom_Exponent
     (Tau_1, Wavelength_1, Tau_2, Wavelength_2 : Unc.Measured;
      Correlation                              : Unc.Matrix :=
        Unc.Identity (4)) return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap
          (Angstrom_Exponent
             (Tau_1.Value,
              Wavelength_1.Value,
              Tau_2.Value,
              Wavelength_2.Value));
      L : constant Real := Fns.Log (Wavelength_2.Value / Wavelength_1.Value);
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Angstrom_Exponent_1'Access, 0.0, Real'Last),
              (U_N_Angstrom_Exponent_2'Access, 0.0, Real'Last),
              (U_N_Angstrom_Exponent_3'Access, 0.0, Real'Last),
              (U_N_Angstrom_Exponent_4'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [1.0 / (Tau_1.Value * L),
              X / (L * Wavelength_1.Value),
              -1.0 / (Tau_2.Value * L),
              -X / (L * Wavelength_2.Value)],
           Inputs      =>
             [Tau_1.Value,
              Wavelength_1.Value,
              Tau_2.Value,
              Wavelength_2.Value],
           Std_Dev     =>
             [Tau_1.Std_Dev,
              Wavelength_1.Std_Dev,
              Tau_2.Std_Dev,
              Wavelength_2.Std_Dev],
           Correlation => Correlation);
   end Angstrom_Exponent;

   U_N_Extinction_From_Optical_Depth_1 : aliased constant String :=
     "optical_depth";
   function Extinction_From_Optical_Depth
     (Optical_Depth : Unc.Measured;
      Correlation   : Unc.Matrix := Unc.Identity (1)) return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Extinction_From_Optical_Depth (Optical_Depth.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Extinction_From_Optical_Depth_1'Access,
               -Real'Last,
               Real'Last)],
           Plain_Value => X,
           Gradient    => [2.5 * U_Log10_E],
           Inputs      => [Optical_Depth.Value],
           Std_Dev     => [Optical_Depth.Std_Dev],
           Correlation => Correlation);
   end Extinction_From_Optical_Depth;

   U_N_Extra_Atmospheric_Magnitude_1 : aliased constant String := "magnitude";
   U_N_Extra_Atmospheric_Magnitude_2 : aliased constant String :=
     "coefficient";
   U_N_Extra_Atmospheric_Magnitude_3 : aliased constant String := "airmass";
   function Extra_Atmospheric_Magnitude
     (Magnitude, Coefficient, Airmass : Unc.Measured;
      Correlation                     : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap
          (Extra_Atmospheric_Magnitude
             (Magnitude.Value, Coefficient.Value, Airmass.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Extra_Atmospheric_Magnitude_1'Access,
               -Real'Last,
               Real'Last),
              (U_N_Extra_Atmospheric_Magnitude_2'Access,
               -Real'Last,
               Real'Last),
              (U_N_Extra_Atmospheric_Magnitude_3'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    => [1.0, -Airmass.Value, -Coefficient.Value],
           Inputs      => [Magnitude.Value, Coefficient.Value, Airmass.Value],
           Std_Dev     =>
             [Magnitude.Std_Dev, Coefficient.Std_Dev, Airmass.Std_Dev],
           Correlation => Correlation);
   end Extra_Atmospheric_Magnitude;

   U2_5_1 : aliased constant String := "magnitude";
   U2_5_2 : aliased constant String := "coefficient";
   U2_5_3 : aliased constant String := "airmass";
   function Observed_Magnitude
     (Magnitude, Coefficient, Airmass : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap
          (Observed_Magnitude
             (Magnitude.Value,
               Coefficient.Value,
               Airmass.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U2_5_1'Access, -Real'Last, Real'Last),
              (U2_5_2'Access, -Real'Last, Real'Last),
              (U2_5_3'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [1.0,
              Airmass.Value,
              Coefficient.Value],
           Inputs      =>
             [Magnitude.Value,
              Coefficient.Value,
              Airmass.Value],
           Std_Dev     =>
             [Magnitude.Std_Dev,
              Coefficient.Std_Dev,
              Airmass.Std_Dev],
           Correlation => Correlation);
   end Observed_Magnitude;

   U2_6_1 : aliased constant String := "optical_depth";
   U2_6_2 : aliased constant String := "airmass";
   function Transmission
     (Optical_Depth, Airmass : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Transmission (Optical_Depth.Value, Airmass.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U2_6_1'Access, 0.0, Real'Last),
              (U2_6_2'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [-Airmass.Value * X,
              -Optical_Depth.Value * X],
           Inputs      =>
             [Optical_Depth.Value,
              Airmass.Value],
           Std_Dev     =>
             [Optical_Depth.Std_Dev,
              Airmass.Std_Dev],
           Correlation => Correlation);
   end Transmission;

   U2_7_1 : aliased constant String := "coefficient";
   function Optical_Depth_From_Extinction
     (Coefficient : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Optical_Depth_From_Extinction (Coefficient.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U2_7_1'Access, -Real'Last, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [0.4 * Ln_10],
           Inputs      =>
             [Coefficient.Value],
           Std_Dev     =>
             [Coefficient.Std_Dev],
           Correlation => Correlation);
   end Optical_Depth_From_Extinction;

   U2_8_1 : aliased constant String := "tau_ref";
   U2_8_2 : aliased constant String := "wavelength";
   U2_8_3 : aliased constant String := "wavelength_ref";
   U2_8_4 : aliased constant String := "exponent";
   function Optical_Depth_Power_Law
     (Tau_Ref, Wavelength, Wavelength_Ref, Exponent : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (4))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap
          (Optical_Depth_Power_Law
             (Tau_Ref.Value,
               Wavelength.Value,
               Wavelength_Ref.Value,
               Exponent.Value));
      L : constant Real := Fns.Log (Wavelength.Value / Wavelength_Ref.Value);
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U2_8_1'Access, 0.0, Real'Last),
              (U2_8_2'Access, 0.0, Real'Last),
              (U2_8_3'Access, 0.0, Real'Last),
              (U2_8_4'Access, -Real'Last, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [Fns.Exp (-(Exponent.Value * L)),
              -Exponent.Value * X / Wavelength.Value,
              Exponent.Value * X / Wavelength_Ref.Value,
              -L * X],
           Inputs      =>
             [Tau_Ref.Value,
              Wavelength.Value,
              Wavelength_Ref.Value,
              Exponent.Value],
           Std_Dev     =>
             [Tau_Ref.Std_Dev,
              Wavelength.Std_Dev,
              Wavelength_Ref.Std_Dev,
              Exponent.Std_Dev],
           Correlation => Correlation);
   end Optical_Depth_Power_Law;

   U2_9_1 : aliased constant String := "tau_ref";
   U2_9_2 : aliased constant String := "wavelength";
   U2_9_3 : aliased constant String := "wavelength_ref";
   U2_9_4 : aliased constant String := "pressure";
   U2_9_5 : aliased constant String := "pressure_ref";
   function Rayleigh_Optical_Depth
     (Tau_Ref,
      Wavelength,
      Wavelength_Ref,
      Pressure,
      Pressure_Ref : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (5))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap
          (Rayleigh_Optical_Depth
             (Tau_Ref.Value,
               Wavelength.Value,
               Wavelength_Ref.Value,
               Pressure.Value,
               Pressure_Ref.Value));
      R  : constant Real := Wavelength_Ref.Value / Wavelength.Value;
      R4 : constant Real := (R * R) * (R * R);
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U2_9_1'Access, 0.0, Real'Last),
              (U2_9_2'Access, 0.0, Real'Last),
              (U2_9_3'Access, 0.0, Real'Last),
              (U2_9_4'Access, 0.0, Real'Last),
              (U2_9_5'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [(Pressure.Value / Pressure_Ref.Value) * R4,
              -4.0 * X / Wavelength.Value,
              4.0 * X / Wavelength_Ref.Value,
              Tau_Ref.Value * R4 / Pressure_Ref.Value,
              -X / Pressure_Ref.Value],
           Inputs      =>
             [Tau_Ref.Value,
              Wavelength.Value,
              Wavelength_Ref.Value,
              Pressure.Value,
              Pressure_Ref.Value],
           Std_Dev     =>
             [Tau_Ref.Std_Dev,
              Wavelength.Std_Dev,
              Wavelength_Ref.Std_Dev,
              Pressure.Std_Dev,
              Pressure_Ref.Std_Dev],
           Correlation => Correlation);
   end Rayleigh_Optical_Depth;

end Ricemath_Astro_Obs.Extinction;
