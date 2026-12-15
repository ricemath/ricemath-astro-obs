with Ada.Numerics.Generic_Elementary_Functions;
package body Ricemath_Astro_Obs.Snr with SPARK_Mode => Off is
   --  Float arithmetic and elementary functions require SPARK Off.
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Finite_Text : aliased constant String := "must be finite";
   Positive_Text : aliased constant String := "must be finite and greater than 0";
   Nonnegative_Text : aliased constant String := "must be at least 0";
   Result_Text : aliased constant String := "the result is not a finite value of the type";
   Variance_Text : aliased constant String := "the variance is zero";
   Source_Name : aliased constant String := "source_rate";
   Sky_Name : aliased constant String := "sky_rate";
   Dark_Name : aliased constant String := "dark_rate";
   Read_Name : aliased constant String := "read_noise";
   Pixels_Name : aliased constant String := "pixels";
   Exposure_Name : aliased constant String := "exposure";
   Snr_Name : aliased constant String := "snr";
   Digit_Name : aliased constant String := "digitization_noise";
   Sky_Pixels_Name : aliased constant String := "sky_pixels";
   type Input is record
      V : Real;
      Name : Text;
      Positive : Boolean := False;
   end record;
   type Inputs is array (Positive range <>) of Input;
   function Finite (V : Real) return Boolean is
     (V = V and then abs V <= Real'Last);
   function Checked (A : Inputs) return Error is
   begin
      for X of A loop
         if X.Positive and then not (Finite (X.V) and then X.V > 0.0) then
            return Invalid (X.Name, Positive_Text'Access);
         elsif not Finite (X.V) then
            return Invalid (X.Name, Finite_Text'Access);
         elsif X.V < 0.0 then
            return Invalid (X.Name, Nonnegative_Text'Access);
         end if;
      end loop;
      return (Kind => None);
   end Checked;
   function Value_Of (V : Real) return Result is
     (if Finite (V) then (Ok => True, Value => V)
      else (Ok => False, Failure => No_Value_Error (Result_Text'Access)));
   function Hypot (X, Y : Real) return Real is
      A : constant Real := Real'Max (abs X, abs Y);
      B : constant Real := Real'Min (abs X, abs Y);
   begin
      if not Finite (A) or else A = 0.0 then
         return A;
      end if;
      return A * Math.Sqrt (1.0 + (B / A) * (B / A));
   end Hypot;
   function Signal_To_Noise
     (Source_Rate, Sky_Rate, Dark_Rate, Read_Noise, Pixels, Exposure : Real)
      return Result
   is
      E : constant Error := Checked
        ([(Source_Rate, Source_Name'Access, False), (Sky_Rate, Sky_Name'Access, False),
          (Dark_Rate, Dark_Name'Access, False), (Read_Noise, Read_Name'Access, False),
          (Pixels, Pixels_Name'Access, True), (Exposure, Exposure_Name'Access, True)]);
      Signal, Noise, Variance : Real;
   begin
      if E.Kind /= None then
         return (Ok => False, Failure => E);
      end if;
      Signal := Source_Rate * Exposure;
      Noise := Pixels * ((Sky_Rate + Dark_Rate) * Exposure + Read_Noise * Read_Noise);
      Variance := Signal + Noise;
      if Variance = 0.0 then
         return (Ok => False, Failure => No_Value_Error (Variance_Text'Access));
      end if;
      return Value_Of (Signal / Math.Sqrt (Variance));
   end Signal_To_Noise;
   function Exposure_Time
     (Snr, Source_Rate, Sky_Rate, Dark_Rate, Read_Noise, Pixels : Real)
      return Result
   is
      E : constant Error := Checked
        ([(Snr, Snr_Name'Access, True), (Source_Rate, Source_Name'Access, True),
          (Sky_Rate, Sky_Name'Access, False), (Dark_Rate, Dark_Name'Access, False),
          (Read_Noise, Read_Name'Access, False), (Pixels, Pixels_Name'Access, True)]);
      A, B : Real;
   begin
      if E.Kind /= None then
         return (Ok => False, Failure => E);
      end if;
      A := Snr * Snr * (Source_Rate + Pixels * (Sky_Rate + Dark_Rate));
      B := 2.0 * Source_Rate * Snr * Read_Noise * Math.Sqrt (Pixels);
      return Value_Of ((A + Hypot (A, B)) / (2.0 * Source_Rate * Source_Rate));
   end Exposure_Time;
   function Limiting_Source_Rate
     (Snr, Exposure, Sky_Rate, Dark_Rate, Read_Noise, Pixels : Real)
      return Result
   is
      E : constant Error := Checked
        ([(Snr, Snr_Name'Access, True), (Exposure, Exposure_Name'Access, True),
          (Sky_Rate, Sky_Name'Access, False), (Dark_Rate, Dark_Name'Access, False),
          (Read_Noise, Read_Name'Access, False), (Pixels, Pixels_Name'Access, True)]);
      Noise : Real;
   begin
      if E.Kind /= None then
         return (Ok => False, Failure => E);
      end if;
      Noise := Pixels * ((Sky_Rate + Dark_Rate) * Exposure + Read_Noise * Read_Noise);
      return Value_Of (Snr * (Snr + Hypot (Snr, 2.0 * Math.Sqrt (Noise))) / (2.0 * Exposure));
   end Limiting_Source_Rate;
   function Signal_To_Noise_Ccd
     (Source_Rate, Sky_Rate, Dark_Rate, Read_Noise,
      Digitization_Noise, Pixels, Sky_Pixels, Exposure : Real) return Result
   is
      E : constant Error := Checked
        ([(Source_Rate, Source_Name'Access, False),
          (Sky_Rate, Sky_Name'Access, False),
          (Dark_Rate, Dark_Name'Access, False),
          (Read_Noise, Read_Name'Access, False),
          (Digitization_Noise, Digit_Name'Access, False),
          (Pixels, Pixels_Name'Access, True),
          (Sky_Pixels, Sky_Pixels_Name'Access, True),
          (Exposure, Exposure_Name'Access, True)]);
      N, R : Result;
   begin
      if E.Kind /= None then
         return (Ok => False, Failure => E);
      end if;
      N := Value_Of (Pixels * (1.0 + Pixels / Sky_Pixels));
      if not N.Ok then
         return N;
      end if;
      R := Value_Of (Hypot (Read_Noise, Digitization_Noise));
      if not R.Ok then
         return R;
      end if;
      return Signal_To_Noise (Source_Rate, Sky_Rate, Dark_Rate, R.Value, N.Value, Exposure);
   end Signal_To_Noise_Ccd;
   function Exposure_Time_Ccd
     (Snr, Source_Rate, Sky_Rate, Dark_Rate,
      Read_Noise, Digitization_Noise, Pixels, Sky_Pixels : Real) return Result
   is
      E : constant Error := Checked
        ([(Snr, Snr_Name'Access, True),
          (Source_Rate, Source_Name'Access, True),
          (Sky_Rate, Sky_Name'Access, False),
          (Dark_Rate, Dark_Name'Access, False),
          (Read_Noise, Read_Name'Access, False),
          (Digitization_Noise, Digit_Name'Access, False),
          (Pixels, Pixels_Name'Access, True),
          (Sky_Pixels, Sky_Pixels_Name'Access, True)]);
      N, R : Result;
   begin
      if E.Kind /= None then
         return (Ok => False, Failure => E);
      end if;
      N := Value_Of (Pixels * (1.0 + Pixels / Sky_Pixels));
      if not N.Ok then
         return N;
      end if;
      R := Value_Of (Hypot (Read_Noise, Digitization_Noise));
      if not R.Ok then
         return R;
      end if;
      return Exposure_Time (Snr, Source_Rate, Sky_Rate, Dark_Rate, R.Value, N.Value);
   end Exposure_Time_Ccd;
   function Limiting_Source_Rate_Ccd
     (Snr, Exposure, Sky_Rate, Dark_Rate,
      Read_Noise, Digitization_Noise, Pixels, Sky_Pixels : Real) return Result
   is
      E : constant Error := Checked
        ([(Snr, Snr_Name'Access, True),
          (Exposure, Exposure_Name'Access, True),
          (Sky_Rate, Sky_Name'Access, False),
          (Dark_Rate, Dark_Name'Access, False),
          (Read_Noise, Read_Name'Access, False),
          (Digitization_Noise, Digit_Name'Access, False),
          (Pixels, Pixels_Name'Access, True),
          (Sky_Pixels, Sky_Pixels_Name'Access, True)]);
      N, R : Result;
   begin
      if E.Kind /= None then
         return (Ok => False, Failure => E);
      end if;
      N := Value_Of (Pixels * (1.0 + Pixels / Sky_Pixels));
      if not N.Ok then
         return N;
      end if;
      R := Value_Of (Hypot (Read_Noise, Digitization_Noise));
      if not R.Ok then
         return R;
      end if;
      return Limiting_Source_Rate (Snr, Exposure, Sky_Rate, Dark_Rate, R.Value, N.Value);
   end Limiting_Source_Rate_Ccd;
end Ricemath_Astro_Obs.Snr;
