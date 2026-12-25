with Ada.Directories;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Astro_Obs.Dust;
with Ricemath_Astro_Obs.Settings;
with Ricemath_Astro_Obs.Spectrum;

--  Given the spectrum reference file, when each row is replayed, then the
--  value is within 1e-13 of the scale. Given invalid inputs, then the error
--  names the input. The dust functions are checked by their rules.
package body Spectrum_Dust_Tests is
   use AUnit.Assertions;
   use Ricemath_Astro_Obs;

   package Sp is new Ricemath_Astro_Obs.Spectrum (Long_Float);
   package Sp32 is new Ricemath_Astro_Obs.Spectrum (Float);
   package Du is new Ricemath_Astro_Obs.Dust (Long_Float);
   package Du32 is new Ricemath_Astro_Obs.Dust (Float);

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding function Name (T : Case_Type) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Case_Type);

   function Fixture (Name : String) return String
   is (if Ada.Directories.Exists ("../tests/data/" & Name)
       then "../tests/data/" & Name
       else "tests/data/" & Name);

   type Cells is array (1 .. 6) of String (1 .. 80);
   type Lengths is array (1 .. 6) of Natural;

   function Close (Got, Want, Tol : Long_Float) return Boolean is
      Scale : constant Long_Float := Long_Float'Max (abs Want, 1.0e-300);
   begin
      return abs (Got - Want) / Scale <= Tol or else abs (Got - Want) < 1.0e-27;
   end Close;

   function Air_Of (Key : String) return Settings.Air_Id
   is (if Key = "ciddor" then Settings.Ciddor1996
       elsif Key = "edlen" then Settings.Edlen1953
       elsif Key = "iugg" then Settings.Iugg1999
       else Settings.Peck_Reeder1972);

   function Conv_Of (Key : String) return Sp.Velocity_Convention
   is (if Key = "radio" then Sp.Radio
       elsif Key = "optical" then Sp.Optical
       else Sp.Relativistic);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Input : Ada.Text_IO.File_Type;
      Rows  : Natural := 0;
      Head  : Boolean := True;
   begin
      Ada.Text_IO.Open (Input, Ada.Text_IO.In_File, Fixture ("spectrum.tsv"));
      while not Ada.Text_IO.End_Of_File (Input) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (Input);
            Cell  : Cells;
            Len   : Lengths := [others => 0];
            Count : Natural := 0;
            Start : Positive := Line'First;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for I in Line'First .. Line'Last + 1 loop
                  if I > Line'Last or else Line (I) = ASCII.HT then
                     Count := Count + 1;
                     Len (Count) := I - Start;
                     Cell (Count) (1 .. I - Start) := Line (Start .. I - 1);
                     Start := I + 1;
                  end if;
               end loop;
               if Head then
                  Head := False;
               else
                  declare
                     function C (I : Positive) return String
                     is (Cell (I) (1 .. Len (I)));
                     function N (I : Positive) return Long_Float
                     is (Long_Float'Value (C (I)));
                     Fn   : constant String := C (1);
                     Got  : Sp.Result;
                     Want : constant Long_Float := N (6);
                  begin
                     if Fn = "air_refractivity" then
                        Got := Sp.Air_Refractivity
                          (Sp.Air_Set (Air_Of (C (2))), N (3));
                     elsif Fn = "air_wavelength_from_vacuum" then
                        Got := Sp.Air_Wavelength_From_Vacuum
                          (Sp.Air_Set (Air_Of (C (2))), N (3));
                     elsif Fn = "vacuum_wavelength_from_air" then
                        Got := Sp.Vacuum_Wavelength_From_Air
                          (Sp.Air_Set (Air_Of (C (2))), N (3));
                     elsif Fn = "velocity_from_redshift" then
                        Got := Sp.Velocity_From_Redshift
                          (Conv_Of (C (2)), N (3));
                     elsif Fn = "velocity_from_wavelength" then
                        Got := Sp.Velocity_From_Wavelength
                          (Conv_Of (C (2)), N (3), N (4));
                     elsif Fn = "k_correction_power_law" then
                        Got := Sp.K_Correction_Power_Law (N (3), N (4));
                     else
                        Got := Sp.Log10_Nu_L_Nu (N (3), N (4), N (5));
                     end if;
                     Assert (Got.Ok, "value expected: " & Line);
                     Assert (Close (Got.Value, Want, 1.0e-13), "row: " & Line);
                     Rows := Rows + 1;
                  end;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (Input);
      Assert (Rows > 100, "too few rows replayed");
   end Test_Replay;

   procedure Test_Round_Trips (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Def : constant Settings.Settings_Record := Settings.Default;
   begin
      for Id in Settings.Air_Id loop
         declare
            Set : constant Sp.Air_Index_Set := Sp.Air_Set (Id);
            Air : constant Sp.Result :=
              Sp.Air_Wavelength_From_Vacuum (Set, 5000.0);
            Back : constant Sp.Result :=
              Sp.Vacuum_Wavelength_From_Air (Set, Air.Value);
         begin
            Assert (Air.Ok and then Back.Ok, "air round trip is a value");
            Assert (Close (Back.Value, 5000.0, 1.0e-12), "air round trip");
         end;
      end loop;
      for Cv in Sp.Velocity_Convention loop
         declare
            V : constant Sp.Result := Sp.Velocity_From_Redshift (Cv, 0.3);
            Z : constant Sp.Result := Sp.Redshift_From_Velocity (Cv, V.Value);
         begin
            Assert (V.Ok and then Z.Ok, "velocity is a value");
            Assert (Close (Z.Value, 0.3, 1.0e-12), "redshift round trip");
         end;
      end loop;
      Assert
        (Sp.Air_Refractivity_With (Def, 5000.0).Value
         = Sp.Air_Refractivity (Sp.Air_Set (Def.Air), 5000.0).Value,
         "air refractivity with the defaults");
      Assert
        (Sp.Air_Wavelength_From_Vacuum_With (Def, 5000.0).Value
         = Sp.Air_Wavelength_From_Vacuum
             (Sp.Air_Set (Settings.Ciddor1996), 5000.0).Value,
         "air wavelength with the defaults");
      Assert
        (Sp.Vacuum_Wavelength_From_Air_With (Def, 5000.0).Value
         = Sp.Vacuum_Wavelength_From_Air
             (Sp.Air_Set (Settings.Ciddor1996), 5000.0).Value,
         "vacuum wavelength with the defaults");
      Assert
        (Sp.Velocity_From_Redshift_With (Def, 0.1).Value
         = Sp.Velocity_From_Redshift (Sp.Optical, 0.1).Value,
         "velocity with the default convention");
      Assert
        (Sp.Redshift_From_Velocity_With (Def, 1000.0).Value
         = Sp.Redshift_From_Velocity (Sp.Optical, 1000.0).Value,
         "redshift with the default convention");
      Assert
        (Sp.Velocity_From_Wavelength_With (Def, 6600.0, 6562.8).Value
         = Sp.Velocity_From_Wavelength (Sp.Optical, 6600.0, 6562.8).Value,
         "velocity from wavelength with the default convention");
   end Test_Round_Trips;

   procedure Test_Widths (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      W : constant Sp.Result := Sp.Line_Width_Km_S (1.0, 5000.0);
      I : constant Sp.Result := Sp.Line_Width_Intrinsic (5.0, 3.0);
   begin
      Assert
        (W.Ok and then Close (W.Value, 299_792.458 / 5000.0, 1.0e-15),
         "line width in km/s");
      Assert (I.Ok and then Close (I.Value, 4.0, 1.0e-15), "intrinsic width");
   end Test_Widths;

   procedure Test_Spectrum_Errors
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Set  : constant Sp.Air_Index_Set := Sp.Air_Set (Settings.Ciddor1996);
      Zero : constant Long_Float := Long_Float'Value ("0.0");
      Nan  : constant Long_Float := Zero / Zero;
      Def  : constant Settings.Settings_Record := Settings.Default;
      F32  : constant Sp32.Result := Sp32.Line_Width_Km_S (-1.0, 1.0);

      procedure Names (R : Sp.Result; Want : String) is
      begin
         Assert (not R.Ok, "error expected: " & Want);
         Assert
           (R.Failure.Kind = Invalid_Input
            and then R.Failure.Name.all = Want,
            "error name: " & Want);
      end Names;
   begin
      Names (Sp.Air_Refractivity (Set, 1999.0), "vacuum_wavelength");
      Names (Sp.Air_Wavelength_From_Vacuum (Set, Nan), "vacuum_wavelength");
      Names (Sp.Vacuum_Wavelength_From_Air (Set, 10.0), "air_wavelength");
      Names (Sp.Velocity_From_Redshift (Sp.Radio, -1.0), "redshift");
      Names (Sp.Redshift_From_Velocity (Sp.Radio, 3.0e5), "velocity_km_s");
      Names (Sp.Velocity_From_Wavelength (Sp.Radio, 0.0, 1.0), "wavelength");
      Names
        (Sp.Velocity_From_Wavelength (Sp.Radio, 1.0, 0.0), "rest_wavelength");
      Names (Sp.Line_Width_Km_S (-1.0, 1.0), "width");
      Names (Sp.Line_Width_Intrinsic (1.0, -1.0), "instrumental_width");
      Names (Sp.K_Correction_Power_Law (-1.0, 0.0), "redshift");
      Names (Sp.Velocity_From_Redshift_With (Def, -2.0), "redshift");
      Names (Sp.Log10_Nu_L_Nu (0.0, 5000.0, 1.0e6), "flux_density_jy");
      Names (Sp.Log10_Nu_L_Nu (1.0, Nan, 1.0e6), "wavelength");
      Names (Sp.Log10_Nu_L_Nu (1.0, 5000.0, -1.0), "luminosity_distance_pc");
      Assert
        (Sp.Line_Width_Intrinsic (1.0, 2.0).Failure.Kind = No_Value,
         "instrumental width above observed");
      Assert (not F32.Ok, "Float form gives the error too");
   end Test_Spectrum_Errors;

   procedure Test_Dust (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Def   : constant Settings.Settings_Record := Settings.Default;
      Ccm   : constant Du.Dust_Curve := Du.Curve (Settings.Ccm89);
      Odon  : constant Du.Dust_Curve := Du.Curve (Settings.Ccm89_Odonnell94);
      Cal   : constant Du.Dust_Curve := Du.Curve (Settings.Calzetti00);
      Smc   : constant Du.Dust_Curve := Du.Curve (Settings.Smc_Bar_G03);
      One   : constant Du.Result :=
        Du.Dust_Extinction_Ratio (Ccm, 1.0 / 1.82, 3.1);
      Odon1 : constant Du.Result :=
        Du.Dust_Extinction_Ratio (Odon, 1.0 / 1.82, 3.1);
      Kc    : constant Du.Result :=
        Du.Dust_Extinction_Coefficient (Cal, 0.55, 4.05);
      Mag   : constant Du.Result :=
        Du.Dust_Extinction_Magnitude (Ccm, 0.55, 3.1, 0.2);
      Flux  : constant Du.Result :=
        Du.Flux_Corrected_For_Extinction (1.0, 1.0);
      Excs  : constant Du.Result :=
        Du.Colour_Excess_From_Line_Ratio (2.86 * 1.2, 2.86, 3.3, 2.2);
      Stel  : constant Du.Result := Du.Stellar_Colour_Excess (0.5, 0.44);
      Zero  : constant Long_Float := Long_Float'Value ("0.0");
      Nan   : constant Long_Float := Zero / Zero;
      F32   : constant Du32.Result :=
        Du32.Stellar_Colour_Excess (0.5, 0.44);

      procedure Names (R : Du.Result; Want : String) is
      begin
         Assert (not R.Ok, "error expected: " & Want);
         Assert
           (R.Failure.Kind = Invalid_Input
            and then R.Failure.Name.all = Want,
            "error name: " & Want);
      end Names;
   begin
      Assert (One.Ok and then Close (One.Value, 1.0, 1.0e-12), "ccm at 1.82");
      Assert
        (Odon1.Ok and then Close (Odon1.Value, 1.0, 1.0e-12),
         "odonnell at 1.82");
      Assert
        (Kc.Ok and then Close (Kc.Value, 4.05, 0.05), "calzetti near r_v");
      Assert (Mag.Ok, "magnitude is a value");
      Assert
        (Close
           (Mag.Value,
            Du.Dust_Extinction_Coefficient (Ccm, 0.55, 3.1).Value * 0.2,
            1.0e-15),
         "magnitude is the coefficient times E(B-V)");
      Assert
        (Flux.Ok and then Close (Flux.Value, 2.5118864315095801, 1.0e-14),
         "flux correction");
      Assert
        (Excs.Ok
         and then Close
                    (Excs.Value, 2.5 * 0.0791812460476248 / (-1.1), 1.0e-9),
         "colour excess from the line ratio");
      Assert (Stel.Ok and then Close (Stel.Value, 0.22, 1.0e-15), "stellar");
      Assert (F32.Ok, "Float form gives a value");
      Assert (Du.Dust_Extinction_Ratio (Smc, 0.2, 2.74).Ok, "smc in range");
      Names (Du.Dust_Extinction_Ratio (Ccm, 0.0, 3.1), "wavelength_um");
      Names (Du.Dust_Extinction_Ratio (Ccm, 0.55, Nan), "r_v");
      Names (Du.Dust_Extinction_Ratio (Ccm, 50.0, 3.1), "wavelength_um");
      Names (Du.Dust_Extinction_Ratio (Cal, 5.0, 4.05), "wavelength_um");
      Names (Du.Dust_Extinction_Ratio (Smc, 0.55, 2.74), "wavelength_um");
      Names
        (Du.Dust_Extinction_Magnitude (Ccm, 0.55, 3.1, Nan), "colour_excess");
      Names (Du.Flux_Corrected_For_Extinction (Nan, 1.0), "flux");
      Names (Du.Flux_Corrected_For_Extinction (1.0, Nan), "extinction_magnitude");
      Names (Du.Colour_Excess_From_Line_Ratio (0.0, 1.0, 1.0, 2.0), "observed_ratio");
      Names (Du.Stellar_Colour_Excess (Nan, 0.44), "nebular_colour_excess");
      Names (Du.Stellar_Colour_Excess (0.5, 0.0), "stellar_to_nebular");
      Assert
        (Du.Colour_Excess_From_Line_Ratio (1.0, 1.0, 2.0, 2.0).Failure.Kind
         = No_Value,
         "equal coefficients");
      Assert
        (Du.Dust_Extinction_Ratio_With (Def, 0.55).Value
         = Du.Dust_Extinction_Ratio (Odon, 0.55, 3.1).Value,
         "ratio with the defaults");
      Assert
        (Du.Dust_Extinction_Coefficient_With (Def, 0.55).Value
         = Du.Dust_Extinction_Coefficient (Odon, 0.55, 3.1).Value,
         "coefficient with the defaults");
      Assert
        (Du.Dust_Extinction_Magnitude_With (Def, 0.55, 0.2).Value
         = Du.Dust_Extinction_Magnitude (Odon, 0.55, 3.1, 0.2).Value,
         "magnitude with the defaults");
      Assert
        (Du.Stellar_Colour_Excess_With (Def, 0.5).Value
         = Du.Stellar_Colour_Excess (0.5, 0.44).Value,
         "stellar with the defaults");
   end Test_Dust;

   overriding function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Spectrum and dust");
   end Name;

   overriding procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Replay'Access, "Spectrum rows replay");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Round_Trips'Access, "Spectrum round trips and _with forms");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Widths'Access, "Line widths");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Spectrum_Errors'Access, "Spectrum errors name the input");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Dust'Access, "Dust rules, errors and _with forms");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Item   : constant AUnit.Test_Cases.Test_Case_Access := new Case_Type;
   begin
      Result.Add_Test (Item);
      return Result;
   end Suite;
end Spectrum_Dust_Tests;
