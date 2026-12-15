with AUnit.Assertions;
with AUnit.Simple_Test_Cases;
with Ada.Strings.Unbounded;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Astro_Obs;
with Interfaces;
with Ada.Unchecked_Conversion;
package body Reader_Tests is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   type Case_Type is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding function Name (T : Case_Type) return AUnit.Message_String;
   overriding procedure Run_Test (T : in out Case_Type);
   procedure Test_Reader is
      use Fixture_Reader;
      function From_Bits is new Ada.Unchecked_Conversion
        (Interfaces.Unsigned_64, Long_Float);
      Bad : constant Read_Result := Read ("tests/data/bad_rows.tsv");
      Nan : constant Long_Float := Number ("nan").Value;
      function Count (File : String) return Natural
      is (Natural (Read ("../tests/fixtures/" & File).Data.Rows.Length));
   begin
      Assert (Count ("values.tsv") = 1821, "Go f64 row count");
      Assert (Count ("values_f32.tsv") = 1812, "Go f32 row count");
      Assert (Number ("1e-08").Value = 1.0E-8, "number");
      Assert (Nan /= Nan, "NaN");
      Assert (Number ("inf").Value > Long_Float'Last, "infinity");
      Assert (Number ("-inf").Value < -Long_Float'Last, "negative infinity");
      Assert (not Number ("").Ok and not Number ("x1").Ok, "bad numbers");
      Assert (not Bad.Ok and then Bad.Line = 3 and then
        Ada.Strings.Fixed.Index (To_String (Bad.Message), "line 3") > 0,
        "bad row names its line");
      Assert (not Within (From_Bits (1), 0.0, 1.0E-16,
        From_Bits (16#0007_30D6_7819_E8D2#), 4.0), "Rust tolerance order");
      Assert (Within (1.0, 1.0, 0.0, 1.0, 1.0), "zero bound");
      Assert (not Within (1.0, 0.0, 0.0, 1.0, 1.0), "wrong zero bound");
      Assert (not Within (Nan, 0.0, 1.0, 1.0, 1.0), "NaN fails replay");
   end Test_Reader;
   generic
      type Real is digits <>;
      File : String;
   procedure Test_Check;
   procedure Test_Check is
      use Ricemath_Astro_Obs;
      package Engine is new Fixture_Replay (Real);
      R : constant Fixture_Reader.Read_Result :=
        Fixture_Reader.Read ("../tests/fixtures/" & File);
      Errors, Good, Bad : Engine.Report;
      Error_Col : constant Natural := Fixture_Reader.Column (R.Data, "error");
      Fn_Col : constant Natural := Fixture_Reader.Column (R.Data, "function");
      Arg_Col : constant Natural := Fixture_Reader.Column (R.Data, "a1");
      Got : Engine.Outcome;
      function Wrong (Option, Field : String; Args : Engine.Arguments)
        return Engine.Outcome is
         pragma Unreferenced (Option, Field, Args);
      begin
         return (Value => 0.0, Fault => <>);
      end Wrong;
   begin
      Assert (Engine.Replay (R.Data, "airmass_plane_parallel", Wrong'Access).
        Failures > 0, "dispatch rejects wrong results");
      for Row of R.Data.Rows loop
         declare
            Expected : constant String := To_String (Row (Error_Col));
         begin
            if Expected /= "-" then
               Got.Fault := (if Expected = "NoValue" then
                 (Kind => No_Value, No_Value_Reason => null) else
                 (Kind => Invalid_Input, Reason => null,
                  Name => new String'(Expected (14 .. Expected'Last))));
               Engine.Check (Row, R.Data, Got, Errors);
            elsif To_String (Row (Fn_Col)) = "airmass_plane_parallel"
              and then Fixture_Reader.Number
                (To_String (Row (Arg_Col))).Value = 0.0
            then
               Engine.Check (Row, R.Data, (1.0, (Kind => None)), Good);
               Engine.Check (Row, R.Data, (2.0, (Kind => None)), Bad);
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
   procedure Check_64 is new Test_Check (Long_Float, "values.tsv");
   procedure Check_32 is new Test_Check (Float, "values_f32.tsv");
   overriding function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fixture reader and replay");
   end Name;
   overriding procedure Run_Test (T : in out Case_Type) is
      pragma Unreferenced (T);
   begin
      Test_Reader;
      Check_64;
      Check_32;
   end Run_Test;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Item   : constant AUnit.Simple_Test_Cases.Test_Case_Access := new Case_Type;
   begin
      Result.Add_Test (Item);
      return Result;
   end Suite;
end Reader_Tests;
