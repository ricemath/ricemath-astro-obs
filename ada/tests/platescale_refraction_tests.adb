with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Astro_Obs.Platescale;
with Ricemath_Astro_Obs.Refraction;

--  Given generated fixtures, when replayed, then both precisions pass.
--  Given the public API, when properties run, then inverses and errors agree.
package body Platescale_Refraction_Tests is
   use AUnit.Assertions;
   use Ricemath_Astro_Obs;

   package Plate32 is new Ricemath_Astro_Obs.Platescale (Float);
   package Plate64 is new Ricemath_Astro_Obs.Platescale (Long_Float);

   package Ref32 is new Ricemath_Astro_Obs.Refraction (Float);
   package Ref64 is new Ricemath_Astro_Obs.Refraction (Long_Float);
   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding function Name (T : Case_Type) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Case_Type);

   --  Direct values and error order of the platescale functions.
   procedure Test_Platescale (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Plate64;
      P    : constant Result := Plate_Scale (2.0);
      A    : constant Result := Angular_Size (2.0, 1.0);
      Bad  : constant Result := Angular_Size (-1.0, -1.0);
      Wide : constant Result := Diffraction_Limit (1.0, 1.0);
      Off  : constant Result := Focal_Plane_Offset (1.5707963267948966, 1.0);
   begin
      Assert (P.Ok and then P.Value = 0.5, "plate scale is exact");
      Assert (A.Ok and then abs (A.Value - 1.5707963267948966) < 1.0e-15,
              "angular size of 2 at f 1");
      Assert (not Bad.Ok and then Bad.Failure.Name.all = "size",
              "size is checked first");
      Assert (not Wide.Ok and then Wide.Failure.Kind = No_Value,
              "sine above 1 has no value");
      Assert (not Off.Ok and then Off.Failure.Name.all = "angle",
              "angle at pi/2 is invalid");
   end Test_Platescale;

   generic
      type Real is digits <>;
      with package Plate is new Ricemath_Astro_Obs.Platescale (Real);
      with package Ref is new Ricemath_Astro_Obs.Refraction (Real);
   procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ref;
      type Reals is array (Positive range <>) of Real;
      E : constant Real := Real'Epsilon;
      C64 : constant Long_Float := 1.5707963267948966;
      H : constant Real := Real (C64);
      N : constant Real := Real (Long_Float'(1.000293));
      M : constant Real := Real (Long_Float'(1.0003));
      R, Back, D, Z, Previous, S, Plane : Real := 0.0;
   begin
      for Size of Reals'[1.0e-6, 36.0, 2000.0] loop
         R := Plate.Angular_Size (Size, 2000.0).Value;
         Assert (abs (Plate.Size_From_Angle (R, 2000.0).Value - Size) <= 16.0*E*Size, "size inverse");
      end loop;
      for Offset of Reals'[-50.0, 10.0] loop
         R := Plate.Focal_Plane_Angle (Offset, 2000.0).Value;
         Assert (abs (Plate.Focal_Plane_Offset (R, 2000.0).Value - Offset) <= 16.0*E*abs Offset, "offset inverse");
      end loop;
      for I in 0 .. 15 loop
         Z := Real (I) / 10.0;
         R := Refraction_From_Apparent (Z, N).Value;
         Assert ((I = 0 and then R = 0.0) or else R > Previous, "monotonic");
         Previous := R;
         Back := Refraction_From_True (Z + R, N).Value;
         Assert (abs (Back - R) <= 8.0*E, "plane inverse");
         Assert (Refraction_From_Apparent (Z, 1.0).Value = 0.0 and then Refraction_From_True (Z, 1.0).Value = 0.0, "vacuum");
         D := Differential_Refraction (Z, N, M).Value;
         Back := Refraction_From_True (Z, M).Value - Refraction_From_True (Z, N).Value;
         Assert (abs (D - Back) <= 0.05*E and then abs (D + Differential_Refraction (Z, M, N).Value) <= E*abs D, "differential");
         R := Refraction_Tan_Series (Z, 0.000283, -3.2e-7).Value;
         Back := Refraction_Tan_Series (Z, 0.000283, 0.0).Value + Refraction_Tan_Series (Z, 0.0, -3.2e-7).Value;
         Assert (abs (R - Back) <= 4.0*E*(1.0 + abs R), "series linearity");
      end loop;
      Assert (abs (Refraction_From_True (0.5, Real (1.0e20)).Value - 0.5) <= 4.0*E, "large index");
      for Index of Reals'[1.0, 1.0 + 1.0/3000.0, 1.3] loop
         Assert (Refraction_From_Apparent (0.0, Index).Value = 0.0 and then Refraction_From_True (0.0, Index).Value = 0.0, "zenith");
         for Radius of Reals'[10.0, 800.0, 1.0e6] loop
            for Angle of Reals'[0.001, 0.5, 0.75] loop
               S := Refraction_Shell_From_Apparent (Angle, Index, Radius).Value;
               Back := Refraction_Shell_From_True (Angle + S, Index, Radius).Value;
               Plane := Refraction_From_Apparent (Angle, Index).Value;
               Assert (abs (S - Back) <= 64.0*E*(Angle + S) and then S <= Plane + 64.0*E*Plane, "shell inverse and curvature");
            end loop;
         end loop;
      end loop;
      S := Refraction_Shell_From_Apparent (0.5, M, 1.0e12).Value;
      Plane := Refraction_From_Apparent (0.5, M).Value;
      Assert (abs (S - Plane) <= 64.0*E, "plane limit");
      R := Refraction_Shell_From_True (H, 1.3, 800.0).Value;
      Assert (abs (Refraction_Shell_From_Apparent (H - R, 1.3, 800.0).Value - R) <= 64.0*E*(1.0 + H), "shell horizon");
      Assert (abs (Refraction_Shell_From_Apparent (H, 2.0, 1.0).Value - H/1.5) <= 4.0*E, "grazing ray");
      S := Real'Succ (0.0);
      R := Refraction_Shell_From_Apparent (0.5, Real'Last, S).Value;
      Assert (R > 0.0 and then R <= Real'Last*S, "subnormal shell");
      R := Refraction_Shell_From_True (4.0*Real'Model_Small, Real'Succ (1.0), 1.0).Value;
      Assert (R = 2.0*S, "last midpoint rounds to upper bound");
      R := Refraction_Shell_From_Apparent (-0.0, 2.0, 1.0).Value;
      Assert (R = 0.0 and then Real'Copy_Sign (1.0, R) = 1.0, "positive zero");
      Assert (not Refraction_From_Apparent (1.5, 1.5).Ok and then Refraction_From_Apparent (1.5, 0.99).Failure.Name.all = "index", "no ray and low index");
   end Properties;
   procedure Props32 is new Properties (Float, Plate32, Ref32);
   procedure Props64 is new Properties (Long_Float, Plate64, Ref64);
   overriding function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Platescale and refraction");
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
end Platescale_Refraction_Tests;
