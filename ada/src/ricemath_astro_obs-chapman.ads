--  The airmass of an exponential (isothermal) spherical atmosphere
--  without refraction. Port of src/chapman.rs.
--
--  Lengths are in scale heights. With r the ratio of the planet radius to
--  the scale height and c = cos z, the height along the ray at the distance
--  s is h(s) = s (s + 2 r c) / (sqrt (r^2 + s^2 + 2 r s c) + r).
--  The airmass is X = integral from 0 to infinity of exp (-h (s)) ds.
--  It is summed with the exp-sinh rule: s = exp ((pi / 2) sinh u), trapezoid
--  step 1/2, halved at most 8 times.

with Ricemath_Astro_Obs.Uncertainty;

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Chapman with SPARK_Mode => Off is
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

   function Airmass_Exponential
     (Zenith : Real; Radius_Ratio : Real) return Result;
   --  The airmass of an exponential atmosphere. At Zenith = 0 it is 1.
   --  Formula: see the package comment. Units: Zenith in radians,
   --  Radius_Ratio = R / H without unit, result without unit.
   --  Errors, in this order: Invalid_Input "zenith" when Zenith is not
   --  finite or is outside [0, pi/2]; Invalid_Input "radius_ratio" when
   --  Radius_Ratio is not finite, is not above 0 or is above Real'Last / 4;
   --  No_Value when the result is not finite.
   --  Uncertainty overloads: the inputs are Measured, in the plain order.
   --  The value is the plain result. Failures raise the exceptions of Unc.
   function Airmass_Exponential
     (Zenith, Radius_Ratio : Unc.Measured;
      Correlation          : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
end Ricemath_Astro_Obs.Chapman;
