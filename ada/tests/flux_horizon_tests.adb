with Ada.Directories;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Astro_Obs.Flux_Density;
with Ricemath_Astro_Obs.Horizon;
with Ricemath_Astro_Obs.Magnitude;
with Ricemath_Astro_Obs.Platescale;
with Ricemath_Astro_Obs.Refraction;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Flux_Horizon_Tests is
   use AUnit.Assertions;
   use Ricemath_Astro_Obs;
   use Ada.Strings.Unbounded;

   package Flux32 is new Ricemath_Astro_Obs.Flux_Density (Float);
   package Flux64 is new Ricemath_Astro_Obs.Flux_Density (Long_Float);
   package Hor32 is new Ricemath_Astro_Obs.Horizon (Float);
   package Hor64 is new Ricemath_Astro_Obs.Horizon (Long_Float);

   package Mag32 is new Ricemath_Astro_Obs.Magnitude (Float);
   package Mag64 is new Ricemath_Astro_Obs.Magnitude (Long_Float);
   package Plate32 is new Ricemath_Astro_Obs.Platescale (Float);
   package Plate64 is new Ricemath_Astro_Obs.Platescale (Long_Float);
   package Ref32 is new Ricemath_Astro_Obs.Refraction (Float);
   package Ref64 is new Ricemath_Astro_Obs.Refraction (Long_Float);
   function Bits is new Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   use type Interfaces.Unsigned_64;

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
      Value : Long_Float := 0.0;
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;

   Names : constant array (1 .. 35) of access constant String :=
     [new String'("ab_magnitude"), new String'("flux_density_from_ab"),
      new String'("st_magnitude"), new String'("flux_density_from_st"),
      new String'("flux_nu_from_lambda"), new String'("flux_lambda_from_nu"),
      new String'("zenith_distance"), new String'("parallactic_angle"),
      new String'("hour_angle_at_zenith_distance"),
      new String'("zenith_distance_rate"),
      new String'("parallactic_angle_rate"),
      new String'("magnitude_from_flux_ratio"), new String'("flux_ratio_from_magnitude"),
      new String'("magnitude_sum"), new String'("distance_modulus"),
      new String'("distance_from_modulus"), new String'("absolute_magnitude"),
      new String'("magnitude_per_pixel"), new String'("count_rate"),
      new String'("magnitude_total"), new String'("surface_brightness"),
      new String'("apparent_magnitude"), new String'("magnitude_error_from_snr"),
      new String'("plate_scale"),
      new String'("angular_size"),
      new String'("size_from_angle"),
      new String'("focal_plane_angle"),
      new String'("focal_plane_offset"),
      new String'("diffraction_limit"),
      new String'("refraction_from_apparent"),
      new String'("refraction_from_true"),
      new String'("differential_refraction"),
      new String'("refraction_tan_series"),
      new String'("refraction_shell_from_apparent"),
      new String'("refraction_shell_from_true")];

   type Count_Pair is record
      Rows   : Natural := 0;
      Errors : Natural := 0;
   end record;
   type Counts is array (Positive range <>) of Count_Pair;

   generic
      type Real is digits <>;
      with package Flux is new Ricemath_Astro_Obs.Flux_Density (Real);
      with package Hor is new Ricemath_Astro_Obs.Horizon (Real);
      with package Mag is new Ricemath_Astro_Obs.Magnitude (Real);
      with package Plate is new Ricemath_Astro_Obs.Platescale (Real);
      with package Ref is new Ricemath_Astro_Obs.Refraction (Real);
   function Replay
     (File : String; Tally : in out Counts) return Natural;

   function Replay
     (File : String; Tally : in out Counts) return Natural
   is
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

      function Flux_Out (R : Flux.Result) return Outcome
      is (if R.Ok then (True, Long_Float (R.Value))
          else (False, 0.0, R.Failure));

      function Hor_Out (R : Hor.Result) return Outcome
      is (if R.Ok then (True, Long_Float (R.Value))
          else (False, 0.0, R.Failure));

      function Magnitude_Row return Outcome is
         A : Mag.Real_Array (1 .. 8);
         N : Natural := 0;
         R : Mag.Result;
      begin
         for I in A'Range loop
            declare
               Key : constant String := "a" & Character'Val (Character'Pos ('0') + I);
            begin
               if Cell (Key) /= "-" then
                  N := N + 1;
                  A (N) := Arg (Key);
               end if;
            end;
         end loop;
         case Index is
            when 12 => R := Mag.Magnitude_From_Flux_Ratio (A (1));
            when 13 => R := Mag.Flux_Ratio_From_Magnitude (A (1));
            when 14 => R := Mag.Magnitude_Sum (A (1), A (2));
            when 15 => R := Mag.Distance_Modulus (A (1));
            when 16 => R := Mag.Distance_From_Modulus (A (1));
            when 17 => R := Mag.Absolute_Magnitude (A (1), A (2));
            when 18 => R := Mag.Magnitude_Per_Pixel (A (1), A (2));
            when 19 => R := Mag.Count_Rate (A (1), A (2));
            when 20 => R := Mag.Magnitude_Total (A (1 .. N));
            when 21 => R := Mag.Surface_Brightness (A (1), A (2));
            when 22 => R := Mag.Apparent_Magnitude (A (1), A (2));
            when others => R := Mag.Magnitude_Error_From_Snr (A (1));
         end case;
         return (if R.Ok then (True, Long_Float (R.Value)) else (False, 0.0, R.Failure));
      end Magnitude_Row;

      function Optics_Row return Outcome is
         A : constant Real := Arg ("a1");
         B : constant Real := (if Cell ("a2") = "-" then 0.0 else Arg ("a2"));
         C : constant Real := (if Cell ("a3") = "-" then 0.0 else Arg ("a3"));
         P : Plate.Result;
         R : Ref.Result;
      begin
         case Index is
            when 24 => P := Plate.Plate_Scale (A);
            when 25 => P := Plate.Angular_Size (A, B);
            when 26 => P := Plate.Size_From_Angle (A, B);
            when 27 => P := Plate.Focal_Plane_Angle (A, B);
            when 28 => P := Plate.Focal_Plane_Offset (A, B);
            when 29 => P := Plate.Diffraction_Limit (A, B);
            when 30 => R := Ref.Refraction_From_Apparent (A, B);
            when 31 => R := Ref.Refraction_From_True (A, B);
            when 32 => R := Ref.Differential_Refraction (A, B, C);
            when 33 => R := Ref.Refraction_Tan_Series (A, B, C);
            when 34 => R := Ref.Refraction_Shell_From_Apparent (A, B, C);
            when others => R := Ref.Refraction_Shell_From_True (A, B, C);
         end case;
         if Index <= 29 then
            return (if P.Ok then (True, Long_Float (P.Value)) else (False, 0.0, P.Failure));
         end if;
         return (if R.Ok then (True, Long_Float (R.Value)) else (False, 0.0, R.Failure));
      end Optics_Row;

      function Run_Row return Outcome is
         A1 : constant Real := (if Index <= 11 then Arg ("a1") else 0.0);
      begin
         case Index is
            when 1 => return Flux_Out (Flux.AB_Magnitude (A1));
            when 2 => return Flux_Out (Flux.Flux_Density_From_AB (A1));
            when 3 => return Flux_Out (Flux.ST_Magnitude (A1));
            when 4 => return Flux_Out (Flux.Flux_Density_From_ST (A1));
            when 5 =>
               return Flux_Out (Flux.Flux_Nu_From_Lambda (A1, Arg ("a2")));
            when 6 =>
               return Flux_Out (Flux.Flux_Lambda_From_Nu (A1, Arg ("a2")));
            when 7 =>
               return Hor_Out
                 (Hor.Zenith_Distance (A1, Arg ("a2"), Arg ("a3")));
            when 8 =>
               return Hor_Out
                 (Hor.Parallactic_Angle (A1, Arg ("a2"), Arg ("a3")));
            when 9 =>
               return Hor_Out
                 (Hor.Hour_Angle_At_Zenith_Distance
                    (A1, Arg ("a2"), Arg ("a3")));
            when 10 =>
               return Hor_Out
                 (Hor.Zenith_Distance_Rate (A1, Arg ("a2"), Arg ("a3")));
            when 11 =>
               return Hor_Out
                 (Hor.Parallactic_Angle_Rate (A1, Arg ("a2"), Arg ("a3")));
            when 12 .. 23 => return Magnitude_Row;
            when others => return Optics_Row;
         end case;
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
            Fail (Names (Index).all & ": expected " & Want
                  & ", got something else");
         end if;
      end Check_Error;

      procedure Check_Value (R : Outcome) is
         O     : constant Long_Float := To_Long (Cell ("o"));
         Bound : constant Long_Float :=
           To_Long (Cell ("k")) * (Eps * To_Long (Cell ("scale")));
      begin
         if not R.Ok then
            Fail (Names (Index).all & ": unexpected error "
                  & Message (R.Failure));
         elsif (To_Long (Cell ("scale")) = 0.0 and then Bits (R.Value) /= Bits (O))
           or else not (abs (R.Value - O) <= Bound) then
            Fail (Names (Index).all & ": route O: got" & R.Value'Image);
         elsif Cell ("x") /= "-"
           and then not (abs (R.Value - To_Long (Cell ("x")))
                         <= Bound + abs (To_Long (Cell ("x")) - O))
         then
            Fail (Names (Index).all & ": route X: got" & R.Value'Image);
         end if;
      end Check_Value;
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
   end Replay;

   function Fixture (Name : String) return String
   is (if Ada.Directories.Exists ("../tests/fixtures/" & Name)
       then "../tests/fixtures/" & Name
       else "tests/fixtures/" & Name);

   function Data (Name : String) return String
   is (if Ada.Directories.Exists ("../tests/data/" & Name)
       then "../tests/data/" & Name
       else "tests/data/" & Name);

   function Replay_32 is new Replay (Float, Flux32, Hor32, Mag32, Plate32, Ref32);
   function Replay_64 is new Replay (Long_Float, Flux64, Hor64, Mag64, Plate64, Ref64);

   --  The row counts of the Rust replay tests: (rows, error rows).
   function Main_Counts_Ok (T : Counts) return Boolean
   is (T (1) = (10, 4) and then T (2) = (10, 3) and then T (3) = (8, 4)
       and then T (4) = (8, 3) and then T (5) = (19, 7)
       and then T (6) = (23, 7) and then T (7) = (177, 9)
       and then T (8) = (157, 9) and then T (9) = (210, 142));

   function Rate_Counts_Ok (T : Counts) return Boolean
   is (T (10).Rows - T (10).Errors >= 29 and then T (10).Errors >= 16
       and then T (11).Rows - T (11).Errors >= 29
       and then T (11).Errors >= 16);

   generic
      type Real is digits <>;
      with package Mag is new Ricemath_Astro_Obs.Magnitude (Real);
   package Properties is
      procedure Run;
   end Properties;
   package body Properties is
      package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);
      use Mag;
      type Reals is array (Positive range <>) of Real;
      Eps : constant Real := Real'Epsilon;
      Zero : constant Real := Real'Value ("0.0");
      procedure Same (A, B : Real) is
      begin
         Assert (Bits (Long_Float (A)) = Bits (Long_Float (B)), "same bits");
      end Same;
      procedure Near (A, B, Bound : Real) is
      begin
         Assert (abs (A - B) <= Bound, "magnitude property");
      end Near;
      procedure Bad (R : Result; Name, Reason : String) is
      begin
         Assert (not R.Ok and then R.Failure.Kind = Invalid_Input
                 and then R.Failure.Name.all = Name and then R.Failure.Reason.all = Reason,
                 "input error text and order");
      end Bad;
      procedure Extensions is
      begin
         for M of Reals'[-300.0, -12.0, -5.0, -0.0, 0.0, 5.0, 12.0, 300.0] loop
            Same (Magnitude_Total ([M]).Value, M);
            for N of Reals'[M - 40.0, M, M + 40.0] loop
               Same (Magnitude_Total ([M, N]).Value, Magnitude_Sum (M, N).Value);
            end loop;
            for N of Reals'[1.0, 2.0, 4.0, 8.0] loop
               Near (Magnitude_Total (Real_Array'(1 .. Natural (N) => M)).Value,
                     M - 2.5 * Fns.Log (N, 10.0),
                     16.0 * Eps * (abs M + 2.5 * Fns.Log (N, 10.0)));
            end loop;
            for A of Reals'[0.01, 1.0, 4.0, 100.0] loop
               Near (Magnitude_Per_Pixel (Surface_Brightness (M, A).Value, A).Value, M,
                     8.0 * Eps * (abs M + abs (2.5 * Fns.Log (A, 10.0))));
               Near (Surface_Brightness (Magnitude_Per_Pixel (M, A).Value, A).Value, M,
                     8.0 * Eps * (abs M + abs (2.5 * Fns.Log (A, 10.0))));
            end loop;
            for D of Reals'[0.1, 1.0, 10.0, 1000.0] loop
               Near (Absolute_Magnitude (Apparent_Magnitude (M, D).Value, D).Value, M,
                     8.0 * Eps * (abs M + abs (Distance_Modulus (D).Value)));
               Near (Apparent_Magnitude (Absolute_Magnitude (M, D).Value, D).Value, M,
                     8.0 * Eps * (abs M + abs (Distance_Modulus (D).Value)));
            end loop;
         end loop;
      end Extensions;
      procedure Run is
         Finite : constant String := "must be finite";
      begin
         for X of Reals'[1.0e-6, 0.5, 2.0, 1.0e6] loop
            Near (Flux_Ratio_From_Magnitude (Magnitude_From_Flux_Ratio (X).Value).Value,
                  X, 16.0 * Eps * X);
         end loop;
         for D of Reals'[0.1, 1.0, 10.0, 1000.0] loop
            Near (Distance_From_Modulus (Distance_Modulus (D).Value).Value, D, 16.0 * Eps * D);
         end loop;
         for M of Reals'[-5.0, 0.0, 12.0] loop
            Near (Magnitude_Sum (M, M).Value, M - 2.5 * Fns.Log (2.0, 10.0),
                  8.0 * Eps * Real'Max (abs M, 1.0));
            Near (Absolute_Magnitude (M, 10.0).Value, M, 4.0 * Eps * Real'Max (abs M, 1.0));
            for N of Reals'[M - 1.0, M, M + 1.0] loop
               Same (Magnitude_Sum (M, N).Value, Magnitude_Sum (N, M).Value);
               Assert (Magnitude_Sum (M, N).Value < Real'Min (M, N), "sum is brighter");
            end loop;
         end loop;
         Extensions;
         Bad (Magnitude_From_Flux_Ratio (0.0), "ratio", "must be finite and greater than 0");
         Bad (Magnitude_Total ([]), "magnitudes", "must not be empty");
         for V of Reals'[Zero / Zero, 1.0 / Zero, -1.0 / Zero] loop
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
         Assert (Magnitude_Error_From_Snr (Real'Last).Value > 0.0, "large SNR");
         Assert (Flux_Ratio_From_Magnitude (-800.0).Failure.Kind = No_Value
                 and then Magnitude_Error_From_Snr (Real'Succ (0.0)).Failure.Kind = No_Value,
                 "overflow is an error value");
      end Run;
   end Properties;
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Props32 is new Properties (Float, Mag32);
      package Props64 is new Properties (Long_Float, Mag64);
      T64, T32 : Counts (Names'Range);
      B64      : constant Natural :=
        Replay_64 (Fixture ("values.tsv"), T64)
        + Replay_64 (Data ("horizonrate.tsv"), T64)
        + Replay_64 (Data ("magsum.tsv"), T64)
        + Replay_64 (Data ("shellrefraction.tsv"), T64);
      B32      : constant Natural :=
        Replay_32 (Fixture ("values_f32.tsv"), T32)
        + Replay_32 (Data ("horizonrate_f32.tsv"), T32)
        + Replay_32 (Data ("magsum_f32.tsv"), T32)
        + Replay_32 (Data ("shellrefraction_f32.tsv"), T32);
   begin
      Assert (T64 (12 .. 23) = Counts'[(14, 4), (16, 4), (17, 6), (13, 4), (13, 4),
              (13, 7), (12, 7), (13, 6), (11, 5), (14, 8), (14, 8), (11, 5)], "magnitude f64 counts");
      Assert (T32 (12 .. 23) = Counts'[(14, 5), (14, 5), (17, 6), (13, 4), (13, 5),
              (13, 7), (12, 7), (13, 7), (11, 5), (14, 8), (14, 8), (11, 5)], "magnitude f32 counts");
      Assert (Main_Counts_Ok (T64), "f64 row counts differ from Rust");
      Assert (Main_Counts_Ok (T32), "f32 row counts differ from Rust");
      Assert (Rate_Counts_Ok (T64), "f64 rate row counts");
      Assert (Rate_Counts_Ok (T32), "f32 rate row counts");
      Assert (T64 (24 .. 35) = Counts'[(8, 4), (22, 7), (21, 7), (17, 7), (21, 7), (20, 10), (72, 28), (76, 6), (159, 9), (155, 11), (46, 16), (45, 14)], "optics f64 counts");
      Assert (T32 (24 .. 35) = Counts'[(8, 4), (22, 7), (21, 7), (17, 7), (21, 7), (20, 10), (70, 28), (72, 6), (159, 9), (155, 11), (46, 17), (45, 15)], "optics f32 counts");
      Assert (B64 = 0, "failed f64 rows:" & B64'Image);
      Assert (B32 = 0, "failed f32 rows:" & B32'Image);
      Props32.Run;
      Props64.Run;
   end Test_Replay;

   --  Ports of pairs_are_inverse, ab_of_3630_78_is_near_zero,
   --  ten_times_the_flux_is_2_5_brighter and the sign and error tests.
   procedure Test_Flux (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Flux64;
      Eps : constant Long_Float := Long_Float'Epsilon;
      Ab_Fluxes : constant array (1 .. 3) of Long_Float :=
        [1.0e-6, 1.0, 3631.0];
      St_Fluxes : constant array (1 .. 2) of Long_Float := [1.0e-17, 3.6e-9];
      Lambdas   : constant array (1 .. 5) of Long_Float :=
        [1.0, 912.0, 5_500.0, 22_000.0, 1.0e8];
      Flat      : constant array (1 .. 6) of Long_Float :=
        [-2.0e-16, -0.5, 0.0, 1.0e-6, 1.0, 3631.0];
      Near_Zero : constant Result := AB_Magnitude (3630.78);
   begin
      for F of Ab_Fluxes loop
         declare
            M    : constant Result := AB_Magnitude (F);
            M10  : constant Result := AB_Magnitude (F * 10.0);
            Back : constant Result := Flux_Density_From_AB (M.Value);
         begin
            Assert (abs (Back.Value - F) <= 32.0 * Eps * F, "ab inverse");
            Assert (abs (M.Value - M10.Value - 2.5) <= 16.0 * Eps,
                    "ab ten times");
         end;
      end loop;
      for F of St_Fluxes loop
         declare
            M    : constant Result := ST_Magnitude (F);
            M10  : constant Result := ST_Magnitude (F * 10.0);
            Back : constant Result := Flux_Density_From_ST (M.Value);
         begin
            Assert (abs (Back.Value - F) <= 32.0 * Eps * F, "st inverse");
            Assert (abs (M.Value - M10.Value - 2.5) <= 16.0 * Eps,
                    "st ten times");
         end;
      end loop;
      for F of Flat loop
         for L of Lambdas loop
            declare
               Nu   : constant Result := Flux_Nu_From_Lambda (F, L);
               Back : constant Result := Flux_Lambda_From_Nu (Nu.Value, L);
            begin
               Assert (Nu.Ok and then Back.Ok
                       and then abs (Back.Value - F) <= 8.0 * Eps * abs F,
                       "conversion inverse");
            end;
         end loop;
      end loop;
      Assert (Near_Zero.Ok and then abs Near_Zero.Value <= 1.0e-5,
              "AB of 3630.78 Jy");
      Assert (Flux_Nu_From_Lambda (-2.0e-16, 5_500.0).Value < 0.0
              and then Flux_Lambda_From_Nu (-0.5, 5_500.0).Value < 0.0,
              "negative flux density keeps its sign");
   end Test_Flux;

   procedure Test_Flux_Errors
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use Flux64;
      A : constant Result := AB_Magnitude (0.0);
      W : constant Result := Flux_Nu_From_Lambda (1.0, -1.0);
      F : constant Result := Flux_Nu_From_Lambda (Zero / Zero, -1.0);
      M : constant Result := Flux_Density_From_ST (1.0 / Zero);
      O : constant Result := Flux_Density_From_AB (-1.0e300);
   begin
      Assert (not A.Ok and then A.Failure.Name.all = "flux_density",
              "flux_density name");
      Assert (not W.Ok and then W.Failure.Name.all = "wavelength",
              "wavelength name");
      Assert (not F.Ok and then F.Failure.Name.all = "flux_density",
              "flux_density is checked first");
      Assert (not M.Ok and then M.Failure.Name.all = "magnitude",
              "magnitude name");
      Assert (not O.Ok and then O.Failure.Kind = No_Value,
              "overflow is No_Value");
   end Test_Flux_Errors;

   --  Ports of inverse_hour_angle_returns_the_zenith_distance and
   --  unreachable_zenith_distance_and_a_bad_latitude.
   procedure Test_Horizon (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Hor64;
      Zeniths : constant array (1 .. 3) of Long_Float := [0.3, 0.9, 1.2];
      Never   : constant Result :=
        Hour_Angle_At_Zenith_Distance (0.1, -1.2, 0.6981);
      Z       : constant Result := Zenith_Distance (0.3, 0.5, 1.6);
      P       : constant Result := Parallactic_Angle (0.3, 0.5, 1.6);
      H       : constant Result :=
        Hour_Angle_At_Zenith_Distance (1.0, 0.5, 1.6);
   begin
      for Zenith of Zeniths loop
         declare
            Hour : constant Result :=
              Hour_Angle_At_Zenith_Distance (Zenith, 0.5, 0.6981);
            Back : constant Result := Zenith_Distance (Hour.Value, 0.5, 0.6981);
         begin
            Assert (Hour.Ok and then Back.Ok
                    and then abs (Back.Value - Zenith) <= 1.0e-12,
                    "inverse hour angle");
         end;
      end loop;
      Assert (not Never.Ok and then Never.Failure.Kind = No_Value,
              "unreachable zenith distance");
      Assert (not Z.Ok and then Z.Failure.Name.all = "latitude",
              "zenith_distance latitude");
      Assert (not P.Ok and then P.Failure.Name.all = "latitude",
              "parallactic_angle latitude");
      Assert (not H.Ok and then H.Failure.Name.all = "latitude",
              "hour angle latitude");
   end Test_Horizon;

   --  Port of meridian_and_symmetries and validation_order_and_extremes.
   procedure Test_Rates (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Hor64;
      Lats : constant array (1 .. 4) of Long_Float := [-1.0, 0.0, 0.7, 1.4];
      Decs : constant array (1 .. 3) of Long_Float := [-0.8, 0.2, 1.2];
      Hours : constant array (1 .. 4) of Long_Float := [1.0e-6, 0.2, 1.0, 2.8];
      Nan  : constant Long_Float := Zero / Zero;
      Inf  : constant Long_Float := 1.0 / Zero;
      E1   : constant Result := Zenith_Distance_Rate (Nan, Inf, Nan);
      E2   : constant Result := Parallactic_Angle_Rate (0.0, Nan, Inf);
      E3   : constant Result := Zenith_Distance_Rate (0.0, 0.0, Nan);
      N1   : constant Result := Zenith_Distance_Rate (0.0, 0.7, 0.7);
      N2   : constant Result :=
        Parallactic_Angle_Rate (0.0, 0.7, 0.7);
   begin
      for Lat of Lats loop
         for Dec of Decs loop
            Assert (Zenith_Distance_Rate (0.0, Dec, Lat).Value = 0.0,
                    "rate at the meridian");
            for H of Hours loop
               declare
                  Z  : constant Result := Zenith_Distance_Rate (H, Dec, Lat);
                  Q  : constant Result :=
                    Parallactic_Angle_Rate (H, Dec, Lat);
                  Zn : constant Result :=
                    Zenith_Distance_Rate (-H, Dec, Lat);
                  Qn : constant Result :=
                    Parallactic_Angle_Rate (-H, Dec, Lat);
               begin
                  Assert (Zn.Value = -Z.Value, "zenith rate is odd");
                  Assert (Qn.Value = Q.Value, "parallactic rate is even");
               end;
            end loop;
         end loop;
      end loop;
      Assert (not E1.Ok and then E1.Failure.Name.all = "hour_angle",
              "hour_angle first");
      Assert (not E2.Ok and then E2.Failure.Name.all = "declination",
              "declination second");
      Assert (not E3.Ok and then E3.Failure.Name.all = "latitude",
              "latitude third");
      Assert (not N1.Ok and then N1.Failure.Kind = No_Value
              and then not N2.Ok and then N2.Failure.Kind = No_Value,
              "no value at the zenith");
   end Test_Rates;

   overriding function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Flux density and horizon");
   end Name;

   overriding procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "Replay f64/f32 and magnitude properties");
      Register_Routine (T, Test_Flux'Access, "Flux density properties");
      Register_Routine (T, Test_Flux_Errors'Access, "Flux density errors");
      Register_Routine (T, Test_Horizon'Access, "Horizon inverse and errors");
      Register_Routine (T, Test_Rates'Access, "Horizon rates");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Item   : constant AUnit.Test_Cases.Test_Case_Access := new Case_Type;
   begin
      Result.Add_Test (Item);
      return Result;
   end Suite;
end Flux_Horizon_Tests;
