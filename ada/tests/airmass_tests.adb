with Ada.Directories;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Astro_Obs.Airmass;

package body Airmass_Tests is
   use AUnit.Assertions;
   use Ricemath_Astro_Obs;
   use Ada.Strings.Unbounded;

   package F32 is new Ricemath_Astro_Obs.Airmass (Float);
   package F64 is new Ricemath_Astro_Obs.Airmass (Long_Float);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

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

   --  Fixture floats: "nan", "inf", "-inf" or a decimal number.
   --  Zero is a run-time value: the compiler must not fold the division.
   Zero : constant Long_Float := Long_Float'Value ("0.0");

   function To_Long (S : String) return Long_Float
   is (if S = "nan" then Zero / Zero
       elsif S = "inf" then 1.0 / Zero
       elsif S = "-inf" then -1.0 / Zero
       else Long_Float'Value (S));

   --  One replay instance for each float type; it counts failed rows.
   generic
      type Real is digits <>;
      with package Air is new Ricemath_Astro_Obs.Airmass (Real);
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

      function Run_Row return Air.Result is
         A1 : constant Real := Real (To_Long (Cell ("a1")));
      begin
         if Cell ("function") = "airmass_plane_parallel" then
            return Air.Airmass_Plane_Parallel (A1);
         end if;
         return
           Air.Airmass_Spherical (A1, Real (To_Long (Cell ("a2"))));
      end Run_Row;

      procedure Check_Error (R : Air.Result; Want : String) is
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

      procedure Check_Value (R : Air.Result) is
         O     : constant Long_Float := To_Long (Cell ("o"));
         Bound : constant Long_Float :=
           To_Long (Cell ("k")) * (Eps * To_Long (Cell ("scale")));
      begin
         if not R.Ok then
            Fail ("unexpected error " & Message (R.Failure));
         elsif not (abs (Long_Float (R.Value) - O) <= Bound) then
            Fail ("route O: got" & Long_Float (R.Value)'Image);
         elsif Cell ("x") /= "-"
           and then not (abs (Long_Float (R.Value) - To_Long (Cell ("x")))
                         <= Bound + abs (To_Long (Cell ("x")) - O))
         then
            Fail ("route X: got" & Long_Float (R.Value)'Image);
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
             "airmass_plane_parallel" | "airmass_spherical"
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

   --  The gate runs in ada/; a run from the repository root also works.
   function Fixture (Name : String) return String
   is (if Ada.Directories.Exists ("../tests/fixtures/" & Name)
       then "../tests/fixtures/" & Name
       else "tests/fixtures/" & Name);

   function Replay_32 is new Replay (Float, F32);
   function Replay_64 is new Replay (Long_Float, F64);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R64, R32 : Natural;
      B64      : constant Natural := Replay_64 (Fixture ("values.tsv"), R64);
      B32      : constant Natural :=
        Replay_32 (Fixture ("values_f32.tsv"), R32);
   begin
      Assert (R64 = 176 and then R32 = 176, "missing airmass fixture rows");
      Assert (B64 = 0, "failed f64 airmass rows:" & B64'Image);
      Assert (B32 = 0, "failed f32 airmass rows:" & B32'Image);
   end Test_Replay;

   --  Port of the Rust test zenith_gives_one.
   procedure Test_Zenith_Gives_One
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Radii : constant array (1 .. 5) of Long_Float :=
        [1.0e-3, 1.0, 758.0, 1.0e6, 1.0e300];
   begin
      Assert (F64.Airmass_Plane_Parallel (0.0).Value = 1.0, "f64 plane");
      Assert (F32.Airmass_Plane_Parallel (0.0).Value = 1.0, "f32 plane");
      for R of Radii loop
         Assert
           (F64.Airmass_Spherical (0.0, R).Ok
            and then abs (F64.Airmass_Spherical (0.0, R).Value - 1.0)
                     <= 2.0 * Long_Float'Model_Epsilon,
            "spherical at the zenith, r =" & R'Image);
      end loop;
   end Test_Zenith_Gives_One;

   --  Port of the Rust test horizon_and_the_branch_below_it.
   procedure Test_Horizon (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Half32 : constant Float := Float (1.5707963267948966);
      Half64 : constant Long_Float :=
        Long_Float'Value ("1.5707963267948966");
      X      : constant F32.Result := F32.Airmass_Spherical (Half32, 1.0e30);
      H      : constant F64.Result := F64.Airmass_Spherical (Half64, 4.0);
   begin
      Assert (Long_Float (Half32) > Half64, "f32 pi/2 is above pi/2");
      Assert
        (X.Ok and then X.Value > 8.7e22 and then X.Value < 8.8e22,
         "f32 branch below the horizon");
      Assert
        (H.Ok and then abs (H.Value - 3.0) < 1.0e-14, "horizon, r = 4");
   end Test_Horizon;

   --  Port of rising_and_below_the_plane_parallel_airmass.
   procedure Test_Rising (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Last_P, Last_S : Long_Float := 0.0;
      Angles : constant array (1 .. 3) of Long_Float := [0.3, 1.0, 1.5];
   begin
      for J in 0 .. 156 loop
         declare
            Z : constant Long_Float := Long_Float (J) * 0.01;
            P : constant Long_Float := F64.Airmass_Plane_Parallel (Z).Value;
            S : constant Long_Float := F64.Airmass_Spherical (Z, 758.0).Value;
         begin
            Assert (P >= Last_P and then S >= Last_S, "rising airmass");
            Assert
              (S <= P * (1.0 + 4.0 * Long_Float'Model_Epsilon),
               "spherical below plane parallel");
            Last_P := P;
            Last_S := S;
         end;
      end loop;
      for Z of Angles loop
         declare
            P : constant Long_Float := F64.Airmass_Plane_Parallel (Z).Value;
            S : constant Long_Float := F64.Airmass_Spherical (Z, 1.0e12).Value;
         begin
            Assert (abs (S - P) <= 1.0e-9 * P, "large radius limit");
         end;
      end loop;
   end Test_Rising;

   --  Port of horizon_and_f32_agrees.
   procedure Test_Precision (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Half_Pi : constant Long_Float := 1.5707963267948966;
      Radii : constant array (1 .. 4) of Long_Float := [1.0, 4.0, 758.0, 1.0e6];
      Angles : constant array (1 .. 5) of Float := [0.0, 0.2, 0.9, 1.4, 1.57];
      Ratios : constant array (1 .. 2) of Float := [10.0, 758.0];
   begin
      for R of Radii loop
         declare
            X : constant Long_Float :=
              F64.Airmass_Spherical (Half_Pi, R).Value;
            Want : constant Long_Float := Math.Sqrt (2.0 * R + 1.0);
         begin
            Assert
              (abs (X - Want)
               <= 1.0e-15 * R + 4.0 * Long_Float'Model_Epsilon * Want,
               "horizon chord");
         end;
      end loop;
      for Z of Angles loop
         for R of Ratios loop
            declare
               A : constant Long_Float :=
                 Long_Float (F32.Airmass_Spherical (Z, R).Value);
               B : constant Long_Float :=
                 F64.Airmass_Spherical (Long_Float (Z), Long_Float (R)).Value;
            begin
               Assert
                 (abs (A - B) <= 8.0 * Long_Float (Float'Model_Epsilon) * B,
                  "f32 agrees with f64");
            end;
         end loop;
      end loop;
   end Test_Precision;

   --  Error order and texts, as in the Rust checks.
   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E : constant F64.Result := F64.Airmass_Spherical (-0.1, -1.0);
      P : constant F64.Result := F64.Airmass_Plane_Parallel (2.0);
      Q : constant F64.Result := F64.Airmass_Spherical (0.0, Long_Float'Last);
   begin
      Assert
        (not E.Ok and then E.Failure.Kind = Invalid_Input
         and then E.Failure.Name.all = "zenith",
         "zenith is checked first");
      Assert
        (not P.Ok
         and then Message (P.Failure)
                  = "invalid input zenith: must be finite, at least 0 and"
                    & " less than pi/2",
         "plane parallel text");
      Assert
        (not Q.Ok
         and then Message (Q.Failure)
                  = "invalid input radius_ratio: must be at most a quarter"
                    & " of the largest value",
         "radius ratio text");
   end Test_Errors;

   --  Replay of tests/data/airmass_formulas.tsv with the tolerance of the
   --  Rust test matches_reference_table, and one invalid input each.
   procedure Test_Formulas (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Path  : constant String :=
        (if Ada.Directories.Exists ("../tests/data/airmass_formulas.tsv")
         then "../tests/data/airmass_formulas.tsv"
         else "tests/data/airmass_formulas.tsv");
      Input : Ada.Text_IO.File_Type;
      Rows  : Natural := 0;
      Pi    : constant Long_Float := 3.141592653589793;
      Bad   : constant array (1 .. 2) of Long_Float := [-0.1, 2.0];

      function Run (Name : String; Z : Long_Float) return F64.Result is
      begin
         if Name = "airmass_young_irvine" then
            return F64.Airmass_Young_Irvine (Z);
         elsif Name = "airmass_hardie" then
            return F64.Airmass_Hardie (Z);
         elsif Name = "airmass_rozenberg" then
            return F64.Airmass_Rozenberg (Z);
         elsif Name = "airmass_kasten_young" then
            return F64.Airmass_Kasten_Young (Z);
         elsif Name = "airmass_young" then
            return F64.Airmass_Young (Z);
         elsif Name = "airmass_pickering" then
            return F64.Airmass_Pickering (Z);
         end if;
         raise Program_Error with "unknown formula " & Name;
      end Run;
   begin
      Ada.Text_IO.Open (Input, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (Input) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (Input);
            Row  : Cells;
            N    : Natural;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Split (Line, Row, N);
               Assert (N = 3, "three columns");
               declare
                  Name : constant String := To_String (Row (1));
                  Zd   : constant Long_Float :=
                    Long_Float'Value (To_String (Row (2)));
                  Want : constant Long_Float :=
                    Long_Float'Value (To_String (Row (3)));
                  Got  : constant F64.Result := Run (Name, Zd * Pi / 180.0);
               begin
                  Assert (Got.Ok, Name & " fails in its range");
                  Assert
                    (abs (Got.Value - Want)
                     <= 1.0e-12 * Long_Float'Max (abs Want, 1.0),
                     Name & " at" & Zd'Image & " degrees");
                  Rows := Rows + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (Input);
      Assert (Rows = 111, "reference rows:" & Rows'Image);
      for Z of Bad loop
         Assert
           (not F64.Airmass_Young_Irvine (Z).Ok
            and then not F64.Airmass_Hardie (Z).Ok
            and then not F64.Airmass_Rozenberg (Z).Ok
            and then not F64.Airmass_Kasten_Young (Z).Ok
            and then not F64.Airmass_Young (Z).Ok
            and then not F64.Airmass_Pickering (Z).Ok,
            "out of range zenith is refused");
      end loop;
      declare
         E : constant F64.Result := F64.Airmass_Young (-1.0);
      begin
         Assert
           (not E.Ok and then E.Failure.Kind = Invalid_Input
            and then E.Failure.Name.all = "zenith",
            "zenith error");
      end;
   end Test_Formulas;

   overriding function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Airmass");
   end Name;

   overriding procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "Replay f64 and f32 rows");
      Register_Routine
        (T, Test_Zenith_Gives_One'Access, "Rust test zenith_gives_one");
      Register_Routine
        (T, Test_Horizon'Access, "Rust test horizon_and_the_branch");
      Register_Routine (T, Test_Errors'Access, "Error order and texts");
      Register_Routine
        (T, Test_Formulas'Access, "Six interpolative formulas");
      Register_Routine (T, Test_Rising'Access, "Rust test rising airmass");
      Register_Routine (T, Test_Precision'Access, "Rust test horizon and f32");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Item   : constant AUnit.Test_Cases.Test_Case_Access := new Case_Type;
   begin
      Result.Add_Test (Item);
      return Result;
   end Suite;
end Airmass_Tests;
