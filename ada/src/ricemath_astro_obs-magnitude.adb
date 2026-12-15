with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Astro_Obs.Magnitude
  with SPARK_Mode => Off
is
   --  Float arithmetic and elementary math functions require SPARK Off.
   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Ln10_64                   : constant Long_Float := 2.302585092994046;
   Log10_E_64                : constant Long_Float := 0.4342944819032518;
   C                         : constant Real := 2.0 / 5.0 * Real (Ln10_64);
   G                         : constant Real := 5.0 * 0.5;
   Log10_E                   : constant Real := Real (Log10_E_64);
   Finite_Text               : aliased constant String := "must be finite";
   Positive_Text             : aliased constant String :=
     "must be finite and greater than 0";
   Empty_Text                : aliased constant String := "must not be empty";
   Not_Finite                : aliased constant String :=
     "the result is not a finite value of the type";
   Absolute_Name             : aliased constant String := "absolute";
   Distance_Pc_Name          : aliased constant String := "distance_pc";
   Magnitude_Name            : aliased constant String := "magnitude";
   Magnitude_1_Name          : aliased constant String := "magnitude_1";
   Magnitude_2_Name          : aliased constant String := "magnitude_2";
   Magnitude_Difference_Name : aliased constant String :=
     "magnitude_difference";
   Magnitudes_Name           : aliased constant String := "magnitudes";
   Modulus_Name              : aliased constant String := "modulus";
   Pixel_Area_Name           : aliased constant String := "pixel_area";
   Ratio_Name                : aliased constant String := "ratio";
   Snr_Name                  : aliased constant String := "snr";
   Surface_Brightness_Name   : aliased constant String := "surface_brightness";
   Zero_Point_Name           : aliased constant String := "zero_point";

   function Is_Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);

   function Positive_Ok (V : Real) return Boolean
   is (Is_Finite (V) and then V > 0.0);

   function Fail (Name, Reason : Text) return Result
   is (Ok => False, Failure => Invalid (Name, Reason));

   function Value_Of (V : Real) return Result
   is (if Is_Finite (V)
       then (Ok => True, Value => V)
       else (Ok => False, Failure => No_Value_Error (Not_Finite'Access)));

   function Log_One_Plus (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      --  Correct for the rounding in 1 + X. The limit at U = 1 is X.
      if U = 1.0 then
         return X;
      end if;
      return Fns.Log (U) * (X / (U - 1.0));
   end Log_One_Plus;

   function Magnitude_From_Flux_Ratio (Ratio : Real) return Result is
   begin
      if not Positive_Ok (Ratio) then
         return Fail (Ratio_Name'Access, Positive_Text'Access);
      end if;
      return Value_Of (-(5.0 * 0.5 * Fns.Log (Ratio, 10.0)));
   end Magnitude_From_Flux_Ratio;

   function Flux_Ratio_From_Magnitude
     (Magnitude_Difference : Real) return Result is
   begin
      if not Is_Finite (Magnitude_Difference) then
         return Fail (Magnitude_Difference_Name'Access, Finite_Text'Access);
      end if;
      return Value_Of (Fns.Exp (-(C * Magnitude_Difference)));
   end Flux_Ratio_From_Magnitude;

   function Magnitude_Sum
     (Magnitude_1 : Real; Magnitude_2 : Real) return Result is
   begin
      if not Is_Finite (Magnitude_1) then
         return Fail (Magnitude_1_Name'Access, Finite_Text'Access);
      elsif not Is_Finite (Magnitude_2) then
         return Fail (Magnitude_2_Name'Access, Finite_Text'Access);
      end if;
      return
        Value_Of
          (Real'Min (Magnitude_1, Magnitude_2)
           - G
             * Log10_E
             * Log_One_Plus
                 (Fns.Exp (-(C * abs (Magnitude_1 - Magnitude_2)))));
   end Magnitude_Sum;

   function Distance_Modulus (Distance_Pc : Real) return Result is
   begin
      if not Positive_Ok (Distance_Pc) then
         return Fail (Distance_Pc_Name'Access, Positive_Text'Access);
      end if;
      return Value_Of (5.0 * Fns.Log (Distance_Pc, 10.0) - 5.0);
   end Distance_Modulus;

   function Distance_From_Modulus (Modulus : Real) return Result is
   begin
      if not Is_Finite (Modulus) then
         return Fail (Modulus_Name'Access, Finite_Text'Access);
      end if;
      return Value_Of (10.0 * Fns.Exp (C * 0.5 * Modulus));
   end Distance_From_Modulus;

   function Absolute_Magnitude
     (Magnitude : Real; Distance_Pc : Real) return Result is
   begin
      if not Is_Finite (Magnitude) then
         return Fail (Magnitude_Name'Access, Finite_Text'Access);
      elsif not Positive_Ok (Distance_Pc) then
         return Fail (Distance_Pc_Name'Access, Positive_Text'Access);
      end if;
      return Value_Of (Magnitude - (5.0 * Fns.Log (Distance_Pc, 10.0) - 5.0));
   end Absolute_Magnitude;

   function Magnitude_Per_Pixel
     (Surface_Brightness : Real; Pixel_Area : Real) return Result is
   begin
      if not Is_Finite (Surface_Brightness) then
         return Fail (Surface_Brightness_Name'Access, Finite_Text'Access);
      elsif not Positive_Ok (Pixel_Area) then
         return Fail (Pixel_Area_Name'Access, Positive_Text'Access);
      end if;
      return
        Value_Of (Surface_Brightness - 5.0 * 0.5 * Fns.Log (Pixel_Area, 10.0));
   end Magnitude_Per_Pixel;

   function Count_Rate (Magnitude : Real; Zero_Point : Real) return Result is
   begin
      if not Is_Finite (Magnitude) then
         return Fail (Magnitude_Name'Access, Finite_Text'Access);
      elsif not Is_Finite (Zero_Point) then
         return Fail (Zero_Point_Name'Access, Finite_Text'Access);
      end if;
      return Value_Of (Fns.Exp (-(C * (Magnitude - Zero_Point))));
   end Count_Rate;

   function Surface_Brightness
     (Magnitude : Real; Pixel_Area : Real) return Result is
   begin
      if not Is_Finite (Magnitude) then
         return Fail (Magnitude_Name'Access, Finite_Text'Access);
      elsif not Positive_Ok (Pixel_Area) then
         return Fail (Pixel_Area_Name'Access, Positive_Text'Access);
      end if;
      return Value_Of (Magnitude + 5.0 * 0.5 * Fns.Log (Pixel_Area, 10.0));
   end Surface_Brightness;

   function Apparent_Magnitude
     (Absolute : Real; Distance_Pc : Real) return Result is
   begin
      if not Is_Finite (Absolute) then
         return Fail (Absolute_Name'Access, Finite_Text'Access);
      elsif not Positive_Ok (Distance_Pc) then
         return Fail (Distance_Pc_Name'Access, Positive_Text'Access);
      end if;
      return Value_Of (Absolute + (5.0 * Fns.Log (Distance_Pc, 10.0) - 5.0));
   end Apparent_Magnitude;

   function Magnitude_Error_From_Snr (Snr : Real) return Result is
   begin
      if not Positive_Ok (Snr) then
         return Fail (Snr_Name'Access, Positive_Text'Access);
      end if;
      return Value_Of (5.0 * 0.5 * Log10_E / Snr);
   end Magnitude_Error_From_Snr;

   function Magnitude_Total (Magnitudes : Real_Array) return Result is
      Lo      : Real;
      Sum     : Real := 0.0;
      Skipped : Boolean := False;
   begin
      if Magnitudes'Length = 0 then
         return Fail (Magnitudes_Name'Access, Empty_Text'Access);
      end if;
      Lo := Magnitudes (Magnitudes'First);
      for M of Magnitudes loop
         if not Is_Finite (M) then
            return Fail (Magnitudes_Name'Access, Finite_Text'Access);
         end if;
         Lo := Real'Min (Lo, M);
      end loop;
      for M of Magnitudes loop
         if not Skipped and then M = Lo then
            Skipped := True;
         else
            Sum := Sum + Fns.Exp (-(C * (M - Lo)));
         end if;
      end loop;
      return Value_Of (Lo - G * Log10_E * Log_One_Plus (Sum));
   end Magnitude_Total;
end Ricemath_Astro_Obs.Magnitude;
