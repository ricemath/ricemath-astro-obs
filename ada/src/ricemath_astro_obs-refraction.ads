--  Atmospheric refraction: the plane-parallel layer with an index, the
--  differential form, the tangent series and the spherical shell. Port of
--  src/refraction.rs.
--
--  All angles are in radians. An index is the refractive index at the
--  observer (at least 1). The result is the refraction R = true zenith
--  distance - apparent zenith distance, in radians. A result that is not
--  finite is No_Value.

with Ricemath_Astro_Obs.Uncertainty;

generic
   type Real is digits <>;
package Ricemath_Astro_Obs.Refraction with SPARK_Mode => Off is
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

   function Refraction_From_Apparent
     (Apparent_Zenith : Real; Index : Real) return Result;
   --  R = asin (s (n - 1) (n + 1) / (n cos z + sqrt ((1 - u) (1 + u)))),
   --  with s = sin z and u = n s. Units: radians. Errors, in order:
   --  Invalid_Input "apparent_zenith" (finite, in [0, pi/2]), "index"
   --  (finite, at least 1); No_Value when u > 1 (no ray). R is 0 when
   --  s <= 0 or n <= 1.

   function Refraction_From_True
     (True_Zenith : Real; Index : Real) return Result;
   --  The inverse of Refraction_From_Apparent in closed form. Units:
   --  radians. Errors: Invalid_Input "true_zenith", "index" as above.

   function Differential_Refraction
     (True_Zenith : Real; Index_1 : Real; Index_2 : Real) return Result;
   --  The refraction at Index_2 minus the one at Index_1 for the same true
   --  zenith distance. Units: radians. Errors: Invalid_Input
   --  "true_zenith", "index_1", "index_2", in this order.

   function Refraction_Tan_Series
     (Apparent_Zenith : Real; A : Real; B : Real) return Result;
   --  R = t (a + b t^2), t = tan z. Units: radians; A and B in radians.
   --  Errors: Invalid_Input "apparent_zenith" (finite, in [0, pi/2)), "a",
   --  "b" (finite).

   function Refraction_Shell_From_Apparent
     (Apparent_Zenith : Real; Index : Real; Radius_Ratio : Real) return Result;
   --  Refraction of a homogeneous shell; Radius_Ratio is the observer
   --  radius over the shell thickness. Units: radians. Errors: Invalid_Input
   --  "apparent_zenith", "index", "radius_ratio" (finite, above 0, at most
   --  a quarter of the largest value); No_Value when the outgoing sine at
   --  the shell top is above 1.

   function Refraction_Shell_From_True
     (True_Zenith : Real; Index : Real; Radius_Ratio : Real) return Result;
   --  The inverse of the shell form, by bisection (at most 200 steps).
   --  Units: radians. Errors: as the apparent form, with "true_zenith".
   --  Uncertainty overloads: the inputs are Measured, in the plain order.
   --  The value is the plain result. Failures raise the exceptions of Unc.
   function Differential_Refraction
     (True_Zenith, Index_1, Index_2 : Unc.Measured;
      Correlation                   : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated;
   --  Uncertainty overloads of part 2: Measured inputs in the plain order.
   function Refraction_From_Apparent
     (Apparent_Zenith, Index : Unc.Measured;
      Correlation            : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
   function Refraction_From_True
     (True_Zenith, Index : Unc.Measured;
      Correlation        : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated;
   function Refraction_Tan_Series
     (Apparent_Zenith, A, B : Unc.Measured;
      Correlation           : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated;
   function Refraction_Shell_From_Apparent
     (Apparent_Zenith, Index, Radius_Ratio : Unc.Measured;
      Correlation                          : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated;
   function Refraction_Shell_From_True
     (True_Zenith, Index, Radius_Ratio : Unc.Measured;
      Correlation                      : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated;
end Ricemath_Astro_Obs.Refraction;
