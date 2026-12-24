with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Astro_Obs.Platescale;
with Ricemath_Astro_Obs.Seeing;

--  Given the public API, when properties run, then inverses and errors agree.
package body Platescale_Tests is
   use AUnit.Assertions;
   use Ricemath_Astro_Obs;

   package Plate32 is new Ricemath_Astro_Obs.Platescale (Float);
   package Plate64 is new Ricemath_Astro_Obs.Platescale (Long_Float);
   package See64 is new Ricemath_Astro_Obs.Seeing (Long_Float);

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding function Name (T : Case_Type) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Case_Type);

   type Reals is array (Positive range <>) of Long_Float;
   Zero : constant Long_Float := Long_Float'Value ("0.0");
   Nan : constant Long_Float := Zero / Zero;
   Inf : constant Long_Float := 1.0 / Zero;
   --  Direct values and error order of the platescale functions.
   procedure Test_Platescale (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Plate64;
      P    : constant Result := Plate_Scale (2.0);
      A    : constant Result := Angular_Size (2.0, 1.0);
      Bad  : constant Result := Angular_Size (-1.0, -1.0);
      D : constant See64.Result := See64.Dawes_Limit (100.0);
      F : constant See64.Result := See64.Seeing_Fwhm_Fried (5.0e-7, 1.0e-2);
      S : constant See64.Result := See64.Seeing_Fwhm_Power (1.0e-6, 2.0, 1.0);
      Wide : constant Result := Diffraction_Limit (1.0, 1.0);
      Off  : constant Result := Focal_Plane_Offset (1.5707963267948966, 1.0);
   begin
      Assert (P.Ok and then P.Value = 0.5, "plate scale is exact");
      Assert (D.Ok and then abs (D.Value - 5.623839e-6) < 1.0e-12, "Dawes limit");
      Assert (F.Ok and then abs (F.Value - 4.9e-5) < 1.0e-15, "Fried seeing");
      Assert (S.Ok and then S.Value < 1.0e-6, "seeing wavelength scaling");
      Assert (not See64.Dawes_Limit (0.0).Ok, "Dawes rejects zero aperture");
      Assert (A.Ok and then abs (A.Value - 1.5707963267948966) < 1.0e-15,
              "angular size of 2 at f 1");
      Assert (not Bad.Ok and then Bad.Failure.Name.all = "size",
              "size is checked first");
      Assert (not Wide.Ok and then Wide.Failure.Kind = No_Value,
              "sine above 1 has no value");
      Assert (not Off.Ok and then Off.Failure.Name.all = "angle",
              "angle at pi/2 is invalid");
      for Angle of Reals'[-1.5707963267948966, 1.5707963267948966] loop
         Assert (not Focal_Plane_Offset (Angle, 1.0).Ok,
                 "both right angles are excluded");
      end loop;
      Assert (Size_From_Angle (Nan, 0.0).Failure.Name.all = "angle"
              and then Focal_Plane_Angle (Inf, 0.0).Failure.Name.all = "offset"
              and then Focal_Plane_Offset (Nan, 0.0).Failure.Name.all = "angle"
              and then Diffraction_Limit (0.0, 0.0).Failure.Name.all = "wavelength",
              "first argument errors precede second argument errors");
      declare
         C64 : constant Long_Float := 1.2196698912665045;
         Expected : constant Long_Float := C64 * 5.5e-7 / 8.2;
      begin
         Assert (abs (Diffraction_Limit (5.5e-7, 8.2).Value - Expected)
                 <= 1.0e-12 * Expected, "diffraction small angle");
         Assert (not Diffraction_Limit (0.21, 0.1).Ok, "no ring");
      end;
      Assert (abs (Angular_Size (1.0e-6, 1.0).Value - 1.0e-6)
              <= 1.0e-18, "Rust small angle");
      for Focal of Reals'[1.0, 2000.0] loop
         Assert (Plate_Scale (Focal).Value = 1.0 / Focal, "Rust axis scale");
      end loop;
   end Test_Platescale;

   --  Given focal-plane lengths, their angles invert in both precisions.
   generic
      type Real is digits <>;
      with package Plate is new Ricemath_Astro_Obs.Platescale (Real);
   procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      type Reals is array (Positive range <>) of Real;
      E : constant Real := Real'Model_Epsilon;
      R : Real;
   begin
      for Size of Reals'[0.0, 1.0e-6, 36.0, 2000.0] loop
         R := Plate.Angular_Size (Size, 2000.0).Value;
         Assert (abs (Plate.Size_From_Angle (R, 2000.0).Value - Size)
                 <= 16.0 * E * Size, "size inverse");
      end loop;
      for Offset of Reals'[-50.0, 0.0, 10.0] loop
         R := Plate.Focal_Plane_Angle (Offset, 2000.0).Value;
         Assert (abs (Plate.Focal_Plane_Offset (R, 2000.0).Value - Offset)
                 <= 16.0 * E * abs Offset, "offset inverse");
      end loop;
      R := Plate.Angular_Size (1.0e-5, 1000.0).Value;
      Assert (abs (R - 1.0e-8) <= 4.0 * E * 1.0e-8, "small angle");
      Assert (Plate.Plate_Scale (1000.0).Value = 1.0 / 1000.0, "axis scale");
   end Properties;
   procedure Props32 is new Properties (Float, Plate32);
   procedure Props64 is new Properties (Long_Float, Plate64);
   overriding function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Platescale");
   end Name;

   overriding procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Props32'Access, "Rust properties f32");
      Register_Routine (T, Props64'Access, "Rust properties f64");
      Register_Routine (T, Test_Platescale'Access, "Platescale values");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Item   : constant AUnit.Test_Cases.Test_Case_Access := new Case_Type;
   begin
      Result.Add_Test (Item);
      return Result;
   end Suite;
end Platescale_Tests;
