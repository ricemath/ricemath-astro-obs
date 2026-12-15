with Ada.Directories;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Astro_Obs.Platescale;
with Ricemath_Astro_Obs.Refraction;

--  Given generated fixtures, when replayed, then both precisions pass.
--  Given the public API, when properties run, then inverses and errors agree.
package body Platescale_Refraction_Tests is
   use AUnit.Assertions;
   use Ricemath_Astro_Obs;
   use Ada.Strings.Unbounded;

   package Plate32 is new Ricemath_Astro_Obs.Platescale (Float);
   package Plate64 is new Ricemath_Astro_Obs.Platescale (Long_Float);

   package Ref32 is new Ricemath_Astro_Obs.Refraction (Float);
   package Ref64 is new Ricemath_Astro_Obs.Refraction (Long_Float);

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding function Name (T : Case_Type) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Case_Type);

   type Cells is array (1 .. 16) of Unbounded_String;

   procedure Split (Line : String; Row : out Cells; Count : out Natural) is
      Start : Positive := Line'First;
   begin
      Count := 0;
      for I in Line'First .. Line'Last + 1 loop
         if I > Line'Last or else Line (I) = ASCII.HT then
            Count := Count + 1;
            Row (Count) := To_Unbounded_String (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
   end Split;

   --  Zero is a run-time value: the compiler must not fold the division.
   Zero : constant Long_Float := Long_Float'Value ("0.0");

   function To_Long (S : String) return Long_Float
   is (if S = "nan" then Zero / Zero
       elsif S = "inf" then 1.0 / Zero
       elsif S = "-inf" then -1.0 / Zero
       else Long_Float'Value (S));

   generic
      type Real is digits <>;
      with package Plate is new Ricemath_Astro_Obs.Platescale (Real);
      with package Ref is new Ricemath_Astro_Obs.Refraction (Real);
   function Replay (File : String; Rows : out Natural) return Natural;

   function Replay (File : String; Rows : out Natural) return Natural is
      Eps      : constant Long_Float := Long_Float (Real'Epsilon);
      Input    : Ada.Text_IO.File_Type;
      Row      : Cells;
      Header   : Cells;
      Count    : Natural;
      Fields   : Natural;
      Failures : Natural := 0;

      function Cell (Name : String) return String is
      begin
         for I in 1 .. Fields loop
            if To_String (Header (I)) = Name then
               return To_String (Row (I));
            end if;
         end loop;
         raise Program_Error with "no column " & Name;
      end Cell;

      function Arg (Name : String) return Real
      is (if Cell (Name) = "-" then 0.0 else Real (To_Long (Cell (Name))));

      procedure Check (R : Plate.Result) is
         Want  : constant String := Cell ("error");
         Pre   : constant String := "InvalidInput:";
         Named : constant Boolean :=
           Want'Length > Pre'Length
           and then Want (Want'First .. Want'First + Pre'Length - 1) = Pre;
         Bound : constant Long_Float :=
           (if Want = "-" then
              To_Long (Cell ("k")) * (Eps * To_Long (Cell ("scale")))
            else 0.0);
         Good  : Boolean;
      begin
         if Want = "-" then
            Good := R.Ok
              and then abs (Long_Float (R.Value) - To_Long (Cell ("o")))
                       <= Bound;
            if Good and then Cell ("x") /= "-" then
               Good := abs (Long_Float (R.Value) - To_Long (Cell ("x"))) <= Bound + abs (To_Long (Cell ("x")) - To_Long (Cell ("o")));
            end if;
         elsif R.Ok then
            Good := False;
         elsif Named then
            Good := R.Failure.Kind = Invalid_Input
              and then R.Failure.Name.all
                       = Want (Want'First + Pre'Length .. Want'Last);
         else
            Good := R.Failure.Kind = No_Value;
         end if;
         if not Good then
            Failures := Failures + 1;
            Ada.Text_IO.Put_Line (File & ": row failed: " & Cell ("function"));
         end if;
      end Check;

      procedure Check_Ref (R : Ref.Result) is
      begin
         Check ((if R.Ok then (True, R.Value) else (False, R.Failure)));
      end Check_Ref;

      procedure Run_Row is
         Fn : constant String := Cell ("function");
         A1 : constant Real := Arg ("a1");
         A2 : constant Real := Arg ("a2");
         A3 : constant Real := Arg ("a3");
         use Plate;
      begin
         Rows := Rows + 1;
         if Fn = "plate_scale" then
            Check (Plate_Scale (A1));
         elsif Fn = "angular_size" then
            Check (Angular_Size (A1, A2));
         elsif Fn = "size_from_angle" then
            Check (Size_From_Angle (A1, A2));
         elsif Fn = "focal_plane_angle" then
            Check (Focal_Plane_Angle (A1, A2));
         elsif Fn = "focal_plane_offset" then
            Check (Focal_Plane_Offset (A1, A2));
         elsif Fn = "diffraction_limit" then
            Check (Diffraction_Limit (A1, A2));
         elsif Fn = "refraction_from_apparent" then
            Check_Ref (Ref.Refraction_From_Apparent (A1, A2));
         elsif Fn = "refraction_from_true" then
            Check_Ref (Ref.Refraction_From_True (A1, A2));
         elsif Fn = "differential_refraction" then
            Check_Ref (Ref.Differential_Refraction (A1, A2, A3));
         elsif Fn = "refraction_tan_series" then
            Check_Ref (Ref.Refraction_Tan_Series (A1, A2, A3));
         elsif Fn = "refraction_shell_from_apparent" then
            Check_Ref (Ref.Refraction_Shell_From_Apparent (A1, A2, A3));
         else
            Check_Ref (Ref.Refraction_Shell_From_True (A1, A2, A3));
         end if;
      end Run_Row;
   begin
      Rows := 0;
      Ada.Text_IO.Open (Input, Ada.Text_IO.In_File, File);
      loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (Input);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Split (Line, Header, Fields);
               exit;
            end if;
         end;
      end loop;
      while not Ada.Text_IO.End_Of_File (Input) loop
         Split (Ada.Text_IO.Get_Line (Input), Row, Count);
         if Count = Fields
           and then Cell ("function") in
             "plate_scale" | "angular_size" | "size_from_angle"
             | "focal_plane_angle" | "focal_plane_offset"
             | "diffraction_limit" | "refraction_from_apparent"
             | "refraction_from_true" | "differential_refraction"
             | "refraction_tan_series" | "refraction_shell_from_apparent"
             | "refraction_shell_from_true"
         then
            Run_Row;
         end if;
      end loop;
      Ada.Text_IO.Close (Input);
      return Failures;
   end Replay;

   function Fixture (Name : String) return String
   is (if Ada.Directories.Exists ("../tests/fixtures/" & Name)
       then "../tests/fixtures/" & Name
       else "tests/fixtures/" & Name);

   function Replay_32 is new Replay (Float, Plate32, Ref32);
   function Replay_64 is new Replay (Long_Float, Plate64, Ref64);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R64, R32 : Natural;
      B64      : constant Natural := Replay_64 (Fixture ("values.tsv"), R64);
      B32      : constant Natural :=
        Replay_32 (Fixture ("values_f32.tsv"), R32);
   begin
      Assert (R64 = 571 and then R32 = 565, "missing fixture rows");
      Assert (B64 = 0, "failed f64 rows:" & B64'Image);
      Assert (B32 = 0, "failed f32 rows:" & B32'Image);
   end Test_Replay;

   procedure Test_Shell_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R64, R32 : Natural;
      B64 : constant Natural := Replay_64
        (Fixture ("../../tests/data/shellrefraction.tsv"), R64);
      B32 : constant Natural := Replay_32
        (Fixture ("../../tests/data/shellrefraction_f32.tsv"), R32);
   begin
      Assert (R64 = 91 and then R32 = 91, "shell row counts");
      Assert (B64 = 0 and then B32 = 0, "shell fixture failures");
   end Test_Shell_Replay;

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
   procedure Properties;
   procedure Properties is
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
   procedure Test_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Props32;
      Props64;
   end Test_Properties;

   overriding function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Platescale and refraction");
   end Name;

   overriding procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Properties'Access, "Rust properties f32/f64");
      Register_Routine (T, Test_Replay'Access, "Replay f64 and f32 rows");
      Register_Routine (T, Test_Shell_Replay'Access, "Shell replay");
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
