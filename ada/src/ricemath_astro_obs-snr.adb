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
   Source_Id        : aliased constant String := "source_rate";
   Sky_Id           : aliased constant String := "sky_rate";
   Dark_Id          : aliased constant String := "dark_rate";
   Read_Id          : aliased constant String := "read_noise";
   Pixels_Id        : aliased constant String := "pixels";
   Time_Id          : aliased constant String := "exposure";
   Ratio_Id         : aliased constant String := "snr";
   Digit_Id         : aliased constant String := "digitization_noise";
   Sky_Pixels_Id    : aliased constant String := "sky_pixels";
   type Args is array (Positive range <>) of Real;
   type Method is (Signal, Exposure, Limiting);
   type Labels is array (Positive range <>) of Text;
   function Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);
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
   function Fail (Name, Reason : Text) return Result
   is (Ok => False, Failure => Invalid (Name, Reason));
   function Names_Of (M : Method; Ccd : Boolean; Ri : Positive) return Labels
   is
      Names : Labels :=
        [Ratio_Id'Access, Source_Id'Access, Sky_Id'Access, Dark_Id'Access]
        & [Read_Id'Access,
           Pixels_Id'Access,
           Sky_Pixels_Id'Access,
           Time_Id'Access];
   begin
      if M = Signal then
         Names (1 .. 6) :=
           [Source_Id'Access, Sky_Id'Access, Dark_Id'Access]
           & Labels'[Read_Id'Access, Pixels_Id'Access, Time_Id'Access];
      elsif M = Limiting then
         Names (2) := Time_Id'Access;
      end if;
      if Ccd then
         Names (Ri + 1 .. 8) :=
           (if M = Signal
            then
              [Digit_Id'Access,
               Pixels_Id'Access,
               Sky_Pixels_Id'Access,
               Time_Id'Access]
            else [Digit_Id'Access, Pixels_Id'Access, Sky_Pixels_Id'Access]);
      end if;
      return Names;
   end Names_Of;
   function Check (M : Method; A : Args; Names : Labels) return Result is
      Ccd : constant Boolean := A'Length = 8;
   begin
      for I in A'Range loop
         declare
            Positive_Input : constant Boolean :=
              (if M = Signal
               then I >= (if Ccd then 6 else 5)
               else I <= 2 or else I >= (if Ccd then 7 else 6));
         begin
            if Positive_Input
              and then not (Finite (A (I)) and then A (I) > 0.0)
            then
               return Fail (Names (I), Positive_Text'Access);
            elsif not Finite (A (I)) then
               return Fail (Names (I), Finite_Text'Access);
            elsif A (I) < 0.0 then
               return Fail (Names (I), Nonnegative_Text'Access);
            end if;
         end;
      end loop;
      return Value_Of (0.0);
   end Check;
   function Solve (M : Method; A : Args) return Result is
      Ccd   : constant Boolean := A'Length = 8;
      Ri    : constant Positive := (if M = Signal then 4 else 5);
      Ni    : constant Positive := (if M = Signal then 5 else 6);
      Names : constant Labels := Names_Of (M, Ccd, Ri);
      Base  : Args (1 .. 6) := A (1 .. 6);
      N, R  : Result;
   begin
      R := Check (M, A, Names);
      if not R.Ok then
         return R;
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
     (Source_Rate, Sky_Rate, Dark_Rate, Read_Noise     : Real;
      Digitization_Noise, Pixels, Sky_Pixels, Exposure : Real) return Result
   is (Solve
         (Signal,
          [Source_Rate, Sky_Rate, Dark_Rate, Read_Noise]
          & [Digitization_Noise, Pixels, Sky_Pixels, Exposure]));
   function Exposure_Time
     (Snr, Source_Rate, Sky_Rate, Dark_Rate, Read_Noise, Pixels : Real)
      return Result
   is (Solve
         (Exposure,
          [Snr, Source_Rate, Sky_Rate, Dark_Rate, Read_Noise, Pixels]));
   function Exposure_Time_Ccd
     (Snr, Source_Rate, Sky_Rate, Dark_Rate              : Real;
      Read_Noise, Digitization_Noise, Pixels, Sky_Pixels : Real) return Result
   is (Solve
         (Exposure,
          [Snr, Source_Rate, Sky_Rate, Dark_Rate]
          & [Read_Noise, Digitization_Noise, Pixels, Sky_Pixels]));
   function Limiting_Source_Rate
     (Snr, Exposure, Sky_Rate, Dark_Rate, Read_Noise, Pixels : Real)
      return Result
   is (Solve
         (Limiting, [Snr, Exposure, Sky_Rate, Dark_Rate, Read_Noise, Pixels]));
   function Limiting_Source_Rate_Ccd
     (Snr, Exposure, Sky_Rate, Dark_Rate                 : Real;
      Read_Noise, Digitization_Noise, Pixels, Sky_Pixels : Real) return Result
   is (Solve
         (Limiting,
          [Snr, Exposure, Sky_Rate, Dark_Rate]
          & [Read_Noise, Digitization_Noise, Pixels, Sky_Pixels]));

   function U_Unwrap (R : Result) return Real is
   begin
      if not R.Ok then
         raise Unc.Plain_Error with Message (R.Failure);
      end if;
      return R.Value;
   end U_Unwrap;

   U_Snr      : aliased constant String := "snr";
   U_Source   : aliased constant String := "source_rate";
   U_Exposure : aliased constant String := "exposure";
   U_Sky      : aliased constant String := "sky_rate";
   U_Dark     : aliased constant String := "dark_rate";
   U_Read     : aliased constant String := "read_noise";
   U_Digit    : aliased constant String := "digitization_noise";
   U_Pixels   : aliased constant String := "pixels";
   U_Sky_Pix  : aliased constant String := "sky_pixels";

   function Pos (Name : Text) return Unc.Limit
   is ((Name, 0.0, Real'Last));

   --  Derivatives of the exposure time with respect to the ratio, the source
   --  rate, the sky rate, the dark rate, the squared read noise, the pixels.
   function Exposure_Derivatives
     (R, S, Sky, Dark, Q, P, T : Real) return Unc.Real_Array
   is
      A  : constant Real := R * R * (S + P * (Sky + Dark));
      H  : constant Real := Hypot (A, 2.0 * S * R * Math.Sqrt (P * Q));
      R2 : constant Real := R * R;
   begin
      return
        [(2.0 * R * (S + P * (Sky + Dark)) * T + 2.0 * R * P * Q) / H,
         -(2.0 * S * T * T - R2 * T) / H,
         R2 * P * T / H,
         R2 * P * T / H,
         R2 * P / H,
         (R2 * (Sky + Dark) * T + R2 * Q) / H];
   end Exposure_Derivatives;

   --  Derivatives of the limiting source rate, same order with the exposure
   --  in place of the source rate; X is the plain result.
   function Limiting_Derivatives
     (R, T, Sky, Dark, Q, P, X : Real) return Unc.Real_Array
   is
      Big_N : constant Real := P * ((Sky + Dark) * T + Q);
      H     : constant Real := Hypot (R, 2.0 * Math.Sqrt (Big_N));
      Kk    : constant Real := R / (H * T);
   begin
      return
        [(2.0 * R + H + R * R / H) / (2.0 * T),
         -X / T + Kk * P * (Sky + Dark),
         Kk * P * T,
         Kk * P * T,
         Kk * P,
         Kk * ((Sky + Dark) * T + Q)];
   end Limiting_Derivatives;

   function Exposure_Time
     (Snr, Source_Rate, Sky_Rate, Dark_Rate, Read_Noise, Pixels : Unc.Measured;
      Correlation                                               : Unc.Matrix :=
        Unc.Identity (6)) return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap
          (Exposure_Time
             (Snr.Value,
              Source_Rate.Value,
              Sky_Rate.Value,
              Dark_Rate.Value,
              Read_Noise.Value,
              Pixels.Value));
      D : constant Unc.Real_Array :=
        Exposure_Derivatives
          (Snr.Value,
           Source_Rate.Value,
           Sky_Rate.Value,
           Dark_Rate.Value,
           Read_Noise.Value * Read_Noise.Value,
           Pixels.Value,
           X);
   begin
      return
        Unc.Propagate
          (Limits      =>
             [Pos (U_Snr'Access),
              Pos (U_Source'Access),
              Pos (U_Sky'Access),
              Pos (U_Dark'Access),
              Pos (U_Read'Access),
              Pos (U_Pixels'Access)],
           Plain_Value => X,
           Gradient    =>
             [D (1),
              D (2),
              D (3),
              D (4),
              2.0 * Read_Noise.Value * D (5),
              D (6)],
           Inputs      =>
             [Snr.Value,
              Source_Rate.Value,
              Sky_Rate.Value,
              Dark_Rate.Value,
              Read_Noise.Value,
              Pixels.Value],
           Std_Dev     =>
             [Snr.Std_Dev,
              Source_Rate.Std_Dev,
              Sky_Rate.Std_Dev,
              Dark_Rate.Std_Dev,
              Read_Noise.Std_Dev,
              Pixels.Std_Dev],
           Correlation => Correlation);
   end Exposure_Time;

   function Limiting_Source_Rate
     (Snr, Exposure, Sky_Rate, Dark_Rate, Read_Noise, Pixels : Unc.Measured;
      Correlation                                            : Unc.Matrix :=
        Unc.Identity (6)) return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap
          (Limiting_Source_Rate
             (Snr.Value,
              Exposure.Value,
              Sky_Rate.Value,
              Dark_Rate.Value,
              Read_Noise.Value,
              Pixels.Value));
      D : constant Unc.Real_Array :=
        Limiting_Derivatives
          (Snr.Value,
           Exposure.Value,
           Sky_Rate.Value,
           Dark_Rate.Value,
           Read_Noise.Value * Read_Noise.Value,
           Pixels.Value,
           X);
   begin
      return
        Unc.Propagate
          (Limits      =>
             [Pos (U_Snr'Access),
              Pos (U_Exposure'Access),
              Pos (U_Sky'Access),
              Pos (U_Dark'Access),
              Pos (U_Read'Access),
              Pos (U_Pixels'Access)],
           Plain_Value => X,
           Gradient    =>
             [D (1),
              D (2),
              D (3),
              D (4),
              2.0 * Read_Noise.Value * D (5),
              D (6)],
           Inputs      =>
             [Snr.Value,
              Exposure.Value,
              Sky_Rate.Value,
              Dark_Rate.Value,
              Read_Noise.Value,
              Pixels.Value],
           Std_Dev     =>
             [Snr.Std_Dev,
              Exposure.Std_Dev,
              Sky_Rate.Std_Dev,
              Dark_Rate.Std_Dev,
              Read_Noise.Std_Dev,
              Pixels.Std_Dev],
           Correlation => Correlation);
   end Limiting_Source_Rate;

   function Ccd_Gradient
     (D : Unc.Real_Array; Read, Digit, P, Sp : Real) return Unc.Real_Array
   is (Unc.Real_Array'
         [D (1),
          D (2),
          D (3),
          D (4),
          2.0 * Read * D (5),
          2.0 * Digit * D (5),
          D (6) * (1.0 + 2.0 * P / Sp),
          D (6) * (-P * P / (Sp * Sp))]);

   function Exposure_Time_Ccd
     (Snr, Source_Rate, Sky_Rate, Dark_Rate              : Unc.Measured;
      Read_Noise, Digitization_Noise, Pixels, Sky_Pixels : Unc.Measured;
      Correlation                                        : Unc.Matrix :=
        Unc.Identity (8)) return Unc.Propagated
   is
      X  : constant Real :=
        U_Unwrap
          (Exposure_Time_Ccd
             (Snr.Value,
              Source_Rate.Value,
              Sky_Rate.Value,
              Dark_Rate.Value,
              Read_Noise.Value,
              Digitization_Noise.Value,
              Pixels.Value,
              Sky_Pixels.Value));
      P  : constant Real := Pixels.Value;
      Sp : constant Real := Sky_Pixels.Value;
      D  : constant Unc.Real_Array :=
        Exposure_Derivatives
          (Snr.Value,
           Source_Rate.Value,
           Sky_Rate.Value,
           Dark_Rate.Value,
           Read_Noise.Value
           * Read_Noise.Value
           + Digitization_Noise.Value * Digitization_Noise.Value,
           P * (1.0 + P / Sp),
           X);
   begin
      return
        Unc.Propagate
          (Limits      =>
             [Pos (U_Snr'Access),
              Pos (U_Source'Access),
              Pos (U_Sky'Access),
              Pos (U_Dark'Access),
              Pos (U_Read'Access),
              Pos (U_Digit'Access),
              Pos (U_Pixels'Access),
              Pos (U_Sky_Pix'Access)],
           Plain_Value => X,
           Gradient    =>
             Ccd_Gradient
               (D, Read_Noise.Value, Digitization_Noise.Value, P, Sp),
           Inputs      =>
             [Snr.Value,
              Source_Rate.Value,
              Sky_Rate.Value,
              Dark_Rate.Value,
              Read_Noise.Value,
              Digitization_Noise.Value,
              P,
              Sp],
           Std_Dev     =>
             [Snr.Std_Dev,
              Source_Rate.Std_Dev,
              Sky_Rate.Std_Dev,
              Dark_Rate.Std_Dev,
              Read_Noise.Std_Dev,
              Digitization_Noise.Std_Dev,
              Pixels.Std_Dev,
              Sky_Pixels.Std_Dev],
           Correlation => Correlation);
   end Exposure_Time_Ccd;

   function Limiting_Source_Rate_Ccd
     (Snr, Exposure, Sky_Rate, Dark_Rate                 : Unc.Measured;
      Read_Noise, Digitization_Noise, Pixels, Sky_Pixels : Unc.Measured;
      Correlation                                        : Unc.Matrix :=
        Unc.Identity (8)) return Unc.Propagated
   is
      X  : constant Real :=
        U_Unwrap
          (Limiting_Source_Rate_Ccd
             (Snr.Value,
              Exposure.Value,
              Sky_Rate.Value,
              Dark_Rate.Value,
              Read_Noise.Value,
              Digitization_Noise.Value,
              Pixels.Value,
              Sky_Pixels.Value));
      P  : constant Real := Pixels.Value;
      Sp : constant Real := Sky_Pixels.Value;
      D  : constant Unc.Real_Array :=
        Limiting_Derivatives
          (Snr.Value,
           Exposure.Value,
           Sky_Rate.Value,
           Dark_Rate.Value,
           Read_Noise.Value
           * Read_Noise.Value
           + Digitization_Noise.Value * Digitization_Noise.Value,
           P * (1.0 + P / Sp),
           X);
   begin
      return
        Unc.Propagate
          (Limits      =>
             [Pos (U_Snr'Access),
              Pos (U_Exposure'Access),
              Pos (U_Sky'Access),
              Pos (U_Dark'Access),
              Pos (U_Read'Access),
              Pos (U_Digit'Access),
              Pos (U_Pixels'Access),
              Pos (U_Sky_Pix'Access)],
           Plain_Value => X,
           Gradient    =>
             Ccd_Gradient
               (D, Read_Noise.Value, Digitization_Noise.Value, P, Sp),
           Inputs      =>
             [Snr.Value,
              Exposure.Value,
              Sky_Rate.Value,
              Dark_Rate.Value,
              Read_Noise.Value,
              Digitization_Noise.Value,
              P,
              Sp],
           Std_Dev     =>
             [Snr.Std_Dev,
              Exposure.Std_Dev,
              Sky_Rate.Std_Dev,
              Dark_Rate.Std_Dev,
              Read_Noise.Std_Dev,
              Digitization_Noise.Std_Dev,
              Pixels.Std_Dev,
              Sky_Pixels.Std_Dev],
           Correlation => Correlation);
   end Limiting_Source_Rate_Ccd;
   --  Derivatives of the ratio with respect to the source rate, the sky
   --  rate, the dark rate, the squared read noise, the pixels, the exposure.
   function Ratio_Derivatives
     (S, Sky, Dark, Q, P, T : Real) return Unc.Real_Array
   is
      Var : constant Real := S * T + P * ((Sky + Dark) * T + Q);
      W   : constant Real := Var * Math.Sqrt (Var);
      E   : constant Real := S * T * P * T / (2.0 * W);
   begin
      return
        [T * (2.0 * Var - S * T) / (2.0 * W),
         -E,
         -E,
         -S * T * P / (2.0 * W),
         -S * T * ((Sky + Dark) * T + Q) / (2.0 * W),
         S * (2.0 * Var - T * (S + P * (Sky + Dark))) / (2.0 * W)];
   end Ratio_Derivatives;

   function Signal_To_Noise
     (Source_Rate, Sky_Rate, Dark_Rate, Read_Noise, Pixels, Exposure :
        Unc.Measured;
      Correlation                                                    :
        Unc.Matrix := Unc.Identity (6)) return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap
          (Signal_To_Noise
             (Source_Rate.Value,
              Sky_Rate.Value,
              Dark_Rate.Value,
              Read_Noise.Value,
              Pixels.Value,
              Exposure.Value));
      G : constant Unc.Real_Array :=
        Ratio_Derivatives
          (Source_Rate.Value,
           Sky_Rate.Value,
           Dark_Rate.Value,
           Read_Noise.Value * Read_Noise.Value,
           Pixels.Value,
           Exposure.Value);
   begin
      return
        Unc.Propagate
          (Limits      =>
             [Pos (U_Source'Access),
              Pos (U_Sky'Access),
              Pos (U_Dark'Access),
              Pos (U_Read'Access),
              Pos (U_Pixels'Access),
              Pos (U_Exposure'Access)],
           Plain_Value => X,
           Gradient    =>
             [G (1),
              G (2),
              G (3),
              2.0 * Read_Noise.Value * G (4),
              G (5),
              G (6)],
           Inputs      =>
             [Source_Rate.Value,
              Sky_Rate.Value,
              Dark_Rate.Value,
              Read_Noise.Value,
              Pixels.Value,
              Exposure.Value],
           Std_Dev     =>
             [Source_Rate.Std_Dev,
              Sky_Rate.Std_Dev,
              Dark_Rate.Std_Dev,
              Read_Noise.Std_Dev,
              Pixels.Std_Dev,
              Exposure.Std_Dev],
           Correlation => Correlation);
   end Signal_To_Noise;

   function Signal_To_Noise_Ccd
     (Source_Rate,
      Sky_Rate,
      Dark_Rate,
      Read_Noise,
      Digitization_Noise,
      Pixels,
      Sky_Pixels,
      Exposure    : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (8)) return Unc.Propagated
   is
      X  : constant Real :=
        U_Unwrap
          (Signal_To_Noise_Ccd
             (Source_Rate.Value,
              Sky_Rate.Value,
              Dark_Rate.Value,
              Read_Noise.Value,
              Digitization_Noise.Value,
              Pixels.Value,
              Sky_Pixels.Value,
              Exposure.Value));
      P  : constant Real := Pixels.Value;
      Sp : constant Real := Sky_Pixels.Value;
      D  : constant Unc.Real_Array :=
        Ratio_Derivatives
          (Source_Rate.Value,
           Sky_Rate.Value,
           Dark_Rate.Value,
           Read_Noise.Value
           * Read_Noise.Value
           + Digitization_Noise.Value * Digitization_Noise.Value,
           P * (1.0 + P / Sp),
           Exposure.Value);
   begin
      return
        Unc.Propagate
          (Limits      =>
             [Pos (U_Source'Access),
              Pos (U_Sky'Access),
              Pos (U_Dark'Access),
              Pos (U_Read'Access),
              Pos (U_Digit'Access),
              Pos (U_Pixels'Access),
              Pos (U_Sky_Pix'Access),
              Pos (U_Exposure'Access)],
           Plain_Value => X,
           Gradient    =>
             [D (1),
              D (2),
              D (3),
              2.0 * Read_Noise.Value * D (4),
              2.0 * Digitization_Noise.Value * D (4),
              D (5) * (1.0 + 2.0 * P / Sp),
              D (5) * (-P * P / (Sp * Sp)),
              D (6)],
           Inputs      =>
             [Source_Rate.Value,
              Sky_Rate.Value,
              Dark_Rate.Value,
              Read_Noise.Value,
              Digitization_Noise.Value,
              P,
              Sp,
              Exposure.Value],
           Std_Dev     =>
             [Source_Rate.Std_Dev,
              Sky_Rate.Std_Dev,
              Dark_Rate.Std_Dev,
              Read_Noise.Std_Dev,
              Digitization_Noise.Std_Dev,
              Pixels.Std_Dev,
              Sky_Pixels.Std_Dev,
              Exposure.Std_Dev],
           Correlation => Correlation);
   end Signal_To_Noise_Ccd;

end Ricemath_Astro_Obs.Snr;
