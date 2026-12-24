with Ada.Directories;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Astro_Obs.Chapman;
with Ricemath_Astro_Obs.Extinction;

package body Chapman_Extinction_Tests is
   use AUnit.Assertions;
   use Ricemath_Astro_Obs;
   use Ada.Strings.Unbounded;

   package Chap32 is new Ricemath_Astro_Obs.Chapman (Float);
   package Chap64 is new Ricemath_Astro_Obs.Chapman (Long_Float);
   package Ext32 is new Ricemath_Astro_Obs.Extinction (Float);
   package Ext64 is new Ricemath_Astro_Obs.Extinction (Long_Float);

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
      with package Chap is new Ricemath_Astro_Obs.Chapman (Real);
      with package Ext is new Ricemath_Astro_Obs.Extinction (Real);
   function Replay (File : String; Rows : out Natural) return Natural;

   function Replay (File : String; Rows : out Natural) return Natural is
      Eps      : constant Long_Float := Long_Float (Real'Model_Epsilon);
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

      function Run_Row return Outcome is
         A1 : constant Real := Real (To_Long (Cell ("a1")));
         Fn : constant String := Cell ("function");
      begin
         if Fn = "airmass_exponential" then
            declare
               R : constant Chap.Result :=
                 Chap.Airmass_Exponential
                   (A1, Real (To_Long (Cell ("a2"))));
            begin
               return (if R.Ok then (True, Long_Float (R.Value))
                       else (False, R.Failure));
            end;
         elsif Fn = "extinction_from_optical_depth" then
            declare
               R : constant Ext.Result :=
                 Ext.Extinction_From_Optical_Depth (A1);
            begin
               return (if R.Ok then (True, Long_Float (R.Value))
                       else (False, R.Failure));
            end;
         end if;
         declare
            R : constant Ext.Result := Ext.Optical_Depth_From_Extinction (A1);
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
            Fail ("route O: got" & R.Value'Image);
         elsif Cell ("x") /= "-"
           and then not (abs (R.Value - To_Long (Cell ("x")))
                         <= Bound + abs (To_Long (Cell ("x")) - O))
         then
            Fail ("route X: got" & R.Value'Image);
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
             "airmass_exponential" | "extinction_from_optical_depth"
             | "optical_depth_from_extinction"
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

   function Replay_32 is new Replay (Float, Chap32, Ext32);
   function Replay_64 is new Replay (Long_Float, Chap64, Ext64);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R64, R32 : Natural;
      B64      : constant Natural := Replay_64 (Fixture ("values.tsv"), R64);
      B32      : constant Natural :=
        Replay_32 (Fixture ("values_f32.tsv"), R32);
   begin
      Assert (R64 >= 66 and then R32 >= 66, "missing fixture rows");
      Assert (B64 = 0, "failed f64 rows:" & B64'Image);
      Assert (B32 = 0, "failed f32 rows:" & B32'Image);
   end Test_Replay;

   --  Port of vertical_ray_quadrature_has_unit_integral, by the public
   --  function: the zenith gives exactly 1 and a tiny angle is near 1.
   procedure Test_Chapman (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Z : constant Chap64.Result := Chap64.Airmass_Exponential (0.0, 758.0);
      N : constant Chap64.Result := Chap64.Airmass_Exponential (1.0e-9, 1.0);
      F : constant Chap32.Result := Chap32.Airmass_Exponential (0.0, 758.0);
      E : constant Chap64.Result := Chap64.Airmass_Exponential (-0.1, -1.0);
      Q : constant Chap64.Result :=
        Chap64.Airmass_Exponential (0.0, Long_Float'Last);
   begin
      Assert (Z.Ok and then Z.Value = 1.0, "zenith is exactly 1");
      Assert (F.Ok and then F.Value = 1.0, "f32 zenith is exactly 1");
      Assert
        (N.Ok and then abs (N.Value - 1.0) <= 1.0e-6, "tiny angle near 1");
      Assert
        (not E.Ok and then E.Failure.Name.all = "zenith",
         "zenith is checked first");
      Assert
        (not Q.Ok
         and then Message (Q.Failure)
                  = "invalid input radius_ratio: must be at most a quarter"
                    & " of the largest value",
         "radius ratio text");
   end Test_Chapman;

   function Near (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 8.0 * Long_Float'Model_Epsilon * abs B);

   --  Direct values of the other extinction functions.
   procedure Test_Extinction (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ext64;
      O : constant Result := Observed_Magnitude (10.0, 0.25, 2.0);
      X : constant Result := Extra_Atmospheric_Magnitude (10.0, 0.25, 2.0);
      Tr : constant Result := Transmission (0.5, 2.0);
      Pw : constant Result := Optical_Depth_Power_Law (0.2, 400.0, 500.0, 1.0);
      An : constant Result := Angstrom_Exponent (0.2, 500.0, 0.1, 1000.0);
      Ry : constant Result :=
        Rayleigh_Optical_Depth (0.1, 400.0, 800.0, 500.0, 1000.0);
      Bad_Tau : constant Result := Transmission (-1.0, 1.0);
   begin
      Assert (O.Ok and then O.Value = 10.5, "observed magnitude");
      Assert (X.Ok and then X.Value = 9.5, "extra-atmospheric magnitude");
      Assert (Tr.Ok and then Near (Tr.Value, 0.36787944117144233),
              "transmission");
      Assert (Pw.Ok and then Near (Pw.Value, 0.25), "power law");
      Assert (An.Ok and then Near (An.Value, 1.0), "angstrom exponent");
      Assert (Ry.Ok and then Near (Ry.Value, 0.1 * 0.5 * 16.0),
              "rayleigh scaling");
      Assert (not Bad_Tau.Ok and then Bad_Tau.Failure.Name.all
                                      = "optical_depth", "bad tau name");
   end Test_Extinction;

   procedure Test_Langley (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ext64;
      X : constant Real_Array := [1.0, 2.0, 3.0, 4.0];
      Y : constant Real_Array := [10.5, 11.0, 11.5, 12.0];
      F : constant Fit_Result := Langley_Fit (X, Y);
      Same : constant Fit_Result := Langley_Fit ([2.0, 2.0], [1.0, 2.0]);
      Len  : constant Fit_Result := Langley_Fit ([1.0, 2.0], [1.0]);
      One  : constant Fit_Result := Langley_Fit ([1.0], [1.0]);
      Nan  : constant Fit_Result := Langley_Fit ([1.0, Zero / Zero], [1.0, 2.0]);
   begin
      Assert (F.Ok and then Near (F.Fit.Slope, 0.5)
              and then Near (F.Fit.Intercept, 10.0), "line fit");
      Assert (not Same.Ok and then Same.Failure.Kind = No_Value,
              "no variance");
      Assert (not Len.Ok and then Len.Failure.Name.all = "magnitude",
              "length check first");
      Assert (not One.Ok and then One.Failure.Name.all = "airmass",
              "two points");
      Assert (not Nan.Ok and then Nan.Failure.Name.all = "airmass",
              "finite airmass");
   end Test_Langley;

   overriding function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Chapman and extinction");
   end Name;

   overriding procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "Replay f64 and f32 rows");
      Register_Routine (T, Test_Chapman'Access, "Chapman zenith and errors");
      Register_Routine (T, Test_Extinction'Access, "Extinction values");
      Register_Routine (T, Test_Langley'Access, "Langley fit and errors");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Item   : constant AUnit.Test_Cases.Test_Case_Access := new Case_Type;
   begin
      Result.Add_Test (Item);
      return Result;
   end Suite;
end Chapman_Extinction_Tests;
