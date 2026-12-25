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
end Ricemath_Astro_Obs.Horizon;
