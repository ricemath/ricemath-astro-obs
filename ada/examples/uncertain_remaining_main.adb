--  Checks the Measured overloads of the remaining Ada uncertainty forms
--  against the reference table.
--  Usage: uncertain_remaining_main <path to uncertain_reference.tsv>
with Ada.Command_Line;
with Ada.Exceptions;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with Uncertain_Remaining;

procedure Uncertain_Remaining_Main is
   package U renames Uncertain_Remaining;
   package Fns renames Ada.Numerics.Long_Elementary_Functions;
   type Vec is array (Positive range <>) of Long_Float;
   type Out_Rec (N : Positive) is record
      Value, Std_Dev : Long_Float;
      Gradient       : Vec (1 .. N);
      Note           : String (1 .. 40) := [others => ' '];
      Last           : Natural := 0;
   end record;
   function Pack (V, S : Long_Float; G : Vec; Img : String) return Out_Rec is
      R : Out_Rec (G'Length);
   begin
      R.Value := V;
      R.Std_Dev := S;
      R.Gradient := G;
      R.Last := Img'Length;
      R.Note (1 .. Img'Length) := Img;
      return R;
   end Pack;
   package Extinction_Unc renames U.Extinction.Unc;
   function Conv (P : Extinction_Unc.Propagated) return Out_Rec
   is (Pack (P.Value, P.Std_Dev, Vec (P.Gradient), Extinction_Unc.Image (P)));
   package Flux_Density_Unc renames U.Flux_Density.Unc;
   function Conv (P : Flux_Density_Unc.Propagated) return Out_Rec
   is (Pack (P.Value, P.Std_Dev, Vec (P.Gradient), Flux_Density_Unc.Image (P)));
   package Horizon_Unc renames U.Horizon.Unc;
   function Conv (P : Horizon_Unc.Propagated) return Out_Rec
   is (Pack (P.Value, P.Std_Dev, Vec (P.Gradient), Horizon_Unc.Image (P)));
   package Magnitude_Unc renames U.Magnitude.Unc;
   function Conv (P : Magnitude_Unc.Propagated) return Out_Rec
   is (Pack (P.Value, P.Std_Dev, Vec (P.Gradient), Magnitude_Unc.Image (P)));
   package Ozone_Unc renames U.Ozone.Unc;
   function Conv (P : Ozone_Unc.Propagated) return Out_Rec
   is (Pack (P.Value, P.Std_Dev, Vec (P.Gradient), Ozone_Unc.Image (P)));
   package Platescale_Unc renames U.Platescale.Unc;
   function Conv (P : Platescale_Unc.Propagated) return Out_Rec
   is (Pack (P.Value, P.Std_Dev, Vec (P.Gradient), Platescale_Unc.Image (P)));
   package Refraction_Unc renames U.Refraction.Unc;
   function Conv (P : Refraction_Unc.Propagated) return Out_Rec
   is (Pack (P.Value, P.Std_Dev, Vec (P.Gradient), Refraction_Unc.Image (P)));
   package Snr_Unc renames U.Snr.Unc;
   function Conv (P : Snr_Unc.Propagated) return Out_Rec
   is (Pack (P.Value, P.Std_Dev, Vec (P.Gradient), Snr_Unc.Image (P)));

   Failures : Natural := 0;
   Rows     : Natural := 0;

   procedure Check (Ok : Boolean; What : String) is
   begin
      if not Ok then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAIL: " & What);
      end if;
   end Check;

   function Near (A, B : Long_Float; Tol : Long_Float := 1.0E-9) return Boolean
   is (abs (A - B) <= Tol * abs B + 1.0E-15);

   function Fields (Line : String) return Vec is
      R     : Vec (1 .. 16) := [others => 0.0];
      Col   : Natural := 1;
      First : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT or else I = Line'Last then
            declare
               Last : constant Natural :=
                 (if Line (I) = ASCII.HT then I - 1 else I);
            begin
               if Col >= 3 and then Col <= 18 and then Last >= First then
                  R (Col - 2) := Long_Float'Value (Line (First .. Last));
               end if;
            end;
            Col := Col + 1;
            First := I + 1;
         end if;
      end loop;
      return R;
   end Fields;

   function Count (Name : String) return Natural
   is (
       if Name = "observed_magnitude" then 3
       elsif Name = "transmission" then 2
       elsif Name = "optical_depth_from_extinction" then 1
       elsif Name = "optical_depth_power_law" then 4
       elsif Name = "rayleigh_optical_depth" then 5
       elsif Name = "ozone_column_from_dobson" then 1
       elsif Name = "ozone_optical_depth" then 2
       elsif Name = "ozone_extinction_magnitude" then 2
       elsif Name = "plate_scale" then 1
       elsif Name = "size_from_angle" then 2
       elsif Name = "refraction_from_apparent" then 2
       elsif Name = "refraction_from_true" then 2
       elsif Name = "refraction_tan_series" then 3
       elsif Name = "refraction_shell_from_apparent" then 3
       elsif Name = "refraction_shell_from_true" then 3
       elsif Name = "signal_to_noise" then 6
       elsif Name = "signal_to_noise_ccd" then 8
       elsif Name = "st_magnitude" then 1
       elsif Name = "surface_brightness" then 2
       elsif Name = "magnitude_from_flux_ratio" then 1
       elsif Name = "magnitude_sum" then 2
       elsif Name = "magnitude_per_pixel" then 2
       elsif Name = "zenith_distance" then 3
       elsif Name = "parallactic_angle" then 3
       elsif Name = "zenith_distance_rate" then 3
       elsif Name = "parallactic_angle_rate" then 3
       else 0);

   function M_Extinction (V : Vec; I : Positive; S : Long_Float := 1.0) return Extinction_Unc.Measured
   is (Extinction_Unc.Make (V (I), S));
   function M_Flux_Density (V : Vec; I : Positive; S : Long_Float := 1.0) return Flux_Density_Unc.Measured
   is (Flux_Density_Unc.Make (V (I), S));
   function M_Horizon (V : Vec; I : Positive; S : Long_Float := 1.0) return Horizon_Unc.Measured
   is (Horizon_Unc.Make (V (I), S));
   function M_Magnitude (V : Vec; I : Positive; S : Long_Float := 1.0) return Magnitude_Unc.Measured
   is (Magnitude_Unc.Make (V (I), S));
   function M_Ozone (V : Vec; I : Positive; S : Long_Float := 1.0) return Ozone_Unc.Measured
   is (Ozone_Unc.Make (V (I), S));
   function M_Platescale (V : Vec; I : Positive; S : Long_Float := 1.0) return Platescale_Unc.Measured
   is (Platescale_Unc.Make (V (I), S));
   function M_Refraction (V : Vec; I : Positive; S : Long_Float := 1.0) return Refraction_Unc.Measured
   is (Refraction_Unc.Make (V (I), S));
   function M_Snr (V : Vec; I : Positive; S : Long_Float := 1.0) return Snr_Unc.Measured
   is (Snr_Unc.Make (V (I), S));

   --  The plain value of a function, for the check of the bits.
   function Plain (Name : String; V : Vec) return Long_Float is
      Ok : Boolean := True;
      X  : Long_Float := 0.0;
   begin
      if Name = "observed_magnitude" then
         declare
            R : constant U.Extinction.Result := U.Extinction.Observed_Magnitude (V (1), V (2), V (3));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "transmission" then
         declare
            R : constant U.Extinction.Result := U.Extinction.Transmission (V (1), V (2));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "optical_depth_from_extinction" then
         declare
            R : constant U.Extinction.Result := U.Extinction.Optical_Depth_From_Extinction (V (1));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "optical_depth_power_law" then
         declare
            R : constant U.Extinction.Result := U.Extinction.Optical_Depth_Power_Law (V (1), V (2), V (3), V (4));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "rayleigh_optical_depth" then
         declare
            R : constant U.Extinction.Result := U.Extinction.Rayleigh_Optical_Depth (V (1), V (2), V (3), V (4), V (5));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "ozone_column_from_dobson" then
         declare
            R : constant U.Ozone.Result := U.Ozone.Ozone_Column_From_Dobson (V (1));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "ozone_optical_depth" then
         declare
            R : constant U.Ozone.Result := U.Ozone.Ozone_Optical_Depth (V (1), V (2));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "ozone_extinction_magnitude" then
         declare
            R : constant U.Ozone.Result := U.Ozone.Ozone_Extinction_Magnitude (V (1), V (2));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "plate_scale" then
         declare
            R : constant U.Platescale.Result := U.Platescale.Plate_Scale (V (1));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "size_from_angle" then
         declare
            R : constant U.Platescale.Result := U.Platescale.Size_From_Angle (V (1), V (2));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "refraction_from_apparent" then
         declare
            R : constant U.Refraction.Result := U.Refraction.Refraction_From_Apparent (V (1), V (2));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "refraction_from_true" then
         declare
            R : constant U.Refraction.Result := U.Refraction.Refraction_From_True (V (1), V (2));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "refraction_tan_series" then
         declare
            R : constant U.Refraction.Result := U.Refraction.Refraction_Tan_Series (V (1), V (2), V (3));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "refraction_shell_from_apparent" then
         declare
            R : constant U.Refraction.Result := U.Refraction.Refraction_Shell_From_Apparent (V (1), V (2), V (3));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "refraction_shell_from_true" then
         declare
            R : constant U.Refraction.Result := U.Refraction.Refraction_Shell_From_True (V (1), V (2), V (3));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "signal_to_noise" then
         declare
            R : constant U.Snr.Result := U.Snr.Signal_To_Noise (V (1), V (2), V (3), V (4), V (5), V (6));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "signal_to_noise_ccd" then
         declare
            R : constant U.Snr.Result := U.Snr.Signal_To_Noise_Ccd (V (1), V (2), V (3), V (4), V (5), V (6), V (7), V (8));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "st_magnitude" then
         declare
            R : constant U.Flux_Density.Result := U.Flux_Density.St_Magnitude (V (1));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "surface_brightness" then
         declare
            R : constant U.Magnitude.Result := U.Magnitude.Surface_Brightness (V (1), V (2));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "magnitude_from_flux_ratio" then
         declare
            R : constant U.Magnitude.Result := U.Magnitude.Magnitude_From_Flux_Ratio (V (1));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "magnitude_sum" then
         declare
            R : constant U.Magnitude.Result := U.Magnitude.Magnitude_Sum (V (1), V (2));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "magnitude_per_pixel" then
         declare
            R : constant U.Magnitude.Result := U.Magnitude.Magnitude_Per_Pixel (V (1), V (2));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "zenith_distance" then
         declare
            R : constant U.Horizon.Result := U.Horizon.Zenith_Distance (V (1), V (2), V (3));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "parallactic_angle" then
         declare
            R : constant U.Horizon.Result := U.Horizon.Parallactic_Angle (V (1), V (2), V (3));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "zenith_distance_rate" then
         declare
            R : constant U.Horizon.Result := U.Horizon.Zenith_Distance_Rate (V (1), V (2), V (3));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      elsif Name = "parallactic_angle_rate" then
         declare
            R : constant U.Horizon.Result := U.Horizon.Parallactic_Angle_Rate (V (1), V (2), V (3));
         begin
            Ok := R.Ok;
            if R.Ok then
               X := R.Value;
            end if;
         end;
      end if;
      return (if Ok then X else Long_Float'Last);
   end Plain;

   function Call (Name : String; V : Vec; Sd : Vec; Corr : Boolean) return Out_Rec is
   begin
      if Name = "observed_magnitude" then
         declare
            Cm : Extinction_Unc.Matrix (1 .. 3, 1 .. 3) := Extinction_Unc.Identity (3);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Extinction.Observed_Magnitude (M_Extinction (V, 1, Sd (1)), M_Extinction (V, 2, Sd (2)), M_Extinction (V, 3, Sd (3)), Cm));
         end;
      elsif Name = "transmission" then
         declare
            Cm : Extinction_Unc.Matrix (1 .. 2, 1 .. 2) := Extinction_Unc.Identity (2);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Extinction.Transmission (M_Extinction (V, 1, Sd (1)), M_Extinction (V, 2, Sd (2)), Cm));
         end;
      elsif Name = "optical_depth_from_extinction" then
         declare
            Cm : constant Extinction_Unc.Matrix (1 .. 1, 1 .. 1) := Extinction_Unc.Identity (1);
         begin
            return Conv (U.Extinction.Optical_Depth_From_Extinction (M_Extinction (V, 1, Sd (1)), Cm));
         end;
      elsif Name = "optical_depth_power_law" then
         declare
            Cm : Extinction_Unc.Matrix (1 .. 4, 1 .. 4) := Extinction_Unc.Identity (4);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Extinction.Optical_Depth_Power_Law (M_Extinction (V, 1, Sd (1)), M_Extinction (V, 2, Sd (2)), M_Extinction (V, 3, Sd (3)), M_Extinction (V, 4, Sd (4)), Cm));
         end;
      elsif Name = "rayleigh_optical_depth" then
         declare
            Cm : Extinction_Unc.Matrix (1 .. 5, 1 .. 5) := Extinction_Unc.Identity (5);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Extinction.Rayleigh_Optical_Depth (M_Extinction (V, 1, Sd (1)), M_Extinction (V, 2, Sd (2)), M_Extinction (V, 3, Sd (3)), M_Extinction (V, 4, Sd (4)), M_Extinction (V, 5, Sd (5)), Cm));
         end;
      elsif Name = "ozone_column_from_dobson" then
         declare
            Cm : constant Ozone_Unc.Matrix (1 .. 1, 1 .. 1) := Ozone_Unc.Identity (1);
         begin
            return Conv (U.Ozone.Ozone_Column_From_Dobson (M_Ozone (V, 1, Sd (1)), Cm));
         end;
      elsif Name = "ozone_optical_depth" then
         declare
            Cm : Ozone_Unc.Matrix (1 .. 2, 1 .. 2) := Ozone_Unc.Identity (2);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Ozone.Ozone_Optical_Depth (M_Ozone (V, 1, Sd (1)), M_Ozone (V, 2, Sd (2)), Cm));
         end;
      elsif Name = "ozone_extinction_magnitude" then
         declare
            Cm : Ozone_Unc.Matrix (1 .. 2, 1 .. 2) := Ozone_Unc.Identity (2);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Ozone.Ozone_Extinction_Magnitude (M_Ozone (V, 1, Sd (1)), M_Ozone (V, 2, Sd (2)), Cm));
         end;
      elsif Name = "plate_scale" then
         declare
            Cm : constant Platescale_Unc.Matrix (1 .. 1, 1 .. 1) := Platescale_Unc.Identity (1);
         begin
            return Conv (U.Platescale.Plate_Scale (M_Platescale (V, 1, Sd (1)), Cm));
         end;
      elsif Name = "size_from_angle" then
         declare
            Cm : Platescale_Unc.Matrix (1 .. 2, 1 .. 2) := Platescale_Unc.Identity (2);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Platescale.Size_From_Angle (M_Platescale (V, 1, Sd (1)), M_Platescale (V, 2, Sd (2)), Cm));
         end;
      elsif Name = "refraction_from_apparent" then
         declare
            Cm : Refraction_Unc.Matrix (1 .. 2, 1 .. 2) := Refraction_Unc.Identity (2);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Refraction.Refraction_From_Apparent (M_Refraction (V, 1, Sd (1)), M_Refraction (V, 2, Sd (2)), Cm));
         end;
      elsif Name = "refraction_from_true" then
         declare
            Cm : Refraction_Unc.Matrix (1 .. 2, 1 .. 2) := Refraction_Unc.Identity (2);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Refraction.Refraction_From_True (M_Refraction (V, 1, Sd (1)), M_Refraction (V, 2, Sd (2)), Cm));
         end;
      elsif Name = "refraction_tan_series" then
         declare
            Cm : Refraction_Unc.Matrix (1 .. 3, 1 .. 3) := Refraction_Unc.Identity (3);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Refraction.Refraction_Tan_Series (M_Refraction (V, 1, Sd (1)), M_Refraction (V, 2, Sd (2)), M_Refraction (V, 3, Sd (3)), Cm));
         end;
      elsif Name = "refraction_shell_from_apparent" then
         declare
            Cm : Refraction_Unc.Matrix (1 .. 3, 1 .. 3) := Refraction_Unc.Identity (3);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Refraction.Refraction_Shell_From_Apparent (M_Refraction (V, 1, Sd (1)), M_Refraction (V, 2, Sd (2)), M_Refraction (V, 3, Sd (3)), Cm));
         end;
      elsif Name = "refraction_shell_from_true" then
         declare
            Cm : Refraction_Unc.Matrix (1 .. 3, 1 .. 3) := Refraction_Unc.Identity (3);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Refraction.Refraction_Shell_From_True (M_Refraction (V, 1, Sd (1)), M_Refraction (V, 2, Sd (2)), M_Refraction (V, 3, Sd (3)), Cm));
         end;
      elsif Name = "signal_to_noise" then
         declare
            Cm : Snr_Unc.Matrix (1 .. 6, 1 .. 6) := Snr_Unc.Identity (6);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Snr.Signal_To_Noise (M_Snr (V, 1, Sd (1)), M_Snr (V, 2, Sd (2)), M_Snr (V, 3, Sd (3)), M_Snr (V, 4, Sd (4)), M_Snr (V, 5, Sd (5)), M_Snr (V, 6, Sd (6)), Cm));
         end;
      elsif Name = "signal_to_noise_ccd" then
         declare
            Cm : Snr_Unc.Matrix (1 .. 8, 1 .. 8) := Snr_Unc.Identity (8);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Snr.Signal_To_Noise_Ccd (M_Snr (V, 1, Sd (1)), M_Snr (V, 2, Sd (2)), M_Snr (V, 3, Sd (3)), M_Snr (V, 4, Sd (4)), M_Snr (V, 5, Sd (5)), M_Snr (V, 6, Sd (6)), M_Snr (V, 7, Sd (7)), M_Snr (V, 8, Sd (8)), Cm));
         end;
      elsif Name = "st_magnitude" then
         declare
            Cm : constant Flux_Density_Unc.Matrix (1 .. 1, 1 .. 1) := Flux_Density_Unc.Identity (1);
         begin
            return Conv (U.Flux_Density.St_Magnitude (M_Flux_Density (V, 1, Sd (1)), Cm));
         end;
      elsif Name = "surface_brightness" then
         declare
            Cm : Magnitude_Unc.Matrix (1 .. 2, 1 .. 2) := Magnitude_Unc.Identity (2);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Magnitude.Surface_Brightness (M_Magnitude (V, 1, Sd (1)), M_Magnitude (V, 2, Sd (2)), Cm));
         end;
      elsif Name = "magnitude_from_flux_ratio" then
         declare
            Cm : constant Magnitude_Unc.Matrix (1 .. 1, 1 .. 1) := Magnitude_Unc.Identity (1);
         begin
            return Conv (U.Magnitude.Magnitude_From_Flux_Ratio (M_Magnitude (V, 1, Sd (1)), Cm));
         end;
      elsif Name = "magnitude_sum" then
         declare
            Cm : Magnitude_Unc.Matrix (1 .. 2, 1 .. 2) := Magnitude_Unc.Identity (2);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Magnitude.Magnitude_Sum (M_Magnitude (V, 1, Sd (1)), M_Magnitude (V, 2, Sd (2)), Cm));
         end;
      elsif Name = "magnitude_per_pixel" then
         declare
            Cm : Magnitude_Unc.Matrix (1 .. 2, 1 .. 2) := Magnitude_Unc.Identity (2);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Magnitude.Magnitude_Per_Pixel (M_Magnitude (V, 1, Sd (1)), M_Magnitude (V, 2, Sd (2)), Cm));
         end;
      elsif Name = "zenith_distance" then
         declare
            Cm : Horizon_Unc.Matrix (1 .. 3, 1 .. 3) := Horizon_Unc.Identity (3);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Horizon.Zenith_Distance (M_Horizon (V, 1, Sd (1)), M_Horizon (V, 2, Sd (2)), M_Horizon (V, 3, Sd (3)), Cm));
         end;
      elsif Name = "parallactic_angle" then
         declare
            Cm : Horizon_Unc.Matrix (1 .. 3, 1 .. 3) := Horizon_Unc.Identity (3);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Horizon.Parallactic_Angle (M_Horizon (V, 1, Sd (1)), M_Horizon (V, 2, Sd (2)), M_Horizon (V, 3, Sd (3)), Cm));
         end;
      elsif Name = "zenith_distance_rate" then
         declare
            Cm : Horizon_Unc.Matrix (1 .. 3, 1 .. 3) := Horizon_Unc.Identity (3);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Horizon.Zenith_Distance_Rate (M_Horizon (V, 1, Sd (1)), M_Horizon (V, 2, Sd (2)), M_Horizon (V, 3, Sd (3)), Cm));
         end;
      elsif Name = "parallactic_angle_rate" then
         declare
            Cm : Horizon_Unc.Matrix (1 .. 3, 1 .. 3) := Horizon_Unc.Identity (3);
         begin
            if Corr then
               Cm (1, 2) := 0.5;
               Cm (2, 1) := 0.5;
            end if;
            return Conv (U.Horizon.Parallactic_Angle_Rate (M_Horizon (V, 1, Sd (1)), M_Horizon (V, 2, Sd (2)), M_Horizon (V, 3, Sd (3)), Cm));
         end;
      end if;
      raise Program_Error with Name;
   end Call;

   procedure Row (Name : String; Line : String) is
      N  : constant Natural := Count (Name);
      F  : constant Vec := Fields (Line);
      V  : constant Vec (1 .. N) := F (1 .. N);
      G  : constant Vec (1 .. N) := F (9 .. 8 + N);
      Ones : constant Vec (1 .. N) := [others => 1.0];
      Sd : Long_Float := 0.0;
      Sc : Long_Float;
   begin
      Rows := Rows + 1;
      for I in 1 .. N loop
         Sd := Sd + G (I) * G (I);
      end loop;
      Sc := Sd + (if N >= 2 then 2.0 * 0.5 * G (1) * G (2) else 0.0);
      Sd := Fns.Sqrt (Sd);
      declare
         P : constant Out_Rec := Call (Name, V, Ones, False);
      begin
         for I in 1 .. N loop
            Check (Near (P.Gradient (I), G (I)), Name & " gradient");
         end loop;
         Check (Near (P.Std_Dev, Sd), Name & " std_dev");
         Check (P.Value = Plain (Name, V), Name & " value bits");
      end;
      if N >= 2 then
         declare
            P : constant Out_Rec := Call (Name, V, Ones, True);
         begin
            Check (Near (P.Std_Dev, Fns.Sqrt (Sc)), Name & " correlated");
         end;
      end if;
   end Row;

   --  Gradient of a function with no reference row, by central differences.
   procedure Differences (Name : String; X0 : Vec) is
      N : constant Positive := X0'Length;
      Ones : constant Vec (1 .. N) := [others => 0.001];
      P : constant Out_Rec := Call (Name, X0, Ones, False);
      H : constant Long_Float := 1.0E-6;
   begin
      Check (P.Value = Plain (Name, X0), Name & " value bits");
      for I in 1 .. N loop
         declare
            Up : Vec := X0;
            Dn : Vec := X0;
         begin
            Up (I) := Up (I) + H;
            Dn (I) := Dn (I) - H;
            Check
              (abs (P.Gradient (I) - (Plain (Name, Up) - Plain (Name, Dn)) / (2.0 * H))
               <= 1.0E-5 * (1.0 + abs P.Gradient (I)),
               Name & " difference gradient"
               & Long_Float'Image (P.Gradient (I))
               & Long_Float'Image
                   ((Plain (Name, Up) - Plain (Name, Dn)) / (2.0 * H)));
         end;
      end loop;
      declare
         Q : constant Out_Rec := Call (Name, X0, Ones, True);
      begin
         Check (Q.Std_Dev > 0.0, Name & " correlated");
      end;
   end Differences;

   File : Ada.Text_IO.File_Type;
