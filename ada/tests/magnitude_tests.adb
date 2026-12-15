with Ada.Directories;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Unchecked_Conversion;
with Interfaces;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Astro_Obs.Magnitude;

package body Magnitude_Tests is
   use AUnit.Assertions;
   use Ricemath_Astro_Obs;
   use Ada.Strings.Unbounded;

   package Mag32 is new Ricemath_Astro_Obs.Magnitude (Float);
   package Mag64 is new Ricemath_Astro_Obs.Magnitude (Long_Float);

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Case_Type);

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
   is (if S = "nan"
       then Zero / Zero
       elsif S = "inf"
       then 1.0 / Zero
       elsif S = "-inf"
       then -1.0 / Zero
       else Long_Float'Value (S));

   --  A value or an error, with the float type removed.
   type Outcome (Ok : Boolean := True) is record
      Value : Long_Float := 0.0;
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;

   Names : constant array (1 .. 12) of access constant String :=
     [new String'("magnitude_from_flux_ratio"),
      new String'("flux_ratio_from_magnitude"),
      new String'("magnitude_sum"),
      new String'("distance_modulus"),
      new String'("distance_from_modulus"),
      new String'("absolute_magnitude"),
      new String'("magnitude_per_pixel"),
      new String'("count_rate"),
      new String'("magnitude_total"),
      new String'("surface_brightness"),
      new String'("apparent_magnitude"),
      new String'("magnitude_error_from_snr")];

   type Count_Pair is record
      Rows   : Natural := 0;
      Errors : Natural := 0;
   end record;
   type Counts is array (Names'Range) of Count_Pair;

   generic
      type Real is digits <>;
      with package Mag is new Ricemath_Astro_Obs.Magnitude (Real);
      File : String;
      Tally : in out Counts;
   package Replay is
      function Run return Natural;
   end Replay;

   package body Replay is
      Eps      : constant Long_Float := Long_Float (Real'Epsilon);
      Input    : Ada.Text_IO.File_Type;
      Row      : Cells;
      Header   : Cells;
      Count    : Natural;
      Fields   : Natural;
      Failures : Natural := 0;
      Index    : Natural;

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
      is (Real (To_Long (Cell (Name))));

      procedure Fail (Why : String) is
      begin
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line (File & ": " & Why);
      end Fail;

      function Run_Row return Outcome is
         Args : Mag.Real_Array (1 .. 8);
         N    : Natural := 0;
         R    : Mag.Result;
      begin
         for I in 1 .. 8 loop
            declare
               Key : constant String :=
                 "a" & Character'Val (Character'Pos ('0') + I);
            begin
               if Cell (Key) /= "-" then
                  N := N + 1;
                  Args (N) := Arg (Key);
               end if;
            end;
         end loop;
         case Index is
            when 1      =>
               R := Mag.Magnitude_From_Flux_Ratio (Args (1));

            when 2      =>
               R := Mag.Flux_Ratio_From_Magnitude (Args (1));

            when 3      =>
               R := Mag.Magnitude_Sum (Args (1), Args (2));

            when 4      =>
               R := Mag.Distance_Modulus (Args (1));

            when 5      =>
               R := Mag.Distance_From_Modulus (Args (1));

            when 6      =>
               R := Mag.Absolute_Magnitude (Args (1), Args (2));

            when 7      =>
               R := Mag.Magnitude_Per_Pixel (Args (1), Args (2));

            when 8      =>
               R := Mag.Count_Rate (Args (1), Args (2));

            when 9      =>
               R := Mag.Magnitude_Total (Args (1 .. N));

            when 10     =>
               R := Mag.Surface_Brightness (Args (1), Args (2));

            when 11     =>
               R := Mag.Apparent_Magnitude (Args (1), Args (2));

            when others =>
               R := Mag.Magnitude_Error_From_Snr (Args (1));
         end case;
         return
           (if R.Ok
            then (True, Long_Float (R.Value))
            else (False, 0.0, R.Failure));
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
                                      /= Want
                                           (Want'First
                                            + Prefix'Length
                                            .. Want'Last)))
           or else (not Named and then R.Failure.Kind /= No_Value)
         then
            Fail
              (Names (Index).all
               & ": expected "
               & Want
               & ", got something else");
         end if;
      end Check_Error;

      procedure Check_Value (R : Outcome) is
         O     : constant Long_Float := To_Long (Cell ("o"));
         Bound : constant Long_Float :=
           To_Long (Cell ("k")) * (Eps * To_Long (Cell ("scale")));
      begin
         if not R.Ok then
            Fail
              (Names (Index).all
               & ": unexpected error "
               & Message (R.Failure));
         elsif not (abs (R.Value - O) <= Bound) then
            Fail (Names (Index).all & ": route O: got" & R.Value'Image);
         elsif Cell ("x") /= "-"
           and then not (abs (R.Value - To_Long (Cell ("x")))
                         <= Bound + abs (To_Long (Cell ("x")) - O))
         then
            Fail (Names (Index).all & ": route X: got" & R.Value'Image);
         end if;
      end Check_Value;
      function Run return Natural is
      begin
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
            Index := 0;
            if Count = Fields then
               for I in Names'Range loop
                  if Cell ("function") = Names (I).all then
                     Index := I;
                  end if;
               end loop;
            end if;
            if Index /= 0 then
               Tally (Index).Rows := Tally (Index).Rows + 1;
               if Cell ("error") = "-" then
                  Check_Value (Run_Row);
               else
                  Tally (Index).Errors := Tally (Index).Errors + 1;
                  Check_Error (Run_Row, Cell ("error"));
               end if;
            end if;
         end loop;
         Ada.Text_IO.Close (Input);
         return Failures;
      end Run;
   end Replay;

   function Fixture (Name : String) return String
   is (if Ada.Directories.Exists ("../tests/fixtures/" & Name)
       then "../tests/fixtures/" & Name
       else "tests/fixtures/" & Name);

   function Data (Name : String) return String
   is (if Ada.Directories.Exists ("../tests/data/" & Name)
       then "../tests/data/" & Name
       else "tests/data/" & Name);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      T64, T32 : Counts;
      package Main64 is new
        Replay (Long_Float, Mag64, Fixture ("values.tsv"), T64);
      package Ext64 is new
        Replay (Long_Float, Mag64, Data ("magsum.tsv"), T64);
      package Main32 is new
        Replay (Float, Mag32, Fixture ("values_f32.tsv"), T32);
      package Ext32 is new Replay (Float, Mag32, Data ("magsum_f32.tsv"), T32);
      B64      : constant Natural := Main64.Run + Ext64.Run;
      B32      : constant Natural := Main32.Run + Ext32.Run;
      Want64   : constant Counts :=
        [(14, 4),
         (16, 4),
         (17, 6),
         (13, 4),
         (13, 4),
         (13, 7),
         (12, 7),
         (13, 6),
         (11, 5),
         (14, 8),
         (14, 8),
         (11, 5)];
      Want32   : constant Counts :=
        [(14, 5),
         (14, 5),
         (17, 6),
         (13, 4),
         (13, 5),
         (13, 7),
         (12, 7),
         (13, 7),
         (11, 5),
         (14, 8),
         (14, 8),
         (11, 5)];
   begin
      Assert (T64 = Want64 and then T32 = Want32, "Rust replay counts");
      Assert (B64 = 0 and then B32 = 0, "fixture values and error names");
   end Test_Replay;

   generic
      type Real is digits <>;
      with package Mag is new Ricemath_Astro_Obs.Magnitude (Real);
   package Properties is
      procedure Run;
   end Properties;

   package body Properties is
      use Mag;
      package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);
      Eps : constant Real := Real'Epsilon;
      type Reals is array (Positive range <>) of Real;
      type Results is array (Positive range <>) of Result;
      function Bits is new
        Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
      use type Interfaces.Unsigned_64;

      procedure Same (A, B : Real) is
      begin
         Assert (Bits (Long_Float (A)) = Bits (Long_Float (B)), "same bits");
      end Same;

      procedure Pairs is
         Ratios    : constant Reals := [1.0e-6, 0.5, 2.0, 1.0e6];
         Distances : constant Reals := [0.1, 1.0, 10.0, 1000.0];
         Mags      : constant Reals := [-5.0, 0.0, 12.0];
      begin
         for X of Ratios loop
            Assert
              (abs (Flux_Ratio_From_Magnitude
                      (Magnitude_From_Flux_Ratio (X).Value)
                      .Value
                    - X)
               <= 16.0 * Eps * X,
               "flux ratio inverse");
         end loop;
         for D of Distances loop
            Assert
              (abs (Distance_From_Modulus (Distance_Modulus (D).Value).Value
                    - D)
               <= 16.0 * Eps * D,
               "distance inverse");
         end loop;
         for M of Mags loop
            Assert
              (abs (Magnitude_Sum (M, M).Value
                    - (M - 2.5 * Fns.Log (2.0, 10.0)))
               <= 8.0 * Eps * Real'Max (abs M, 1.0),
               "equal sources");
            Assert
              (abs (Absolute_Magnitude (M, 10.0).Value - M)
               <= 4.0 * Eps * Real'Max (abs M, 1.0),
               "ten parsecs");
            for N of Reals'[M - 1.0, M, M + 1.0] loop
               Same (Magnitude_Sum (M, N).Value, Magnitude_Sum (N, M).Value);
               Assert
                 (Magnitude_Sum (M, N).Value < Real'Min (M, N),
                  "combined source is brighter");
            end loop;
         end loop;
      end Pairs;

      procedure Extensions is
         Mags      : constant Reals :=
           [-300.0, -12.0, -5.0, -0.0, 0.0, 5.0, 12.0, 300.0];
         Areas     : constant Reals := [0.01, 1.0, 4.0, 100.0];
         Distances : constant Reals := [0.1, 1.0, 10.0, 1000.0];
         Sizes     : constant array (1 .. 4) of Positive := [1, 2, 4, 8];
      begin
         for M of Mags loop
            Same (Magnitude_Total ([M]).Value, M);
            for N of Reals'[M - 40.0, M, M + 40.0] loop
               Same
                 (Magnitude_Total ([M, N]).Value, Magnitude_Sum (M, N).Value);
            end loop;
            for N of Sizes loop
               declare
                  Term : constant Real := 2.5 * Fns.Log (Real (N), 10.0);
               begin
                  Assert
                    (abs (Magnitude_Total (Real_Array'(1 .. N => M)).Value
                          - (M - Term))
                     <= 16.0 * Eps * (abs M + Term),
                     "N equal sources");
               end;
            end loop;
            for A of Areas loop
               declare
                  Bound : constant Real :=
                    8.0 * Eps * (abs M + abs (2.5 * Fns.Log (A, 10.0)));
               begin
                  Assert
                    (abs (Magnitude_Per_Pixel
                            (Surface_Brightness (M, A).Value, A)
                            .Value
                          - M)
                     <= Bound,
                     "surface inverse");
                  Assert
                    (abs (Surface_Brightness
                            (Magnitude_Per_Pixel (M, A).Value, A)
                            .Value
                          - M)
                     <= Bound,
                     "pixel inverse");
               end;
            end loop;
            for D of Distances loop
               declare
                  Bound : constant Real :=
                    8.0 * Eps * (abs M + abs (Distance_Modulus (D).Value));
               begin
                  Assert
                    (abs (Absolute_Magnitude
                            (Apparent_Magnitude (M, D).Value, D)
                            .Value
                          - M)
                     <= Bound,
                     "apparent inverse");
                  Assert
                    (abs (Apparent_Magnitude
                            (Absolute_Magnitude (M, D).Value, D)
                            .Value
                          - M)
                     <= Bound,
                     "absolute inverse");
               end;
            end loop;
         end loop;
      end Extensions;

      procedure Bad (R : Result; Name, Reason : String) is
      begin
         Assert
           (not R.Ok
            and then R.Failure.Kind = Invalid_Input
            and then R.Failure.Name.all = Name
            and then R.Failure.Reason.all = Reason,
            "input error text");
      end Bad;

      procedure Errors is
         Finite   : constant String := "must be finite";
         Positive : constant String := "must be finite and greater than 0";
         Tiny     : constant Real := Real'Succ (0.0);
      begin
         Bad (Magnitude_From_Flux_Ratio (0.0), "ratio", Positive);
         Bad (Magnitude_Total ([]), "magnitudes", "must not be empty");
         for V of
           Reals'
             [Real (To_Long ("nan")),
              Real (To_Long ("inf")),
              Real (To_Long ("-inf"))]
         loop
            Bad (Absolute_Magnitude (V, -1.0), "magnitude", Finite);
            Bad (Magnitude_Sum (V, V), "magnitude_1", Finite);
            Bad (Magnitude_Per_Pixel (V, -1.0), "surface_brightness", Finite);
            Bad (Count_Rate (V, V), "magnitude", Finite);
            Bad (Magnitude_Total ([0.0, V]), "magnitudes", Finite);
            Bad (Surface_Brightness (V, 0.0), "magnitude", Finite);
            Bad (Apparent_Magnitude (V, 0.0), "absolute", Finite);
         end loop;
         Same (Magnitude_Total ([-Real'Last, Real'Last]).Value, -Real'Last);
         Same (Magnitude_Total ([Real'Last, -Real'Last]).Value, -Real'Last);
         Assert
           (Magnitude_Error_From_Snr (Real'Last).Value > 0.0,
            "large SNR retains a positive error");
         for R of
           Results'
             [Flux_Ratio_From_Magnitude (-800.0),
              Magnitude_Error_From_Snr (Tiny)]
         loop
            Assert
              (not R.Ok
               and then R.Failure.Kind = No_Value
               and then Message (R.Failure)
                        = "no value: the result is not a finite value of the type",
               "overflow is an error value");
         end loop;
      end Errors;

      procedure Run is
      begin
         Pairs;
         Extensions;
         Errors;
      end Run;
   end Properties;

   package Props32 is new Properties (Float, Mag32);
   package Props64 is new Properties (Long_Float, Mag64);

   procedure Test_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Props32.Run;
      Props64.Run;
   end Test_Properties;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Magnitude");
   end Name;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T,
         Test_Replay'Access,
         "Given magnitude rows, replay both precisions");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Properties'Access, "Rust magnitude properties and extremes");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Item   : constant AUnit.Test_Cases.Test_Case_Access := new Case_Type;
   begin
      Result.Add_Test (Item);
      return Result;
   end Suite;
end Magnitude_Tests;
