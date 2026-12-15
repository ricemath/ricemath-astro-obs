with AUnit.Assertions;
with AUnit.Test_Cases;
with Ada.Strings.Unbounded;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Astro_Obs;
with Interfaces;
with Ada.Unchecked_Conversion;

package body Reader_Tests is
   use AUnit.Assertions;

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Case_Type) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Case_Type);

   --  The data rows of the Go reader: the lines of the file without the
   --  comment lines and without the column line.
   Rows_F64 : constant := 1821;
   Rows_F32 : constant := 1812;

   function Count (File : String) return Natural is
      R : constant Fixture_Reader.Read_Result :=
        Fixture_Reader.Read ("../tests/fixtures/" & File);
   begin
      return (if R.Ok then Natural (R.Data.Rows.Length) else 0);
   end Count;

   procedure Test_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Count ("values.tsv") = Rows_F64, "values.tsv rows");
      Assert (Count ("values_f32.tsv") = Rows_F32, "values_f32.tsv rows");
   end Test_Counts;

   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      P1 : constant Parsed := Number ("1e-08");
      P2 : constant Parsed := Number ("nan");
      P3 : constant Parsed := Number ("inf");
      P4 : constant Parsed := Number ("-inf");
   begin
      Assert (P1.Ok and then P1.Value = 1.0E-8, "num");
      Assert (P2.Ok and then P2.Value /= P2.Value, "nan");
      Assert (P3.Ok and then P3.Value > Long_Float'Last, "inf");
      Assert (P4.Ok and then P4.Value < -Long_Float'Last, "-inf");
      Assert (not Number ("").Ok, "empty field");
      Assert (not Number ("x1").Ok, "bad field");
   end Test_Numbers;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Fixture_Reader.Read_Result :=
        Fixture_Reader.Read ("tests/data/bad_rows.tsv");
   begin
      Assert (not R.Ok, "bad row is an error");
      Assert (R.Line = 3, "the error names line 3");
      Assert (Ada.Strings.Fixed.Index
                (Ada.Strings.Unbounded.To_String (R.Message), "line 3") > 0,
              "the diagnostic contains the line number");
   end Test_Bad_Row;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      function From_Bits is new Ada.Unchecked_Conversion
        (Interfaces.Unsigned_64, Long_Float);
      Tiny : constant Long_Float := From_Bits (1);
   begin
      --  Given an underflowed unit, when replay runs, then its bound is zero.
      Assert (not Within (Tiny, 0.0, 1.0E-16, From_Bits (16#0007_30D6_7819_E8D2#), 4.0),
              "multiply epsilon by scale before k, as Rust does");
      Assert (Within (1.0, 1.0, 0.0, 1.0, 1.0), "exact zero bound");
      Assert (not Within (1.0, 0.0, 0.0, 1.0, 1.0), "wrong zero bound");
      Assert (not Within (Number ("nan").Value, 0.0, 1.0, 1.0, 1.0),
              "NaN result fails replay");
   end Test_Replay;

   procedure Test_Check (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ada.Strings.Unbounded;
      use Ricemath_Astro_Obs;
      package Replay_64 is new Fixture_Replay (Long_Float);
      R : constant Fixture_Reader.Read_Result :=
        Fixture_Reader.Read ("../tests/fixtures/values.tsv");
      Errors : Replay_64.Report;
      Good, Bad : Replay_64.Report;
      Error_Col : constant Natural := Fixture_Reader.Column (R.Data, "error");
      Fn_Col : constant Natural := Fixture_Reader.Column (R.Data, "function");
      Arg_Col : constant Natural := Fixture_Reader.Column (R.Data, "a1");
      Got : Replay_64.Outcome;
   begin
      for Row of R.Data.Rows loop
         declare
            Expected : constant String := To_String (Row (Error_Col));
         begin
            if Expected = "NoValue" then
               Got.Fault := (Kind => No_Value, No_Value_Reason => null);
               Replay_64.Check (Row, R.Data, Got, Errors);
            elsif Expected'Length > 13
              and then Expected (1 .. 13) = "InvalidInput:"
            then
               Got.Fault :=
                 (Kind => Invalid_Input, Reason => null,
                  Name => new String'(Expected (14 .. Expected'Last)));
               Replay_64.Check (Row, R.Data, Got, Errors);
            elsif To_String (Row (Fn_Col)) = "airmass_plane_parallel"
              and then Fixture_Reader.Number
                (To_String (Row (Arg_Col))).Value = 0.0
            then
               Replay_64.Check (Row, R.Data, (1.0, (Kind => None)), Good);
               Replay_64.Check (Row, R.Data, (2.0, (Kind => None)), Bad);
            end if;
         end;
      end loop;
      Assert (Errors.Rows > 0 and then Errors.Failures = 0,
              "expected error kinds and argument names accepted");
      Assert (Good.Rows > 0 and then Good.Failures = 0,
              "exact airmass at zenith passes routes O and X");
      Assert (Bad.Rows = Good.Rows and then Bad.Failures > 0,
              "wrong airmass at zenith fails replay");
   end Test_Check;

   overriding function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fixture reader and libm ports");
   end Name;

   overriding procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Counts'Access, "Row counts equal the Go reader");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Numbers'Access, "Numbers, NaN, infinities, empty fields");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Bad_Row'Access, "A bad row names its line");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Check'Access, "Replay accepts exact results and error kinds");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Replay'Access, "Replay uses the Rust order of operations");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Item   : constant AUnit.Test_Cases.Test_Case_Access := new Case_Type;
   begin
      Result.Add_Test (Item);
      return Result;
   end Suite;
end Reader_Tests;
