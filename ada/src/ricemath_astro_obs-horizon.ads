--  The zenith distance, the parallactic angle and their rates, from the
--  hour angle, the declination and the latitude. Port of src/horizon.rs.
--
--  All angles are in radians. With H the hour angle, d the declination and
--  p the latitude, the haversine is hav x = sin^2 (x / 2). The zenith
--  distance z has hav z = hav (p - d) + cos p cos d hav H. The inputs are
--  checked in the order of the arguments: the hour angle is finite, the
--  declination and the latitude are finite and in [-pi/2, pi/2].
--  A result that is not finite is No_Value.

with Ricemath_Astro_Obs.Uncertainty;

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Horizon with SPARK_Mode => Off is
   package Unc is new Ricemath_Astro_Obs.Uncertainty (Real);
   --  SPARK_Mode is Off: the units use float arithmetic and math functions.
   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The value of a call, or its error.

   function Zenith_Distance
     (Hour_Angle : Real; Declination : Real; Latitude : Real) return Result;
   --  z = 2 asin (sqrt (min (1, hav z))). Units: radians in and out.
   --  Errors: the input errors above, then No_Value when not finite.

   function Parallactic_Angle
     (Hour_Angle : Real; Declination : Real; Latitude : Real) return Result;
   --  q = atan2 (sin H cos p,
   --  sin (p - d) + 2 cos p sin d hav H). Units: radians.
   --  Errors: the input errors above; No_Value at the zenith or a pole,
   --  where both arguments of atan2 are 0.

   function Hour_Angle_At_Zenith_Distance
     (Zenith : Real; Declination : Real; Latitude : Real) return Result;
   --  H = 2 asin (sqrt (hav H)), with
   --  hav H = sin ((z + d') / 2) sin ((z - d') / 2) / (cos p cos d) and
   --  d' = p - d. Units: radians. Errors, in order: Invalid_Input "zenith"
   --  when not finite or outside [0, pi]; the declination and latitude
   --  errors; No_Value when hav H is outside [0, 1] (the object never
   --  reaches this zenith distance, or is always beyond it).

   function Zenith_Distance_Rate
     (Hour_Angle : Real; Declination : Real; Latitude : Real) return Result;
   --  dz/dH = cos p cos d sin (H/2) cos (H/2) / sqrt (hav z (1 - hav z)).
   --  Units: radians per radian. Errors: the input errors above; No_Value
   --  at the zenith (hav z = 0).

   function Parallactic_Angle_Rate
     (Hour_Angle : Real; Declination : Real; Latitude : Real) return Result;
   --  dq/dH = (x dy - y dx) / (x^2 + y^2), with x and y the arguments of
   --  the atan2 of Parallactic_Angle. Units: radians per radian. Errors:
   --  the input errors above; No_Value when x and y are 0.
   --  Uncertainty overloads: the inputs are Measured, in the plain order.
   --  The value is the plain result. Failures raise the exceptions of Unc.
   function Hour_Angle_At_Zenith_Distance
     (Zenith, Declination, Latitude : Unc.Measured;
      Correlation                   : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated;
   --  Uncertainty overloads of part 2: Measured inputs in the plain order.
   function Zenith_Distance
     (Hour_Angle, Declination, Latitude : Unc.Measured;
      Correlation                       : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated;
   function Parallactic_Angle
     (Hour_Angle, Declination, Latitude : Unc.Measured;
      Correlation                       : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated;
   function Zenith_Distance_Rate
     (Hour_Angle, Declination, Latitude : Unc.Measured;
      Correlation                       : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated;
   function Parallactic_Angle_Rate
     (Hour_Angle, Declination, Latitude : Unc.Measured;
      Correlation                       : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated;
end Ricemath_Astro_Obs.Horizon;
