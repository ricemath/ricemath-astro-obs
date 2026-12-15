with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Astro_Obs.Snr
  with SPARK_Mode => Off
is
   --  Float arithmetic and elementary functions require SPARK Off.
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Finite_Text      : aliased constant String := "must be finite";
   Positive_Text    : aliased constant String :=
     "must be finite and greater than 0";
   Nonnegative_Text : aliased constant String := "must be at least 0";
   Result_Text      : aliased constant String :=
     "the result is not a finite value of the type";
   Variance_Text    : aliased constant String := "the variance is zero";
   Source_Name      : aliased constant String := "source_rate";
   Sky_Name         : aliased constant String := "sky_rate";
   Dark_Name        : aliased constant String := "dark_rate";
   Read_Name        : aliased constant String := "read_noise";
   Pixels_Name      : aliased constant String := "pixels";
   Exposure_Name    : aliased constant String := "exposure";
   Snr_Name         : aliased constant String := "snr";
   Digit_Name       : aliased constant String := "digitization_noise";
   Sky_Pixels_Name  : aliased constant String := "sky_pixels";
   type Input is record
      V        : Real;
      Name     : Text;
      Positive : Boolean := False;
   end record;
   type Inputs is array (Positive range <>) of Input;
   type Args is array (Positive range <>) of Real;
   type Method is (Signal, Exposure, Limiting);
   function Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);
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
   function Value_Of (V : Real) return Result
   is (if Finite (V)
       then (Ok => True, Value => V)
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
   function Compute (M : Method; A : Args) return Result is
      S, N, V, B : Real;
   begin
      if M = Signal then
         S := A (1) * A (6);
         N := A (5) * ((A (2) + A (3)) * A (6) + A (4) * A (4));
         V := S + N;
         if V = 0.0 then
            return
              (Ok => False, Failure => No_Value_Error (Variance_Text'Access));
         end if;
         return Value_Of (S / Math.Sqrt (V));
      elsif M = Exposure then
         V := A (1) * A (1) * (A (2) + A (6) * (A (3) + A (4)));
         B := 2.0 * A (2) * A (1) * A (5) * Math.Sqrt (A (6));
         return Value_Of ((V + Hypot (V, B)) / (2.0 * A (2) * A (2)));
      end if;
      N := A (6) * ((A (3) + A (4)) * A (2) + A (5) * A (5));
      return
        Value_Of
          (A (1)
           * (A (1) + Hypot (A (1), 2.0 * Math.Sqrt (N)))
           / (2.0 * A (2)));
   end Compute;
   function Solve (M : Method; A : Args) return Result is
      Ccd    : constant Boolean := A'Length = 8;
      Names  : array (1 .. 8) of Text :=
        [Snr_Name'Access,
         Source_Name'Access,
         Sky_Name'Access,
         Dark_Name'Access,
         Read_Name'Access,
         Pixels_Name'Access,
         Sky_Pixels_Name'Access,
         Exposure_Name'Access];
      Checks : Inputs (A'Range);
      Base   : Args (1 .. 6) := A (1 .. 6);
      E      : Error;
      N, R   : Result;
      Ri     : constant Positive := (if M = Signal then 4 else 5);
      Ni     : constant Positive := (if M = Signal then 5 else 6);
   begin
      if M = Signal then
         Names (1 .. 6) :=
           [Source_Name'Access,
            Sky_Name'Access,
            Dark_Name'Access,
            Read_Name'Access,
            Pixels_Name'Access,
            Exposure_Name'Access];
      elsif M = Limiting then
         Names (2) := Exposure_Name'Access;
      end if;
      if Ccd then
         Names (Ri + 1 .. 8) :=
           (if M = Signal
            then
              [Digit_Name'Access,
               Pixels_Name'Access,
               Sky_Pixels_Name'Access,
               Exposure_Name'Access]
            else
              [Digit_Name'Access, Pixels_Name'Access, Sky_Pixels_Name'Access]);
      end if;
      for I in A'Range loop
         Checks (I) :=
           (A (I),
            Names (I),
            (if M = Signal
             then I >= (if Ccd then 6 else 5)
             else I <= 2 or else I >= (if Ccd then 7 else 6)));
      end loop;
      E := Checked (Checks);
      if E.Kind /= None then
         return (Ok => False, Failure => E);
      end if;
      if Ccd then
         N := Value_Of (A (Ni + 1) * (1.0 + A (Ni + 1) / A (Ni + 2)));
         if not N.Ok then
            return N;
         end if;
         R := Value_Of (Hypot (A (Ri), A (Ri + 1)));
         if not R.Ok then
            return R;
         end if;
         Base (Ri) := R.Value;
         Base (Ni) := N.Value;
         if M = Signal then
            Base (6) := A (8);
         end if;
      end if;
      return Compute (M, Base);
   end Solve;
   function Signal_To_Noise
     (Source_Rate, Sky_Rate, Dark_Rate, Read_Noise, Pixels, Exposure : Real)
      return Result
   is (Solve
         (Signal,
          [Source_Rate, Sky_Rate, Dark_Rate, Read_Noise, Pixels, Exposure]));
   function Signal_To_Noise_Ccd
     (Source_Rate,
      Sky_Rate,
      Dark_Rate,
      Read_Noise,
      Digitization_Noise,
      Pixels,
      Sky_Pixels,
      Exposure : Real) return Result
   is (Solve
         (Signal,
          [Source_Rate,
           Sky_Rate,
           Dark_Rate,
           Read_Noise,
           Digitization_Noise,
           Pixels,
           Sky_Pixels,
           Exposure]));
   function Exposure_Time
     (Snr, Source_Rate, Sky_Rate, Dark_Rate, Read_Noise, Pixels : Real)
      return Result
   is (Solve
         (Exposure,
          [Snr, Source_Rate, Sky_Rate, Dark_Rate, Read_Noise, Pixels]));
   function Exposure_Time_Ccd
     (Snr,
      Source_Rate,
      Sky_Rate,
      Dark_Rate,
      Read_Noise,
      Digitization_Noise,
      Pixels,
      Sky_Pixels : Real) return Result
   is (Solve
         (Exposure,
          [Snr,
           Source_Rate,
           Sky_Rate,
           Dark_Rate,
           Read_Noise,
           Digitization_Noise,
           Pixels,
           Sky_Pixels]));
   function Limiting_Source_Rate
     (Snr, Exposure, Sky_Rate, Dark_Rate, Read_Noise, Pixels : Real)
      return Result
   is (Solve
         (Limiting, [Snr, Exposure, Sky_Rate, Dark_Rate, Read_Noise, Pixels]));
   function Limiting_Source_Rate_Ccd
     (Snr,
      Exposure,
      Sky_Rate,
      Dark_Rate,
      Read_Noise,
      Digitization_Noise,
      Pixels,
      Sky_Pixels : Real) return Result
   is (Solve
         (Limiting,
          [Snr,
           Exposure,
           Sky_Rate,
           Dark_Rate,
           Read_Noise,
           Digitization_Noise,
           Pixels,
           Sky_Pixels]));
end Ricemath_Astro_Obs.Snr;
