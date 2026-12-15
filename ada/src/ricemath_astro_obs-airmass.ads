--  The airmass of a plane-parallel and of a homogeneous spherical
--  atmosphere, without refraction. Port of src/airmass.rs.
--
--  For a shell of height H over a sphere of radius R, r = R / H and
--  c = cos z, the chord from the surface to the top of the shell is
--     X = sqrt ((r c)**2 + 2 r + 1) - r c
--       = (2 r + 1) / (sqrt ((r c)**2 + 2 r + 1) + r c)   (c >= 0, used)
--  For c < 0 the first form is a sum of two positive terms and is used.

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Airmass
  with SPARK_Mode => Off
is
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

   function Airmass_Plane_Parallel (Zenith : Real) return Result;
   --  The airmass sec z of a plane-parallel atmosphere.
   --  Formula: 1 / cos (Zenith). Unit: Zenith in radians, result
   --  without unit.
   --  Errors: Invalid_Input "zenith" when Zenith is not finite, is below 0
   --  or is at least pi/2 (rounded to Real); No_Value when the result is
   --  not finite.

   function Airmass_Spherical
     (Zenith : Real; Radius_Ratio : Real) return Result;
   --  The airmass of a homogeneous spherical atmosphere.
   --  Formula: see the package comment. Units: Zenith in radians,
   --  Radius_Ratio = R / H without unit, result without unit.
   --  Errors, in this order: Invalid_Input "zenith" when Zenith is not
   --  finite or is outside [0, pi/2]; Invalid_Input "radius_ratio" when
   --  Radius_Ratio is not finite, is not above 0 or is above Real'Last / 4;
   --  No_Value when the result is not finite.
end Ricemath_Astro_Obs.Airmass;
