with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Astro_Obs.Horizon
  with
    SPARK_Mode => Off
    --  Float arithmetic and float math functions.
is
   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);

   --  Constants that Rust takes from f64, rounded to Real.
   Pi_64      : constant Long_Float := 3.141592653589793;
   Half_Pi_64 : constant Long_Float := 1.5707963267948966;
   Pi         : constant Real := Real (Pi_64);
   Half_Pi    : constant Real := Real (Half_Pi_64);

   Hour_Name : aliased constant String := "hour_angle";
   Dec_Name  : aliased constant String := "declination";
   Lat_Name  : aliased constant String := "latitude";
   Zen_Name  : aliased constant String := "zenith";

   Finite_Text : aliased constant String := "must be finite";
   Like_Text   : aliased constant String :=
     "must be finite and in [-pi/2, pi/2]";
   Zenith_Text : aliased constant String := "must be finite and in [0, pi]";

   Not_Finite       : aliased constant String :=
     "the result is not a finite value of the type";
   Pole_Text        : aliased constant String :=
     "the object is at the zenith or at a pole, so the parallactic angle"
     & " has no direction";
   Never_Text       : aliased constant String :=
     "the object never reaches this zenith distance, or is always beyond it";
   Rate_Zenith_Text : aliased constant String :=
     "the zenith distance rate is undefined at the zenith";
   Rate_Pole_Text   : aliased constant String :=
     "the parallactic angle rate has no direction";

   function Is_Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);

   function Fail (Name, Reason : Text) return Result
   is (Ok => False, Failure => Invalid (Name, Reason));

   function No_Value_Result (Reason : Text) return Result
   is (Ok => False, Failure => No_Value_Error (Reason));

   function Value_Of (V : Real) return Result is
   begin
      if Is_Finite (V) then
         return (Ok => True, Value => V);
      end if;
      return No_Value_Result (Not_Finite'Access);
   end Value_Of;

   function Haversine (Angle : Real) return Real is
      Sine : constant Real := Fns.Sin (Angle * 0.5);
   begin
      return Sine * Sine;
   end Haversine;

   function Is_Zero (V : Real) return Boolean
   is (abs V <= 0.0);

   --  Finite and in the closed interval, or the failure of Name.
   function In_Range
     (Name : Text; V, Lo, Hi : Real; Reason : Text) return Result
   is (if not Is_Finite (V)
       then Fail (Name, Finite_Text'Access)
       elsif V >= Lo and then V <= Hi
       then (Ok => True, Value => 0.0)
       else Fail (Name, Reason));

   function Check_Sky (H, D, P : Real) return Result is
      Dec : constant Result :=
        In_Range (Dec_Name'Access, D, -Half_Pi, Half_Pi, Like_Text'Access);
      Lat : constant Result :=
        In_Range (Lat_Name'Access, P, -Half_Pi, Half_Pi, Like_Text'Access);
   begin
      if not Is_Finite (H) then
         return Fail (Hour_Name'Access, Finite_Text'Access);
      elsif not Dec.Ok then
         return Dec;
      end if;
      return Lat;
   end Check_Sky;

   function Zenith_Distance
     (Hour_Angle : Real; Declination : Real; Latitude : Real) return Result
   is
      Check : constant Result := Check_Sky (Hour_Angle, Declination, Latitude);
      Hav_Z : Real;
   begin
      if not Check.Ok then
         return Check;
      end if;
      Hav_Z :=
        Haversine (Latitude - Declination)
        + Fns.Cos (Latitude) * Fns.Cos (Declination) * Haversine (Hour_Angle);
      return Value_Of (2.0 * Fns.Arcsin (Fns.Sqrt (Real'Min (Hav_Z, 1.0))));
   end Zenith_Distance;

   function Parallactic_Angle
     (Hour_Angle : Real; Declination : Real; Latitude : Real) return Result
   is
      Check : constant Result := Check_Sky (Hour_Angle, Declination, Latitude);
      X, Y  : Real;
   begin
      if not Check.Ok then
         return Check;
      end if;
      Y := Fns.Sin (Hour_Angle) * Fns.Cos (Latitude);
      X :=
        Fns.Sin (Latitude - Declination)
        + 2.0
          * Fns.Cos (Latitude)
          * Fns.Sin (Declination)
          * Haversine (Hour_Angle);
      if Is_Zero (X) and then Is_Zero (Y) then
         return No_Value_Result (Pole_Text'Access);
      end if;
      return Value_Of (Fns.Arctan (Y, X));
   end Parallactic_Angle;

   function Hour_Angle_At_Zenith_Distance
     (Zenith : Real; Declination : Real; Latitude : Real) return Result
   is
      Zen                   : constant Result :=
        In_Range (Zen_Name'Access, Zenith, 0.0, Pi, Zenith_Text'Access);
      Dec                   : constant Result :=
        In_Range
          (Dec_Name'Access, Declination, -Half_Pi, Half_Pi, Like_Text'Access);
      Lat                   : constant Result :=
        In_Range
          (Lat_Name'Access, Latitude, -Half_Pi, Half_Pi, Like_Text'Access);
      D, Denominator, Hav_H : Real;
   begin
      if not Zen.Ok then
         return Zen;
      elsif not Dec.Ok then
         return Dec;
      elsif not Lat.Ok then
         return Lat;
      end if;
      D := Latitude - Declination;
      Denominator := Fns.Cos (Latitude) * Fns.Cos (Declination);
      Hav_H :=
        Fns.Sin ((Zenith + D) * 0.5)
        * Fns.Sin ((Zenith - D) * 0.5)
        / Denominator;
      if Hav_H < 0.0 or else Hav_H > 1.0 then
         return No_Value_Result (Never_Text'Access);
      end if;
      return Value_Of (2.0 * Fns.Arcsin (Fns.Sqrt (Hav_H)));
   end Hour_Angle_At_Zenith_Distance;

   function Zenith_Distance_Rate
     (Hour_Angle : Real; Declination : Real; Latitude : Real) return Result
   is
      Check                                  : constant Result :=
        Check_Sky (Hour_Angle, Declination, Latitude);
      Cosine_Product, Half_Hour, Sine, Hav_Z : Real;
   begin
      if not Check.Ok then
         return Check;
      end if;
      Cosine_Product := Fns.Cos (Latitude) * Fns.Cos (Declination);
      Half_Hour := Hour_Angle * 0.5;
      Sine := Fns.Sin (Half_Hour);
      Hav_Z :=
        Real'Min
          (Haversine (Latitude - Declination) + Cosine_Product * Sine * Sine,
           1.0);
      if Is_Zero (Hav_Z) then
         return No_Value_Result (Rate_Zenith_Text'Access);
      end if;
      return
        Value_Of
          (Cosine_Product
           * Sine
           * Fns.Cos (Half_Hour)
           / Fns.Sqrt (Hav_Z * (1.0 - Hav_Z)));
   end Zenith_Distance_Rate;

   function Parallactic_Angle_Rate
     (Hour_Angle : Real; Declination : Real; Latitude : Real) return Result
   is
      Check                                          : constant Result :=
        Check_Sky (Hour_Angle, Declination, Latitude);
      Cos_Lat, Half_Hour, Sine, Factor, X, Y, Dy, Dx : Real;
   begin
      if not Check.Ok then
         return Check;
      end if;
      Cos_Lat := Fns.Cos (Latitude);
      Half_Hour := Hour_Angle * 0.5;
      Sine := Fns.Sin (Half_Hour);
      Factor := 2.0 * Cos_Lat * Fns.Sin (Declination);
      Y := Fns.Sin (Hour_Angle) * Cos_Lat;
      X := Fns.Sin (Latitude - Declination) + Factor * Sine * Sine;
      if Is_Zero (X) and then Is_Zero (Y) then
         return No_Value_Result (Rate_Pole_Text'Access);
      end if;
      Dy := Fns.Cos (Hour_Angle) * Cos_Lat;
      Dx := Factor * Sine * Fns.Cos (Half_Hour);
      return Value_Of ((X * Dy - Y * Dx) / (X * X + Y * Y));
   end Parallactic_Angle_Rate;

   use type Unc.Note_Kind;

   function U_Unwrap (R : Result) return Real is
   begin
      if not R.Ok then
         raise Unc.Plain_Error with Message (R.Failure);
      end if;
      return R.Value;
   end U_Unwrap;

   U_N_Hour_Angle_1 : aliased constant String := "zenith";
   U_N_Hour_Angle_2 : aliased constant String := "declination";
   U_N_Hour_Angle_3 : aliased constant String := "latitude";
   function Hour_Angle_At_Zenith_Distance
     (Zenith, Declination, Latitude : Unc.Measured;
      Correlation                   : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated
   is
      X     : constant Real :=
        U_Unwrap
          (Hour_Angle_At_Zenith_Distance
             (Zenith.Value, Declination.Value, Latitude.Value));
      D     : constant Real := Latitude.Value - Declination.Value;
      Big_D : constant Real :=
        Fns.Cos (Latitude.Value) * Fns.Cos (Declination.Value);
      Hh    : constant Real :=
        Fns.Sin ((Zenith.Value + D) * 0.5)
        * Fns.Sin ((Zenith.Value - D) * 0.5)
        / Big_D;
      Dh    : constant Unc.Real_Array (1 .. 3) :=
        [Fns.Sin (Zenith.Value) / (2.0 * Big_D),
         Fns.Sin (D)
         / (2.0 * Big_D)
         + Hh * Fns.Cos (Latitude.Value) * Fns.Sin (Declination.Value) / Big_D,
         -Fns.Sin (D) / (2.0 * Big_D)
         + Hh
           * Fns.Sin (Latitude.Value)
           * Fns.Cos (Declination.Value)
           / Big_D];
      Q     : constant Real := 1.0 / Fns.Sqrt (Hh * (1.0 - Hh));
      Sig   : constant Real :=
        abs (Dh (1) * Zenith.Std_Dev)
        + abs (Dh (2) * Declination.Std_Dev)
        + abs (Dh (3) * Latitude.Std_Dev);
      P     : Unc.Propagated :=
        Unc.Propagate
          (Limits      =>
             [(U_N_Hour_Angle_1'Access, 0.0, Pi),
              (U_N_Hour_Angle_2'Access, -Half_Pi, Half_Pi),
              (U_N_Hour_Angle_3'Access, -Half_Pi, Half_Pi)],
           Plain_Value => X,
           Gradient    => [Q * Dh (1), Q * Dh (2), Q * Dh (3)],
           Inputs      => [Zenith.Value, Declination.Value, Latitude.Value],
           Std_Dev     =>
             [Zenith.Std_Dev, Declination.Std_Dev, Latitude.Std_Dev],
           Correlation => Correlation);
   begin
      --  The slope is infinite where hav H reaches 0 or 1: near_limit.
      if P.Note = Unc.No_Note
        and then Sig > 0.0
        and then (Hh - 2.0 * Sig < 0.0 or else Hh + 2.0 * Sig > 1.0)
      then
         P.Note := Unc.Near_Limit;
         P.Input := U_N_Hour_Angle_1'Access;
      end if;
      return P;
   end Hour_Angle_At_Zenith_Distance;
   U2_Names         : constant array (1 .. 3) of Text :=
     [new String'("hour_angle"),
      new String'("declination"),
      new String'("latitude")];

   function Hav (X : Real) return Real is
      S : constant Real := Fns.Sin (X * 0.5);
   begin
      return S * S;
   end Hav;

   --  The same unavailable check as the Rust core: no single slope within
   --  2 standard deviations of the zenith or of its opposite point.
   procedure Zenith_Guard
     (Hour_Angle, Declination, Latitude : Unc.Measured; Z : Real)
   is
      Pos : constant Real :=
        Fns.Cos (Latitude.Value)
        * Fns.Cos (Declination.Value)
        * abs Hour_Angle.Std_Dev
        + abs Declination.Std_Dev
        + abs Latitude.Std_Dev;
   begin
      if Pos > 0.0
        and then Pos <= Real'Last
        and then (Z <= 2.0 * Pos or else Pi - Z <= 2.0 * Pos)
      then
         raise Unc.Unavailable_Value
           with
             "no single slope for hour_angle, declination, latitude "
             & "within 2 standard deviations of the zenith or of its "
             & "opposite point";
      end if;
   end Zenith_Guard;

   function Angle_Limits return Unc.Limit_Array
   is ([(U2_Names (1), -Real'Last, Real'Last),
        (U2_Names (2), -Half_Pi, Half_Pi),
        (U2_Names (3), -Half_Pi, Half_Pi)]);

   function Propagate_Angles
     (X                                 : Real;
      G                                 : Unc.Real_Array;
      Hour_Angle, Declination, Latitude : Unc.Measured;
      Correlation                       : Unc.Matrix) return Unc.Propagated
   is (Unc.Propagate
         (Limits      => Angle_Limits,
          Plain_Value => X,
          Gradient    => G,
          Inputs      => [Hour_Angle.Value, Declination.Value, Latitude.Value],
          Std_Dev     =>
            [Hour_Angle.Std_Dev, Declination.Std_Dev, Latitude.Std_Dev],
          Correlation => Correlation));

   --  Arguments y, x of the atan2 of the parallactic angle.
   function Para_Y (H, L : Real) return Real
   is (Fns.Sin (H) * Fns.Cos (L));

   function Para_X (H, D, L : Real) return Real
   is (Fns.Sin (L - D) + 2.0 * Fns.Cos (L) * Fns.Sin (D) * Hav (H));

   function Zenith_Distance
     (Hour_Angle, Declination, Latitude : Unc.Measured;
      Correlation                       : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated
   is
      X  : constant Real :=
        U_Unwrap
          (Zenith_Distance
             (Hour_Angle.Value, Declination.Value, Latitude.Value));
      H  : constant Real := Hour_Angle.Value;
      D  : constant Real := Declination.Value;
      L  : constant Real := Latitude.Value;
      Df : constant Real := L - D;
      Cc : constant Real := Fns.Cos (L) * Fns.Cos (D);
      Hh : constant Real := Hav (H);
      Hz : constant Real := Hav (Df) + Cc * Hh;
      Q  : constant Real := 1.0 / Fns.Sqrt (Hz * (1.0 - Hz));
   begin
      Zenith_Guard (Hour_Angle, Declination, Latitude, X);
      return
        Propagate_Angles
          (X,
           [Q * Cc * Fns.Sin (H) * 0.5,
            Q * (-Fns.Sin (Df) * 0.5 - Fns.Cos (L) * Fns.Sin (D) * Hh),
            Q * (Fns.Sin (Df) * 0.5 - Fns.Sin (L) * Fns.Cos (D) * Hh)],
           Hour_Angle,
           Declination,
           Latitude,
           Correlation);
   end Zenith_Distance;

   function Parallactic_Angle
     (Hour_Angle, Declination, Latitude : Unc.Measured;
      Correlation                       : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated
   is
      X  : constant Real :=
        U_Unwrap
          (Parallactic_Angle
             (Hour_Angle.Value, Declination.Value, Latitude.Value));
      Z  : constant Real :=
        U_Unwrap
          (Zenith_Distance
             (Hour_Angle.Value, Declination.Value, Latitude.Value));
      H  : constant Real := Hour_Angle.Value;
      D  : constant Real := Declination.Value;
      L  : constant Real := Latitude.Value;
      Sh : constant Real := Fns.Sin (H);
      Ch : constant Real := Fns.Cos (H);
      Sd : constant Real := Fns.Sin (D);
      Cd : constant Real := Fns.Cos (D);
      Sl : constant Real := Fns.Sin (L);
      Cl : constant Real := Fns.Cos (L);
      Cx : constant Real := Fns.Cos (L - D);
      Hh : constant Real := Hav (H);
      Y  : constant Real := Para_Y (H, L);
      Xx : constant Real := Para_X (H, D, L);
      R2 : constant Real := Xx * Xx + Y * Y;
      Yt : constant Unc.Real_Array (1 .. 3) := [Ch * Cl, 0.0, -Sh * Sl];
      Xt : constant Unc.Real_Array (1 .. 3) :=
        [Cl * Sd * Sh, -Cx + 2.0 * Cl * Cd * Hh, Cx - 2.0 * Sl * Sd * Hh];
      function Part (I : Positive) return Real
      is ((Xx * Yt (I) - Y * Xt (I)) / R2);
   begin
      Zenith_Guard (Hour_Angle, Declination, Latitude, Z);
      return
        Propagate_Angles
          (X,
           [Part (1), Part (2), Part (3)],
           Hour_Angle,
           Declination,
           Latitude,
           Correlation);
   end Parallactic_Angle;

   function Zenith_Distance_Rate
     (Hour_Angle, Declination, Latitude : Unc.Measured;
      Correlation                       : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated
   is
      X   : constant Real :=
        U_Unwrap
          (Zenith_Distance_Rate
             (Hour_Angle.Value, Declination.Value, Latitude.Value));
      Z   : constant Real :=
        U_Unwrap
          (Zenith_Distance
             (Hour_Angle.Value, Declination.Value, Latitude.Value));
      H   : constant Real := Hour_Angle.Value;
      D   : constant Real := Declination.Value;
      L   : constant Real := Latitude.Value;
      Cc  : constant Real := Fns.Cos (L) * Fns.Cos (D);
      Df  : constant Real := L - D;
      Hh  : constant Real := Hav (H);
      Hz  : constant Real := Real'Min (Hav (Df) + Cc * Hh, 1.0);
      Q   : constant Real := Fns.Sqrt (Hz * (1.0 - Hz));
      Sh  : constant Real := Fns.Sin (H);
      Ch  : constant Real := Fns.Cos (H);
      Dh  : constant Unc.Real_Array (1 .. 3) :=
        [Cc * Sh * 0.5,
         -Fns.Sin (Df) * 0.5 - Fns.Cos (L) * Fns.Sin (D) * Hh,
         Fns.Sin (Df) * 0.5 - Fns.Sin (L) * Fns.Cos (D) * Hh];
      Dc  : constant Unc.Real_Array (1 .. 3) :=
        [0.0, -Fns.Cos (L) * Fns.Sin (D), -Fns.Sin (L) * Fns.Cos (D)];
      Dsc : constant Unc.Real_Array (1 .. 3) := [Ch * 0.5, 0.0, 0.0];
      R   : constant Real := Cc * Sh * 0.5 / Q;
      function Part (I : Positive) return Real
      is ((Dc (I) * Sh * 0.5 + Cc * Dsc (I))
          / Q
          - R * (1.0 - 2.0 * Hz) / (2.0 * Q * Q) * Dh (I));
   begin
      Zenith_Guard (Hour_Angle, Declination, Latitude, Z);
      return
        Propagate_Angles
          (X,
           [Part (1), Part (2), Part (3)],
           Hour_Angle,
           Declination,
           Latitude,
           Correlation);
   end Zenith_Distance_Rate;

   --  The partials of the numerator pair (yp, xp) follow the order of the
   --  inputs: hour angle, declination, latitude. The Rust core has the
   --  declination and latitude columns swapped (reported in the notes).
   function Parallactic_Angle_Rate
     (Hour_Angle, Declination, Latitude : Unc.Measured;
      Correlation                       : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated
   is
      X   : constant Real :=
        U_Unwrap
          (Parallactic_Angle_Rate
             (Hour_Angle.Value, Declination.Value, Latitude.Value));
      Z   : constant Real :=
        U_Unwrap
          (Zenith_Distance
             (Hour_Angle.Value, Declination.Value, Latitude.Value));
      H   : constant Real := Hour_Angle.Value;
      D   : constant Real := Declination.Value;
      L   : constant Real := Latitude.Value;
      Y   : constant Real := Para_Y (H, L);
      Xx  : constant Real := Para_X (H, D, L);
      Sh  : constant Real := Fns.Sin (H);
      Ch  : constant Real := Fns.Cos (H);
      Sd  : constant Real := Fns.Sin (D);
      Cd  : constant Real := Fns.Cos (D);
      Sl  : constant Real := Fns.Sin (L);
      Cl  : constant Real := Fns.Cos (L);
      Cx  : constant Real := Fns.Cos (L - D);
      Hh  : constant Real := Hav (H);
      Yt  : constant Unc.Real_Array (1 .. 3) := [Ch * Cl, 0.0, -Sh * Sl];
      Xt  : constant Unc.Real_Array (1 .. 3) :=
        [Cl * Sd * Sh, -Cx + 2.0 * Cl * Cd * Hh, Cx - 2.0 * Sl * Sd * Hh];
      Yp  : constant Real := Ch * Cl;
      Xp  : constant Real := Cl * Sd * Sh;
      Ypt : constant Unc.Real_Array (1 .. 3) := [-Sh * Cl, 0.0, -Ch * Sl];
      Xpt : constant Unc.Real_Array (1 .. 3) :=
        [Cl * Sd * Ch, Cl * Cd * Sh, -Sl * Sd * Sh];
      N   : constant Real := Xx * Yp - Y * Xp;
      R2  : constant Real := Xx * Xx + Y * Y;
      function Part (I : Positive) return Real
      is ((Xt (I) * Yp + Xx * Ypt (I) - Yt (I) * Xp - Y * Xpt (I))
          / R2
          - N * (2.0 * (Xx * Xt (I) + Y * Yt (I))) / (R2 * R2));
   begin
      Zenith_Guard (Hour_Angle, Declination, Latitude, Z);
      return
        Propagate_Angles
          (X,
           [Part (1), Part (2), Part (3)],
           Hour_Angle,
           Declination,
           Latitude,
           Correlation);
   end Parallactic_Angle_Rate;

end Ricemath_Astro_Obs.Horizon;
