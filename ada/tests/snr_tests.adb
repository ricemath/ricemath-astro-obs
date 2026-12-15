with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Astro_Obs.Snr;
package body Snr_Tests is
   use Ricemath_Astro_Obs;
   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;
   overriding function Name (T : Case_Type) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Case_Type);
   generic
      type Real is digits <>;
   package Checks is
      procedure Check (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Checks;
   package body Checks is
      package S is new Ricemath_Astro_Obs.Snr (Real);
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      type Cells is array (1 .. 15) of Unbounded_String;
      type Args is array (1 .. 8) of Real;
      type Reals is array (Positive range <>) of Real;
      Z : constant Real := Real'Value ("0.0");
      E : constant Real := Real'Epsilon;
      function Num (V : String) return Real is
        (if V = "-" then 0.0 elsif V = "nan" then Z / Z elsif V = "inf" then 1.0 / Z
         elsif V = "-inf" then -1.0 / Z else Real'Value (V));
      function Call (N : String; A : Args) return S.Result is
        (if N = "signal_to_noise" then S.Signal_To_Noise (A (1), A (2), A (3), A (4), A (5), A (6))
         elsif N = "exposure_time" then S.Exposure_Time (A (1), A (2), A (3), A (4), A (5), A (6))
         elsif N = "limiting_source_rate" then S.Limiting_Source_Rate (A (1), A (2), A (3), A (4), A (5), A (6))
         elsif N = "signal_to_noise_ccd" then S.Signal_To_Noise_Ccd (A (1), A (2), A (3), A (4), A (5), A (6), A (7), A (8))
         elsif N = "exposure_time_ccd" then S.Exposure_Time_Ccd (A (1), A (2), A (3), A (4), A (5), A (6), A (7), A (8))
         else S.Limiting_Source_Rate_Ccd (A (1), A (2), A (3), A (4), A (5), A (6), A (7), A (8)));
      --  Given generated rows, when replayed, then O/X bounds and errors agree.
      procedure Replay (File : String; Expected : Natural) is
         Input : Ada.Text_IO.File_Type;
         Row : Cells; A : Args;
         Counts : array (1 .. 6) of Natural := [others => 0];
         Names : constant array (1 .. 6) of Text :=
           [new String'("signal_to_noise"), new String'("exposure_time"),
            new String'("limiting_source_rate"), new String'("signal_to_noise_ccd"),
            new String'("exposure_time_ccd"), new String'("limiting_source_rate_ccd")];
         procedure Row_Check (Index : Positive) is
            R : S.Result;
            Want : constant String := To_String (Row (11));
         begin
            for I in A'Range loop
               A (I) := Num (To_String (Row (I + 2)));
            end loop;
            R := Call (Names (Index).all, A);
            Counts (Index) := Counts (Index) + 1;
            if Want = "-" then
               declare
                  O : constant Long_Float := Long_Float'Value (To_String (Row (12)));
                  B : constant Long_Float := Long_Float'Value (To_String (Row (14)))
                    * Long_Float (E) * Long_Float'Value (To_String (Row (13)));
               begin
                  Assert (R.Ok and then abs (Long_Float (R.Value) - O) <= B, File & Names (Index).all & " O");
                  if To_String (Row (15)) /= "-" then
                     declare
                        X : constant Long_Float := Long_Float'Value (To_String (Row (15)));
                     begin
                        Assert (abs (Long_Float (R.Value) - X) <= B + abs (X - O), "route X");
                     end;
                  end if;
               end;
            elsif Want = "NoValue" then
               Assert (not R.Ok and then R.Failure.Kind = No_Value, "NoValue");
            else
               Assert (not R.Ok and then R.Failure.Kind = Invalid_Input
                 and then R.Failure.Name.all = Want (14 .. Want'Last), Want);
            end if;
         end Row_Check;
      begin
         Ada.Text_IO.Open (Input, Ada.Text_IO.In_File, "../tests/" & File);
         while not Ada.Text_IO.End_Of_File (Input) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (Input);
               Start : Positive := Line'First;
               Col : Positive := 1;
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  for I in Line'First .. Line'Last + 1 loop
                     if I > Line'Last or else Line (I) = ASCII.HT then
                        Row (Col) := To_Unbounded_String (Line (Start .. I - 1));
                        Col := Col + 1; Start := I + 1;
                     end if;
                  end loop;
                  for I in Names'Range loop
                     if To_String (Row (1)) = Names (I).all then
                        Row_Check (I);
                     end if;
                  end loop;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (Input);
         Assert (Counts (1) + Counts (2) + Counts (3) + Counts (4) + Counts (5) + Counts (6) = Expected, "row count");
         if Expected = 82 then
            Assert (Counts (1 .. 3) = [28, 28, 26], "base counts");
         else
            Assert (Counts (4) >= 11 and then Counts (5) >= 11 and then Counts (6) >= 11, "CCD counts");
         end if;
      end Replay;
      procedure Check (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         R, Q, Time, Rate : Real;
      begin
      Replay ("fixtures/values" & (if Real'Digits = Float'Digits then "_f32" else "") & ".tsv", 82);
      Replay ("data/ccdeq" & (if Real'Digits = Float'Digits then "_f32" else "") & ".tsv", 110);
      --  Given either precision, when inverted, then Rust properties hold.
      Assert (Message (S.Signal_To_Noise (0.0, 0.0, 0.0, 0.0, 4.0, 10.0).Failure) = "no value: the variance is zero", "zero variance text");
      Assert (Message (S.Exposure_Time (10.0, 0.0, 20.0, 0.01, 5.0, 25.0).Failure) = "invalid input source_rate: must be finite and greater than 0", "positive text");
      for Wanted of Reals'[3.0, 10.0, 100.0] loop
         Time := S.Exposure_Time (Wanted, 100.0, 20.0, 0.01, 5.0, 25.0).Value;
         Rate := S.Limiting_Source_Rate (Wanted, 300.0, 20.0, 0.01, 5.0, 25.0).Value;
         Assert (abs (S.Signal_To_Noise (100.0, 20.0, 0.01, 5.0, 25.0, Time).Value - Wanted) <= 32.0 * E * Wanted, "time inverse");
         Assert (abs (S.Signal_To_Noise (Rate, 20.0, 0.01, 5.0, 25.0, 300.0).Value - Wanted) <= 32.0 * E * Wanted, "rate inverse");
      end loop;
      R := S.Signal_To_Noise (100.0, 0.0, 0.0, 0.0, 25.0, 300.0).Value;
      Q := S.Signal_To_Noise (100.0, 0.0, 0.0, 0.0, 25.0, 600.0).Value;
      Assert (abs (R - Math.Sqrt (30000.0)) <= 4.0 * E * R and then abs (Q - Math.Sqrt (2.0) * R) <= 4.0 * E * Q, "shot noise");
      R := S.Signal_To_Noise (100.0, 20.0, 0.01, 5.0, 25.0, 300.0).Value;
      Assert (S.Signal_To_Noise (100.0, 20.0, 0.01, 5.0, 25.0, 600.0).Value > R and then S.Signal_To_Noise (100.0, 20.0, 0.01, 10.0, 25.0, 300.0).Value < R, "monotony");
      for G of Reals'[0.0, 3.0] loop
         for Sky of Reals'[25.0, 25000.0, Real'Last] loop
            R := S.Signal_To_Noise_Ccd (100.0, 20.0, 0.01, 5.0, G, 25.0, Sky, 300.0).Value;
            Time := S.Exposure_Time_Ccd (R, 100.0, 20.0, 0.01, 5.0, G, 25.0, Sky).Value;
            Rate := S.Limiting_Source_Rate_Ccd (R, 300.0, 20.0, 0.01, 5.0, G, 25.0, Sky).Value;
            Assert (abs (Time - 300.0) <= 64.0 * E * 300.0 and then abs (Rate - 100.0) <= 64.0 * E * 100.0, "CCD inverse");
         end loop;
      end loop;
      R := S.Signal_To_Noise_Ccd (100.0, 20.0, 0.01, 5.0, 1.0, 25.0, 25.0, 300.0).Value;
      Assert (R < S.Signal_To_Noise_Ccd (100.0, 20.0, 0.01, 5.0, 1.0, 25.0, 50.0, 300.0).Value and then R < S.Signal_To_Noise_Ccd (100.0, 20.0, 0.01, 5.0, 0.0, 25.0, 25.0, 300.0).Value, "CCD noise monotony");
      R := S.Signal_To_Noise (100.0, 20.0, 0.01, 5.0, 25.0, 300.0).Value;
      Assert (S.Exposure_Time_Ccd (10.0, 100.0, 20.0, 0.01, 5.0, 0.0, 25.0, Real'Last).Value = S.Exposure_Time (10.0, 100.0, 20.0, 0.01, 5.0, 25.0).Value, "time base limit");
      Assert (S.Limiting_Source_Rate_Ccd (10.0, 300.0, 20.0, 0.01, 5.0, 0.0, 25.0, Real'Last).Value = S.Limiting_Source_Rate (10.0, 300.0, 20.0, 0.01, 5.0, 25.0).Value, "rate base limit");
      Assert (S.Signal_To_Noise_Ccd (100.0, 20.0, 0.01, 5.0, 0.0, 25.0, Real'Last, 300.0).Value = R, "base limit");
      Assert (S.Signal_To_Noise_Ccd (100.0, 20.0, 0.01, 5.0, -1.0, 25.0, Z / Z, 0.0).Failure.Name.all = "digitization_noise", "validation order");
      Assert (S.Signal_To_Noise_Ccd (100.0, 20.0, 0.01, 5.0, 0.0, Real'Last, 1.0, 0.0).Failure.Name.all = "exposure", "validate before arithmetic");
   end Check;
   end Checks;
   package Checks32 is new Checks (Float);
   package Checks64 is new Checks (Long_Float);
   overriding function Name (T : Case_Type) return AUnit.Message_String is
     (AUnit.Format ("SNR"));
   overriding procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Checks32.Check'Access, "SNR f32 fixtures and Rust properties");
      Register_Routine (T, Checks64.Check'Access, "SNR f64 fixtures and Rust properties");
   end Register_Tests;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      R : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
      Item : constant AUnit.Test_Cases.Test_Case_Access := new Case_Type;
   begin
      R.Add_Test (Item);
      return R;
   end Suite;
end Snr_Tests;
