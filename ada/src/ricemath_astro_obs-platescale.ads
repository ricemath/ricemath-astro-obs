--  Plate scale and diffraction limit. Port of src/platescale.rs.
--  Angles in radians; lengths in one common unit. Invalid_Input: a
--  nonfinite or out-of-range argument, checked in argument order.
--  No_Value: a nonfinite result, or a sine above 1.

with Ricemath_Astro_Obs.Uncertainty;

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Platescale with SPARK_Mode => Off is
   package Unc is new Ricemath_Astro_Obs.Uncertainty (Real);
   --  Float arithmetic and elementary math functions require SPARK Off.
   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   function Plate_Scale (Focal_Length : Real) return Result;
   --  1 / f, in rad per length unit. f > 0.
   function Angular_Size (Size : Real; Focal_Length : Real) return Result;
   --  2 atan (size / (f + f)), in rad. size >= 0, f > 0.
   function Size_From_Angle (Angle : Real; Focal_Length : Real) return Result;
   --  2 f tan (angle / 2), in length units. angle in [0, pi), f > 0.
   function Focal_Plane_Angle
     (Offset : Real; Focal_Length : Real) return Result;
   --  atan2 (offset, f), in rad. offset finite, f > 0.
   function Focal_Plane_Offset
     (Angle : Real; Focal_Length : Real) return Result;
   --  f tan (angle), in length units. |angle| < pi/2, f > 0.
   function Diffraction_Limit
     (Wavelength : Real; Aperture : Real) return Result;
   --  asin (u), u = 1.2196698912665045 wavelength / aperture, in rad.
   --  Wavelength and aperture > 0, same unit. u > 1 gives No_Value.
   --  Uncertainty overloads: the inputs are Measured, in the plain order.
   --  The value is the plain result. Failures raise the exceptions of Unc.
   function Angular_Size
     (Size, Focal_Length : Unc.Measured;
      Correlation        : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
   function Diffraction_Limit
     (Wavelength, Aperture : Unc.Measured;
      Correlation          : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
   function Focal_Plane_Angle
     (Offset, Focal_Length : Unc.Measured;
      Correlation          : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
   function Focal_Plane_Offset
     (Angle, Focal_Length : Unc.Measured;
      Correlation         : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
   --  Uncertainty overloads of part 2: Measured inputs in the plain order.
   function Plate_Scale
     (Focal_Length : Unc.Measured;
      Correlation  : Unc.Matrix := Unc.Identity (1)) return Unc.Propagated;
   function Size_From_Angle
     (Angle, Focal_Length : Unc.Measured;
      Correlation         : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
end Ricemath_Astro_Obs.Platescale;
