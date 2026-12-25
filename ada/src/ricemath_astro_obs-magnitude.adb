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
   function Fail (Name, Reason : Text) return Result
   is (Ok => False, Failure => Invalid (Name, Reason));
   function Fail (Name : Text; Positive : Boolean) return Result
   is (Fail
         (Name,
          (if Positive then Positive_Text'Access else Finite_Text'Access)));
   function Value_Of (V : Real) return Result
   is (if Is_Finite (V)
       then (Ok => True, Value => V)
       else (Ok => False, Failure => No_Value_Error (Not_Finite'Access)));
   function Log_One_Plus (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      --  Correct for the rounding in 1 + X. The limit at U = 1 is X.
      return (if U = 1.0 then X else Fns.Log (U) * (X / (U - 1.0)));
   end Log_One_Plus;
   type Operation is
     (Ratio_Op,
      Flux_Op,
      Sum_Op,
      Modulus_Op,
      Distance_Op,
      Absolute_Op,
      Pixel_Op,
      Rate_Op,
      Surface_Op,
      Apparent_Op,
      Snr_Op);
   function Evaluate (Op : Operation; A : Real; B : Real := 0.0) return Result
   is
      Name_A     : constant Text :=
        (case Op is
           when Ratio_Op    => Ratio_Name'Access,
           when Flux_Op     => Magnitude_Difference_Name'Access,
           when Sum_Op      => Magnitude_1_Name'Access,
           when Modulus_Op  => Distance_Pc_Name'Access,
           when Distance_Op => Modulus_Name'Access,
           when Pixel_Op    => Surface_Brightness_Name'Access,
           when Apparent_Op => Absolute_Name'Access,
           when Snr_Op      => Snr_Name'Access,
           when others      => Magnitude_Name'Access);
      Name_B     : constant Text :=
        (case Op is
           when Sum_Op                    => Magnitude_2_Name'Access,
           when Absolute_Op | Apparent_Op => Distance_Pc_Name'Access,
           when Pixel_Op | Surface_Op     => Pixel_Area_Name'Access,
           when Rate_Op                   => Zero_Point_Name'Access,
           when others                    => null);
      Positive_A : constant Boolean := Op in Ratio_Op | Modulus_Op | Snr_Op;
      Positive_B : constant Boolean :=
        Op in Absolute_Op | Apparent_Op | Pixel_Op | Surface_Op;
   begin
      if not Is_Finite (A) or else (Positive_A and then A <= 0.0) then
         return Fail (Name_A, Positive_A);
      elsif Name_B /= null
        and then (not Is_Finite (B) or else (Positive_B and then B <= 0.0))
      then
         return Fail (Name_B, Positive_B);
      end if;
      return
        Value_Of
          ((case Op is
              when Ratio_Op    => -(G * Fns.Log (A, 10.0)),
              when Flux_Op     => Fns.Exp (-(C * A)),
              when Sum_Op      =>
                Real'Min (A, B)
                - G * Log10_E * Log_One_Plus (Fns.Exp (-(C * abs (A - B)))),
              when Modulus_Op  => 5.0 * Fns.Log (A, 10.0) - 5.0,
              when Distance_Op => 10.0 * Fns.Exp (C * 0.5 * A),
              when Absolute_Op => A - (5.0 * Fns.Log (B, 10.0) - 5.0),
              when Pixel_Op    => A - G * Fns.Log (B, 10.0),
              when Rate_Op     => Fns.Exp (-(C * (A - B))),
              when Surface_Op  => A + G * Fns.Log (B, 10.0),
              when Apparent_Op => A + (5.0 * Fns.Log (B, 10.0) - 5.0),
              when Snr_Op      => G * Log10_E / A));
   end Evaluate;
   function Magnitude_From_Flux_Ratio (Ratio : Real) return Result
   is (Evaluate (Ratio_Op, Ratio));
   function Flux_Ratio_From_Magnitude
     (Magnitude_Difference : Real) return Result
   is (Evaluate (Flux_Op, Magnitude_Difference));
   function Magnitude_Sum
     (Magnitude_1 : Real; Magnitude_2 : Real) return Result
   is (Evaluate (Sum_Op, Magnitude_1, Magnitude_2));
   function Distance_Modulus (Distance_Pc : Real) return Result
   is (Evaluate (Modulus_Op, Distance_Pc));
   function Distance_From_Modulus (Modulus : Real) return Result
   is (Evaluate (Distance_Op, Modulus));
   function Absolute_Magnitude
     (Magnitude : Real; Distance_Pc : Real) return Result
   is (Evaluate (Absolute_Op, Magnitude, Distance_Pc));
   function Magnitude_Per_Pixel
     (Surface_Brightness : Real; Pixel_Area : Real) return Result
   is (Evaluate (Pixel_Op, Surface_Brightness, Pixel_Area));
   function Count_Rate (Magnitude : Real; Zero_Point : Real) return Result
   is (Evaluate (Rate_Op, Magnitude, Zero_Point));
   function Surface_Brightness
     (Magnitude : Real; Pixel_Area : Real) return Result
   is (Evaluate (Surface_Op, Magnitude, Pixel_Area));
   function Apparent_Magnitude
     (Absolute : Real; Distance_Pc : Real) return Result
   is (Evaluate (Apparent_Op, Absolute, Distance_Pc));
   function Magnitude_Error_From_Snr (Snr : Real) return Result
   is (Evaluate (Snr_Op, Snr));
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
   U_Ln_10                   : constant Real := Real (2.302585092994046);
   U_Log10_E                 : constant Real := Real (0.4342944819032518);

   function U_Unwrap (R : Result) return Real is
   begin
      if not R.Ok then
         raise Unc.Plain_Error with Message (R.Failure);
      end if;
      return R.Value;
   end U_Unwrap;

   U_N_Absolute_Magnitude_1 : aliased constant String := "magnitude";
   U_N_Absolute_Magnitude_2 : aliased constant String := "distance_pc";
   function Absolute_Magnitude
     (Magnitude, Distance_Pc : Unc.Measured;
      Correlation            : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Absolute_Magnitude (Magnitude.Value, Distance_Pc.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Absolute_Magnitude_1'Access, -Real'Last, Real'Last),
              (U_N_Absolute_Magnitude_2'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    => [1.0, -5.0 / (Distance_Pc.Value * U_Ln_10)],
           Inputs      => [Magnitude.Value, Distance_Pc.Value],
           Std_Dev     => [Magnitude.Std_Dev, Distance_Pc.Std_Dev],
           Correlation => Correlation);
   end Absolute_Magnitude;

   U_N_Apparent_Magnitude_1 : aliased constant String := "absolute";
   U_N_Apparent_Magnitude_2 : aliased constant String := "distance_pc";
   function Apparent_Magnitude
     (Absolute, Distance_Pc : Unc.Measured;
      Correlation           : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Apparent_Magnitude (Absolute.Value, Distance_Pc.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Apparent_Magnitude_1'Access, -Real'Last, Real'Last),
              (U_N_Apparent_Magnitude_2'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    => [1.0, 5.0 / (Distance_Pc.Value * U_Ln_10)],
           Inputs      => [Absolute.Value, Distance_Pc.Value],
           Std_Dev     => [Absolute.Std_Dev, Distance_Pc.Std_Dev],
           Correlation => Correlation);
   end Apparent_Magnitude;

   U_N_Count_Rate_1 : aliased constant String := "magnitude";
   U_N_Count_Rate_2 : aliased constant String := "zero_point";
   function Count_Rate
     (Magnitude, Zero_Point : Unc.Measured;
      Correlation           : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Count_Rate (Magnitude.Value, Zero_Point.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Count_Rate_1'Access, -Real'Last, Real'Last),
              (U_N_Count_Rate_2'Access, -Real'Last, Real'Last)],
           Plain_Value => X,
           Gradient    => [-(0.4 * U_Ln_10 * X), 0.4 * U_Ln_10 * X],
           Inputs      => [Magnitude.Value, Zero_Point.Value],
           Std_Dev     => [Magnitude.Std_Dev, Zero_Point.Std_Dev],
           Correlation => Correlation);
   end Count_Rate;

   U_N_Distance_From_Modulus_1 : aliased constant String := "modulus";
   function Distance_From_Modulus
     (Modulus : Unc.Measured; Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated
   is
      X : constant Real := U_Unwrap (Distance_From_Modulus (Modulus.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Distance_From_Modulus_1'Access, -Real'Last, Real'Last)],
           Plain_Value => X,
           Gradient    => [0.2 * U_Ln_10 * X],
           Inputs      => [Modulus.Value],
           Std_Dev     => [Modulus.Std_Dev],
           Correlation => Correlation);
   end Distance_From_Modulus;

   U_N_Distance_Modulus_1 : aliased constant String := "distance_pc";
   function Distance_Modulus
     (Distance_Pc : Unc.Measured; Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated
   is
      X : constant Real := U_Unwrap (Distance_Modulus (Distance_Pc.Value));
   begin
      return
        Unc.Propagate
          (Limits      => [(U_N_Distance_Modulus_1'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    => [5.0 / (Distance_Pc.Value * U_Ln_10)],
           Inputs      => [Distance_Pc.Value],
           Std_Dev     => [Distance_Pc.Std_Dev],
           Correlation => Correlation);
   end Distance_Modulus;

   U_N_Flux_Ratio_From_Magnitude_1 : aliased constant String :=
     "magnitude_difference";
   function Flux_Ratio_From_Magnitude
     (Magnitude_Difference : Unc.Measured;
      Correlation          : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Flux_Ratio_From_Magnitude (Magnitude_Difference.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Flux_Ratio_From_Magnitude_1'Access, -Real'Last, Real'Last)],
           Plain_Value => X,
           Gradient    => [-(0.4 * U_Ln_10 * X)],
           Inputs      => [Magnitude_Difference.Value],
           Std_Dev     => [Magnitude_Difference.Std_Dev],
           Correlation => Correlation);
   end Flux_Ratio_From_Magnitude;

   U_N_Magnitude_Error_From_Snr_1 : aliased constant String := "snr";
   function Magnitude_Error_From_Snr
     (Snr : Unc.Measured; Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated
   is
      X : constant Real := U_Unwrap (Magnitude_Error_From_Snr (Snr.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Magnitude_Error_From_Snr_1'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    => [-(2.5 * U_Log10_E) / (Snr.Value * Snr.Value)],
           Inputs      => [Snr.Value],
           Std_Dev     => [Snr.Std_Dev],
           Correlation => Correlation);
   end Magnitude_Error_From_Snr;

   U2_1_1 : aliased constant String := "ratio";
   function Magnitude_From_Flux_Ratio
     (Ratio : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Magnitude_From_Flux_Ratio (Ratio.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U2_1_1'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [-2.5 / (Ratio.Value * U_Ln_10)],
           Inputs      =>
             [Ratio.Value],
           Std_Dev     =>
             [Ratio.Std_Dev],
           Correlation => Correlation);
   end Magnitude_From_Flux_Ratio;

   U2_2_1 : aliased constant String := "magnitude_1";
   U2_2_2 : aliased constant String := "magnitude_2";
   function Magnitude_Sum
     (Magnitude_1, Magnitude_2 : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Magnitude_Sum (Magnitude_1.Value, Magnitude_2.Value));
      C  : constant Real := 0.4 * U_Ln_10;
      D  : constant Real := C * (Magnitude_1.Value - Magnitude_2.Value);
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U2_2_1'Access, -Real'Last, Real'Last),
              (U2_2_2'Access, -Real'Last, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [1.0 / (1.0 + Fns.Exp (D)),
              1.0 / (1.0 + Fns.Exp (-D))],
           Inputs      =>
             [Magnitude_1.Value,
              Magnitude_2.Value],
           Std_Dev     =>
             [Magnitude_1.Std_Dev,
              Magnitude_2.Std_Dev],
           Correlation => Correlation);
   end Magnitude_Sum;

   U2_3_1 : aliased constant String := "surface_brightness";
   U2_3_2 : aliased constant String := "pixel_area";
   function Magnitude_Per_Pixel
     (Surface_Brightness, Pixel_Area : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap
          (Magnitude_Per_Pixel
             (Surface_Brightness.Value,
               Pixel_Area.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U2_3_1'Access, -Real'Last, Real'Last),
              (U2_3_2'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [1.0,
              -2.5 / (Pixel_Area.Value * U_Ln_10)],
           Inputs      =>
             [Surface_Brightness.Value,
              Pixel_Area.Value],
           Std_Dev     =>
             [Surface_Brightness.Std_Dev,
              Pixel_Area.Std_Dev],
           Correlation => Correlation);
   end Magnitude_Per_Pixel;

   U2_4_1 : aliased constant String := "magnitude";
   U2_4_2 : aliased constant String := "pixel_area";
   function Surface_Brightness
     (Magnitude, Pixel_Area : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Surface_Brightness (Magnitude.Value, Pixel_Area.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U2_4_1'Access, -Real'Last, Real'Last),
              (U2_4_2'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [1.0,
              2.5 / (Pixel_Area.Value * U_Ln_10)],
           Inputs      =>
             [Magnitude.Value,
              Pixel_Area.Value],
           Std_Dev     =>
             [Magnitude.Std_Dev,
              Pixel_Area.Std_Dev],
           Correlation => Correlation);
   end Surface_Brightness;

end Ricemath_Astro_Obs.Magnitude;
