with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with Ricemath_Astro_Obs.Magnitude;
package body Magnitude_Tests is
   use AUnit.Assertions;
   use Ricemath_Astro_Obs;
   function Bits is new Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   use type Interfaces.Unsigned_64;
   package Mag32 is new Ricemath_Astro_Obs.Magnitude (Float);
   package Mag64 is new Ricemath_Astro_Obs.Magnitude (Long_Float);
   generic
      type Real is digits <>;
      with package Mag is new Ricemath_Astro_Obs.Magnitude (Real);
   procedure Properties;
   procedure Properties is
      package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);
      use Mag;
      type Reals is array (Positive range <>) of Real;
      type Results is array (Positive range <>) of Result;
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
      procedure Pairs is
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
      end Pairs;
      procedure Extensions is
      begin
         for M of Reals'[-300.0, -12.0, -5.0, -0.0, 0.0, 5.0, 12.0, 300.0] loop
            Same (Magnitude_Total ([M]).Value, M);
            for N of Reals'[M - 40.0, M, M + 40.0] loop
               Same (Magnitude_Total ([M, N]).Value, Magnitude_Sum (M, N).Value);
            end loop;
            for N in 1 .. 8 loop
               if N in 1 | 2 | 4 | 8 then
                  Near (Magnitude_Total (Real_Array'(1 .. N => M)).Value,
                        M - 2.5 * Fns.Log (Real (N), 10.0),
                        16.0 * Eps * (abs M + 2.5 * Fns.Log (Real (N), 10.0)));
               end if;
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
      procedure Errors is
         Finite : constant String := "must be finite";
      begin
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
         for R of Results'[Flux_Ratio_From_Magnitude (-800.0),
                           Magnitude_Error_From_Snr (Real'Succ (0.0))] loop
            Assert (not R.Ok and then R.Failure.Kind = No_Value
                    and then Message (R.Failure)
                      = "no value: the result is not a finite value of the type", "overflow");
         end loop;
      end Errors;
   begin
      Pairs;
      Extensions;
      Errors;
   end Properties;
   procedure Props32 is new Properties (Float, Mag32);
   procedure Props64 is new Properties (Long_Float, Mag64);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Props32;
      Props64;
   end Run;
end Magnitude_Tests;
