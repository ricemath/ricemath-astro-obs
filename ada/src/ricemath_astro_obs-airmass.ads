--  The airmass of a plane-parallel and of a homogeneous spherical
--  atmosphere, without refraction. Port of src/airmass.rs.
--
--  For a shell of height H over a sphere of radius R, r = R / H and
--  c = cos z, the chord from the surface to the top of the shell is
--  X = sqrt ((r c)**2 + 2 r + 1) - r c
--  = (2 r + 1) / (sqrt ((r c)**2 + 2 r + 1) + r c)   (c >= 0, used)
--  For c < 0 the first form is a sum of two positive terms and is used.

with Ricemath_Astro_Obs.Uncertainty;

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Airmass with SPARK_Mode => Off is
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
   --  Six interpolative formulas of the article "Air mass (astronomy)" of
   --  Wikipedia. Port of the functions of the same names in src/airmass.rs.
   --  Unit: Zenith in radians, result without unit.
   --  Errors: Invalid_Input "zenith" when Zenith is not finite or is
   --  outside the range; No_Value when the result is not finite.
   function Airmass_Young_Irvine (Zenith : Real) return Result;
   --  True zenith angle; range [0, 80 degrees].
   function Airmass_Hardie (Zenith : Real) return Result;
   --  Apparent zenith angle; range [0, 85 degrees].
   function Airmass_Rozenberg (Zenith : Real) return Result;
   --  Apparent zenith angle; range [0, pi/2].
   function Airmass_Kasten_Young (Zenith : Real) return Result;
   --  Apparent zenith angle; range [0, pi/2].
   function Airmass_Young (Zenith : Real) return Result;
   --  True zenith angle; range [0, pi/2].
   function Airmass_Pickering (Zenith : Real) return Result;
   --  Apparent zenith angle; range [0, pi/2].

   --  Uncertainty overloads: the inputs are Measured, in the plain order.
   --  The value is the plain result. Failures raise the exceptions of Unc.
   function Airmass_Plane_Parallel
     (Zenith : Unc.Measured; Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated;
   function Airmass_Spherical
     (Zenith, Radius_Ratio : Unc.Measured;
      Correlation          : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
end Ricemath_Astro_Obs.Airmass;
