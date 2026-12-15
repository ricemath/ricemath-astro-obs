with AUnit.Assertions;
with AUnit.Test_Cases;
with Ada.Strings.Unbounded;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Astro_Obs;
with Interfaces;
with Ada.Unchecked_Conversion;
with Ricemath_Astro_Obs_Libm;

package body Reader_Tests
  with SPARK_Mode => Off
  --  The tests compare floating-point results.
is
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

   procedure Test_Libm (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Astro_Obs_Libm;
      R : constant Fixture_Reader.Read_Result :=
        Fixture_Reader.Read ("../tests/fixtures/values.tsv");
      Col : constant Natural := Fixture_Reader.Column (R.Data, "a1");
      Seen : Natural := 0;
   begin
      Assert (Col > 0, "column a1");
      for Row of R.Data.Rows loop
         declare
         P : constant Fixture_Reader.Parsed := Fixture_Reader.Number
           (Ada.Strings.Unbounded.To_String (Row (Col)));
         V : constant Long_Float := P.Value;
      begin
         if P.Ok and then V = V and then V >= 0.0
           and then V <= Long_Float'Last
         then
            Seen := Seen + 1;
            Assert (Fabs (-V) = V and then Fabs (V) = V, "fabs");
            --  Correct rounding: Y is the nearest to the root of V.
            declare
               Y : constant Long_Float := Sqrt (V);
            begin
               Assert (Y >= 0.0 and then Y * Y <= V * (1.0 + 4.0E-16)
                       and then Y * Y >= V * (1.0 - 4.0E-16), "sqrt");
            end;
         end if;
         end;
      end loop;
      Assert (Seen > 100, "enough values");
      Assert (Fixture_Reader.Same_Bits (Sqrt (-1.0), Sqrt (-2.0)), "nan");
      Assert (Fabs (Long_Float'(-0.0)) = 0.0, "fabs of -0.0");
      Assert (Sqrt (Float'(4.0)) = 2.0, "sqrt Float");
   end Test_Libm;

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

   procedure Test_Routes (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Replay_64 is new Fixture_Replay (Long_Float);
      package Replay_32 is new Fixture_Replay (Float);
      R : constant Fixture_Reader.Read_Result :=
        Fixture_Reader.Read ("../tests/fixtures/values.tsv");
      function Wrong_64
        (Option, Field : String; Args : Replay_64.Arguments)
         return Replay_64.Outcome;
      function Wrong_32
        (Option, Field : String; Args : Replay_32.Arguments)
         return Replay_32.Outcome;
      function Wrong_64
        (Option, Field : String; Args : Replay_64.Arguments)
         return Replay_64.Outcome
      is
         pragma Unreferenced (Option, Field, Args);
      begin
         return (Value => 0.0, Fault => <>);
      end Wrong_64;
      function Wrong_32
        (Option, Field : String; Args : Replay_32.Arguments)
         return Replay_32.Outcome
      is
         pragma Unreferenced (Option, Field, Args);
      begin
         return (Value => 0.0, Fault => <>);
      end Wrong_32;
      R32 : constant Fixture_Reader.Read_Result :=
        Fixture_Reader.Read ("../tests/fixtures/values_f32.tsv");
      function Matching (Data : Fixture_Reader.Table) return Natural is
         Count : Natural := 0;
         Col : constant Natural := Fixture_Reader.Column (Data, "function");
      begin
         for Row of Data.Rows loop
            if Ada.Strings.Unbounded.To_String (Row (Col))
              = "airmass_plane_parallel"
            then
               Count := Count + 1;
            end if;
         end loop;
         return Count;
      end Matching;
      A : constant Replay_64.Report := Replay_64.Replay
        (R.Data, "airmass_plane_parallel", Wrong_64'Access);
      B : constant Replay_32.Report := Replay_32.Replay
        (R32.Data, "airmass_plane_parallel", Wrong_32'Access);
      Missing : constant Replay_64.Report := Replay_64.Replay
        (R.Data, "absent", Wrong_64'Access);
   begin
      Assert (A.Rows > 0 and then A.Error_Rows > 0 and then A.X_Rows > 0,
              "route O, X and error rows checked");
      Assert (A.Rows = Matching (R.Data), "all f64 rows dispatched");
      Assert (B.Rows = Matching (R32.Data), "all f32 rows dispatched");
      Assert (A.Failures >= A.Rows, "wrong f64 results rejected");
      Assert (B.Failures >= B.Rows, "wrong f32 results rejected");
      Assert (Missing.Failures > 0, "missing function rejected");
   end Test_Routes;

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
        (T, Test_Routes'Access, "Replay rejects wrong results in both types");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Replay'Access, "Replay uses the Rust order of operations");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Libm'Access, "fabs and sqrt on the fixture values");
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
