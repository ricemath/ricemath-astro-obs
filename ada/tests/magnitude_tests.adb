with Ada.Directories;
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

      function Run_Row return Outcome is
         Args : Mag.Real_Array (1 .. 8);
         N    : Natural := 0;
         R    : Mag.Result;
      begin
         for I in 1 .. 8 loop
            declare
               Key : constant String := "a" & Character'Val
                 (Character'Pos ('0') + I);
            begin
               if Cell (Key) /= "-" then
                  N := N + 1;
                  Args (N) := Arg (Key);
               end if;
            end;
         end loop;
         case Index is
            when 1 => R := Mag.Magnitude_From_Flux_Ratio (Args (1));
            when 2 => R := Mag.Flux_Ratio_From_Magnitude (Args (1));
            when 3 => R := Mag.Magnitude_Sum (Args (1), Args (2));
            when 4 => R := Mag.Distance_Modulus (Args (1));
            when 5 => R := Mag.Distance_From_Modulus (Args (1));
            when 6 => R := Mag.Absolute_Magnitude (Args (1), Args (2));
            when 7 => R := Mag.Magnitude_Per_Pixel (Args (1), Args (2));
            when 8 => R := Mag.Count_Rate (Args (1), Args (2));
            when 9 => R := Mag.Magnitude_Total (Args (1 .. N));
            when 10 => R := Mag.Surface_Brightness (Args (1), Args (2));
            when 11 => R := Mag.Apparent_Magnitude (Args (1), Args (2));
            when others => R := Mag.Magnitude_Error_From_Snr (Args (1));
         end case;
         return (if R.Ok then (True, Long_Float (R.Value))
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
         elsif not (abs (R.Value - O) <= Bound) then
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

   function Replay_32 is new Replay (Float, Mag32);
   function Replay_64 is new Replay (Long_Float, Mag64);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      T64, T32 : Counts;
      B64 : constant Natural := Replay_64 (Fixture ("values.tsv"), T64)
        + Replay_64 (Data ("magsum.tsv"), T64);
      B32 : constant Natural := Replay_32 (Fixture ("values_f32.tsv"), T32)
        + Replay_32 (Data ("magsum_f32.tsv"), T32);
      Want64 : constant Counts :=
        [(14, 4), (16, 4), (17, 6), (13, 4), (13, 4), (13, 7),
         (12, 7), (13, 6), (11, 5), (14, 8), (14, 8), (11, 5)];
      Want32 : constant Counts :=
        [(14, 5), (14, 5), (17, 6), (13, 4), (13, 5), (13, 7),
         (12, 7), (13, 7), (11, 5), (14, 8), (14, 8), (11, 5)];
   begin
      Assert (T64 = Want64 and then T32 = Want32, "Rust replay counts");
      Assert (B64 = 0 and then B32 = 0, "fixture values and error names");
   end Test_Replay;

   overriding function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Magnitude");
   end Name;

   overriding procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Replay'Access, "Given magnitude rows, replay both precisions");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Item : constant AUnit.Test_Cases.Test_Case_Access := new Case_Type;
   begin
      Result.Add_Test (Item);
      return Result;
   end Suite;
end Magnitude_Tests;
