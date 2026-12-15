with Ada.Directories;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Astro_Obs.Platescale;
with Ricemath_Astro_Obs.Refraction;

package body Platescale_Refraction_Tests is
   use AUnit.Assertions;
   use Ricemath_Astro_Obs;
   use Ada.Strings.Unbounded;

   package Plate32 is new Ricemath_Astro_Obs.Platescale (Float);
   package Plate64 is new Ricemath_Astro_Obs.Platescale (Long_Float);
   package Refr32 is new Ricemath_Astro_Obs.Refraction (Float);
   package Refr64 is new Ricemath_Astro_Obs.Refraction (Long_Float);

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding function Name (T : Case_Type) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Case_Type);

   Max_Cols : constant := 16;
   type Cells is array (1 .. Max_Cols) of Unbounded_String;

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

   --  A value or an error, with the float type removed.
   type Outcome (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Long_Float := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;

   generic
      type Real is digits <>;
      with package Plate is new Ricemath_Astro_Obs.Platescale (Real);
      with package Refr is new Ricemath_Astro_Obs.Refraction (Real);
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

      procedure Fail (Why : String) is
      begin
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line (File & ": " & Why);
      end Fail;

      function Arg (Name : String) return Real
      is (if Cell (Name) = "-" then 0.0 else Real (To_Long (Cell (Name))));

      function Run_Row return Outcome is
         Fn : constant String := Cell ("function");
         A1 : constant Real := Arg ("a1");
         A2 : constant Real := Arg ("a2");
         A3 : constant Real := Arg ("a3");
         use Plate;
      begin
         if Fn in "plate_scale" | "angular_size" | "size_from_angle"
                  | "focal_plane_angle" | "focal_plane_offset"
                  | "diffraction_limit"
         then
            declare
               R : constant Plate.Result :=
                 (if Fn = "plate_scale" then Plate_Scale (A1)
                  elsif Fn = "angular_size" then Angular_Size (A1, A2)
                  elsif Fn = "size_from_angle" then Size_From_Angle (A1, A2)
                  elsif Fn = "focal_plane_angle"
                  then Focal_Plane_Angle (A1, A2)
                  elsif Fn = "focal_plane_offset"
                  then Focal_Plane_Offset (A1, A2)
                  else Diffraction_Limit (A1, A2));
            begin
               return (if R.Ok then (True, Long_Float (R.Value))
                       else (False, R.Failure));
            end;
         end if;
         declare
            R : constant Refr.Result :=
              (if Fn = "refraction_from_apparent"
               then Refr.Refraction_From_Apparent (A1, A2)
               elsif Fn = "refraction_from_true"
               then Refr.Refraction_From_True (A1, A2)
               elsif Fn = "differential_refraction"
               then Refr.Differential_Refraction (A1, A2, A3)
               else Refr.Refraction_Tan_Series (A1, A2, A3));
         begin
            return (if R.Ok then (True, Long_Float (R.Value))
                    else (False, R.Failure));
         end;
      end Run_Row;

      procedure Check_Error (R : Outcome; Want : String) is
         Prefix : constant String := "InvalidInput:";
         Named  : constant Boolean :=
           Want'Length > Prefix'Length
           and then Want (Want'First .. Want'First + Prefix'Length - 1)
                    = Prefix;
      begin
         if R.Ok
           or else (Named
                    and then (R.Failure.Kind /= Invalid_Input
                              or else R.Failure.Name.all
                                      /= Want (Want'First + Prefix'Length
                                               .. Want'Last)))
           or else (not Named and then R.Failure.Kind /= No_Value)
         then
            Fail ("expected " & Want & ", got something else");
         end if;
      end Check_Error;

      procedure Check_Value (R : Outcome) is
         O     : constant Long_Float := To_Long (Cell ("o"));
         Bound : constant Long_Float :=
           To_Long (Cell ("k")) * (Eps * To_Long (Cell ("scale")));
      begin
         if not R.Ok then
            Fail ("unexpected error " & Message (R.Failure));
         elsif not (abs (R.Value - O) <= Bound) then
            Fail (Cell ("function") & ": got" & R.Value'Image);
         end if;
      end Check_Value;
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
         if Count = Fields and then Cell ("function") in
             "plate_scale" | "angular_size" | "size_from_angle"
             | "focal_plane_angle" | "focal_plane_offset"
             | "diffraction_limit" | "refraction_from_apparent"
             | "refraction_from_true" | "differential_refraction"
             | "refraction_tan_series"
         then
            Rows := Rows + 1;
            if Cell ("error") = "-" then
               Check_Value (Run_Row);
            else
               Check_Error (Run_Row, Cell ("error"));
            end if;
         end if;
      end loop;
      Ada.Text_IO.Close (Input);
      return Failures;
   end Replay;

   function Fixture (Name : String) return String
   is (if Ada.Directories.Exists ("../tests/fixtures/" & Name)
       then "../tests/fixtures/" & Name
       else "tests/fixtures/" & Name);

   function Replay_32 is new Replay (Float, Plate32, Refr32);
   function Replay_64 is new Replay (Long_Float, Plate64, Refr64);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R64, R32 : Natural;
      B64      : constant Natural := Replay_64 (Fixture ("values.tsv"), R64);
      B32      : constant Natural :=
        Replay_32 (Fixture ("values_f32.tsv"), R32);
   begin
      Assert (R64 >= 500 and then R32 >= 500, "missing fixture rows");
      Assert (B64 = 0, "failed f64 rows:" & B64'Image);
      Assert (B32 = 0, "failed f32 rows:" & B32'Image);
   end Test_Replay;

   --  Direct values and error order of the platescale functions.
   procedure Test_Platescale (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Plate64;
      P : constant Result := Plate_Scale (2.0);
      A : constant Result := Angular_Size (2.0, 1.0);
      S : constant Result := Size_From_Angle (1.5707963267948966, 1.0);
      Bad : constant Result := Angular_Size (-1.0, -1.0);
      Wide : constant Result := Diffraction_Limit (1.0, 1.0);
      Off : constant Result := Focal_Plane_Offset (1.5707963267948966, 1.0);
   begin
      Assert (P.Ok and then P.Value = 0.5, "plate scale is exact");
      Assert (A.Ok and then abs (A.Value - 1.5707963267948966) < 1.0e-15,
              "angular size of 2 at f 1");
      Assert (S.Ok and then abs (S.Value - 2.0) < 1.0e-14,
              "size from a right angle");
      Assert (not Bad.Ok and then Bad.Failure.Name.all = "size",
              "size is checked first");
      Assert (not Wide.Ok and then Wide.Failure.Kind = No_Value,
              "sine above 1 has no value");
      Assert (not Off.Ok and then Off.Failure.Name.all = "angle",
              "angle at pi/2 is invalid");
   end Test_Platescale;

   --  The shell functions have no fixture rows: check them directly.
   procedure Test_Shell (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Refr64;
      N      : constant Long_Float := 1.000293;
      Ratio  : constant Long_Float := 1000.0;
      Z      : constant Long_Float := 1.0;
      Apt    : constant Result :=
        Refraction_Shell_From_Apparent (Z, N, Ratio);
      Tru    : constant Result := Refraction_Shell_From_True (Z, N, Ratio);
      Zero_R : constant Result := Refraction_Shell_From_True (0.0, N, Ratio);
      Bad    : constant Result :=
        Refraction_Shell_From_True (Z, N, Long_Float'Last);
      Ray    : constant Result :=
        Refraction_Shell_From_Apparent (1.5707963267948966, 2.0, 1.0);
   begin
      Assert (Apt.Ok and then Apt.Value > 0.0 and then Apt.Value < 1.0e-3,
              "shell refraction is small and positive");
      Assert (Tru.Ok and then abs (Tru.Value - Apt.Value) < 1.0e-6,
              "from true is near from apparent");
      Assert (Zero_R.Ok and then Zero_R.Value = 0.0, "zero zenith");
      Assert (not Bad.Ok and then Bad.Failure.Name.all = "radius_ratio",
              "radius ratio limit");
      Assert (not Ray.Ok and then Ray.Failure.Kind = No_Value, "no ray");
   end Test_Shell;

   overriding function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Platescale and refraction");
   end Name;

   overriding procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "Replay f64 and f32 rows");
      Register_Routine (T, Test_Platescale'Access, "Platescale values");
      Register_Routine (T, Test_Shell'Access, "Shell refraction");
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