begin
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Ada.Command_Line.Argument (1));
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
         Tab  : Natural := 0;
      begin
         for I in Line'Range loop
            if Line (I) = ASCII.HT then
               Tab := I;
               exit;
            end if;
         end loop;
         if Tab > 0 and then Line (Line'First) /= '#'
           and then Count (Line (Line'First .. Tab - 1)) > 0
           and then Line (Line'First .. Tab - 1) /= "surface_brightness_x"
         then
            Row (Line (Line'First .. Tab - 1), Line);
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Check (Rows >= 40, "row count");

   Differences ("magnitude_from_flux_ratio", [2.5]);
   Differences ("magnitude_sum", [10.0, 10.7]);
   Differences ("magnitude_per_pixel", [21.0, 0.25]);
   Differences ("zenith_distance", [0.7, 0.3, 0.5]);
   Differences ("parallactic_angle", [0.7, 0.3, 0.5]);
   Differences ("zenith_distance_rate", [0.7, 0.3, 0.5]);
   Differences ("parallactic_angle_rate", [0.7, 0.3, 0.5]);

   --  Seam and near-limit notes.
   declare
      P : constant U.Refraction.Unc.Propagated :=
        U.Refraction.Refraction_From_Apparent
          (U.Refraction.Unc.Make (1.5, 0.05),
           U.Refraction.Unc.Make (1.0003, 0.0001));
   begin
      Check (U.Refraction.Unc.Image (P) = "near_limit: apparent_zenith", "seam note");
   end;
   declare
      P : constant U.Ozone.Unc.Propagated :=
        U.Ozone.Ozone_Column_From_Dobson (U.Ozone.Unc.Make (1.0, 1.0));
      Q : constant U.Ozone.Unc.Propagated :=
        U.Ozone.Ozone_Column_From_Dobson (U.Ozone.Unc.Make (300.0, 1.0));
   begin
      Check (U.Ozone.Unc.Image (P) = "near_limit: dobson", "near_limit note");
      Check (U.Ozone.Unc.Image (Q) = "", "no note inside the limits");
   end;

   --  The unavailable output: zenith_distance at the zenith with a deviation.
   declare
      Raised : Boolean := False;
      P      : U.Horizon.Unc.Propagated (3);
   begin
      begin
         P :=
           U.Horizon.Zenith_Distance
             (U.Horizon.Unc.Make (0.0, 0.01), U.Horizon.Unc.Make (0.5, 0.01),
              U.Horizon.Unc.Make (0.5, 0.01));
      exception
         when E : U.Horizon.Unc.Unavailable_Value =>
            Raised := Ada.Exceptions.Exception_Message (E)'Length > 0;
      end;
      Check (Raised, "unavailable output is kept");
      Check (P.Value = 0.0, "unavailable result unused");
   end;

   if Failures = 0 then
      Ada.Text_IO.Put_Line ("REMAINING OK");
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Uncertain_Remaining_Main;
