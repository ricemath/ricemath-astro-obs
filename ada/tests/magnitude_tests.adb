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
   Zero : constant Long_Float := Long_Float'Value ("0.0");
   function To_Long (S : String) return Long_Float
   is (if S = "nan" then Zero / Zero elsif S = "inf" then 1.0 / Zero else -1.0 / Zero);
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
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Props32.Run;
      Props64.Run;
   end Run;

end Magnitude_Tests;
