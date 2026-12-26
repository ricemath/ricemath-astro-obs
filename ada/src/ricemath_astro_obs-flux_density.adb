with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Astro_Obs.Flux_Density
  with
    SPARK_Mode => Off
    --  Float arithmetic and float math functions.
is
   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);

   --  Constants that Rust builds from an f64, rounded to Real.
   Ln10_64 : constant Long_Float := 2.302585092994046;
   Jy_64   : constant Long_Float := 33356.409519815206;
   Ln_10   : constant Real := Real (Ln10_64);
   Jy_Per  : constant Real := Real (Jy_64);

   --  Base 10 logarithm: x = m * 2**e, then e * log10 (2) in two parts and
   --  log (m) * log10 (e) with m near 1. The plain log (x) / log (10) can be
   --  1 ulp away from the correctly rounded result.
   function Log10 (X : Real) return Real is
      package Lf is new Ada.Numerics.Generic_Elementary_Functions
        (Long_Float);
      Log10_2 : constant Long_Float := 0.30102999566398119521373889472449;
      Hi      : constant Long_Float := Long_Float'Leading_Part (Log10_2, 30);
      Lo      : constant Long_Float := Log10_2 - Hi;
      V       : constant Long_Float := Long_Float (X);
      E       : Long_Float := Long_Float (Long_Float'Exponent (V));
      M       : Long_Float := Long_Float'Fraction (V) * 2.0;
   begin
      E := E - 1.0;
      if M > 1.4142135623730951 then
         M := M * 0.5;
         E := E + 1.0;
      end if;
      return Real (E * Hi + (E * Lo + Lf.Log (M) * 0.4342944819032518));
   end Log10;

   Flux_Name     : aliased constant String := "flux_density";
   Mag_Name      : aliased constant String := "magnitude";
   Wave_Name     : aliased constant String := "wavelength";
   Finite_Text   : aliased constant String := "must be finite";
   Positive_Text : aliased constant String :=
     "must be finite and greater than 0";
   Not_Finite    : aliased constant String :=
     "the result is not a finite value of the type";

   function Is_Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);

   function Fail (Name, Reason : Text) return Result
   is (Ok => False, Failure => Invalid (Name, Reason));

   function Value_Of (V : Real) return Result is
   begin
      if Is_Finite (V) then
         return (Ok => True, Value => V);
      end if;
      return (Ok => False, Failure => No_Value_Error (Not_Finite'Access));
   end Value_Of;

   --  The check_positive of the Rust code: finite and above 0.
   function Positive_Ok (V : Real) return Boolean
   is (Is_Finite (V) and then V > 0.0);

   function AB_Magnitude (Flux_Density : Real) return Result is
      Ab : constant Real := Real (89) / Real (10);
      G  : constant Real := Real (5) * 0.5;
   begin
      if not Positive_Ok (Flux_Density) then
         return Fail (Flux_Name'Access, Positive_Text'Access);
      end if;
      return Value_Of (Ab - G * Log10 (Flux_Density));
   end AB_Magnitude;

   function Flux_Density_From_AB (Magnitude : Real) return Result is
      C  : constant Real := Real (2) / Real (5) * Ln_10;
      Ab : constant Real := Real (89) / Real (10);
   begin
      if not Is_Finite (Magnitude) then
         return Fail (Mag_Name'Access, Finite_Text'Access);
      end if;
      return Value_Of (Fns.Exp (C * (Ab - Magnitude)));
   end Flux_Density_From_AB;

   function ST_Magnitude (Flux_Density : Real) return Result is
      G  : constant Real := Real (5) * 0.5;
      St : constant Real := Real (211) / Real (10);
   begin
      if not Positive_Ok (Flux_Density) then
         return Fail (Flux_Name'Access, Positive_Text'Access);
      end if;
      return Value_Of (-(G * Log10 (Flux_Density) + St));
   end ST_Magnitude;

   function Flux_Density_From_ST (Magnitude : Real) return Result is
      St  : constant Real := Real (211) / Real (10);
      Sum : Real;
   begin
      if not Is_Finite (Magnitude) then
         return Fail (Mag_Name'Access, Finite_Text'Access);
      end if;
      --  One sum, then ((sum * ln 10) * 2) / 5, as in the Rust code.
      Sum := Magnitude + St;
      return Value_Of (Fns.Exp (-(Sum * Ln_10 * Real (2) / Real (5))));
   end Flux_Density_From_ST;

   function Flux_Nu_From_Lambda
     (Flux_Density : Real; Wavelength : Real) return Result is
   begin
      if not Is_Finite (Flux_Density) then
         return Fail (Flux_Name'Access, Finite_Text'Access);
      elsif not Positive_Ok (Wavelength) then
         return Fail (Wave_Name'Access, Positive_Text'Access);
      end if;
      return Value_Of (Flux_Density * Wavelength * Wavelength * Jy_Per);
   end Flux_Nu_From_Lambda;

   function Flux_Lambda_From_Nu
     (Flux_Density : Real; Wavelength : Real) return Result is
   begin
      if not Is_Finite (Flux_Density) then
         return Fail (Flux_Name'Access, Finite_Text'Access);
      elsif not Positive_Ok (Wavelength) then
         return Fail (Wave_Name'Access, Positive_Text'Access);
      end if;
      return Value_Of (Flux_Density / Wavelength / Wavelength / Jy_Per);
   end Flux_Lambda_From_Nu;
   U_Ln_10 : constant Real := Real (2.302585092994046);

   function U_Unwrap (R : Result) return Real is
   begin
      if not R.Ok then
         raise Unc.Plain_Error with Message (R.Failure);
      end if;
      return R.Value;
   end U_Unwrap;

   U_N_AB_Magnitude_1 : aliased constant String := "flux_density";
   function AB_Magnitude
     (Flux_Density : Unc.Measured;
      Correlation  : Unc.Matrix := Unc.Identity (1)) return Unc.Propagated
   is
      X : constant Real := U_Unwrap (AB_Magnitude (Flux_Density.Value));
   begin
      return
        Unc.Propagate
          (Limits      => [(U_N_AB_Magnitude_1'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    => [-2.5 / (Flux_Density.Value * U_Ln_10)],
           Inputs      => [Flux_Density.Value],
           Std_Dev     => [Flux_Density.Std_Dev],
           Correlation => Correlation);
   end AB_Magnitude;

   U_N_Flux_Density_From_AB_1 : aliased constant String := "magnitude";
   function Flux_Density_From_AB
     (Magnitude : Unc.Measured; Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated
   is
      X : constant Real := U_Unwrap (Flux_Density_From_AB (Magnitude.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Flux_Density_From_AB_1'Access, -Real'Last, Real'Last)],
           Plain_Value => X,
           Gradient    => [-(0.4 * U_Ln_10 * X)],
           Inputs      => [Magnitude.Value],
           Std_Dev     => [Magnitude.Std_Dev],
           Correlation => Correlation);
   end Flux_Density_From_AB;

   U_N_Flux_Density_From_ST_1 : aliased constant String := "magnitude";
   function Flux_Density_From_ST
     (Magnitude : Unc.Measured; Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated
   is
      X : constant Real := U_Unwrap (Flux_Density_From_ST (Magnitude.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Flux_Density_From_ST_1'Access, -Real'Last, Real'Last)],
           Plain_Value => X,
           Gradient    => [-(0.4 * U_Ln_10 * X)],
           Inputs      => [Magnitude.Value],
           Std_Dev     => [Magnitude.Std_Dev],
           Correlation => Correlation);
   end Flux_Density_From_ST;

   U_N_Flux_Lambda_From_Nu_1 : aliased constant String := "flux_density";
   U_N_Flux_Lambda_From_Nu_2 : aliased constant String := "wavelength";
   function Flux_Lambda_From_Nu
     (Flux_Density, Wavelength : Unc.Measured;
      Correlation              : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Flux_Lambda_From_Nu (Flux_Density.Value, Wavelength.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Flux_Lambda_From_Nu_1'Access, -Real'Last, Real'Last),
              (U_N_Flux_Lambda_From_Nu_2'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [1.0 / (Wavelength.Value * Wavelength.Value * Jy_Per),
              -2.0
              * Flux_Density.Value
              / (Wavelength.Value
                 * Wavelength.Value
                 * Wavelength.Value
                 * Jy_Per)],
           Inputs      => [Flux_Density.Value, Wavelength.Value],
           Std_Dev     => [Flux_Density.Std_Dev, Wavelength.Std_Dev],
           Correlation => Correlation);
   end Flux_Lambda_From_Nu;

   U_N_Flux_Nu_From_Lambda_1 : aliased constant String := "flux_density";
   U_N_Flux_Nu_From_Lambda_2 : aliased constant String := "wavelength";
   function Flux_Nu_From_Lambda
     (Flux_Density, Wavelength : Unc.Measured;
      Correlation              : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Flux_Nu_From_Lambda (Flux_Density.Value, Wavelength.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Flux_Nu_From_Lambda_1'Access, -Real'Last, Real'Last),
              (U_N_Flux_Nu_From_Lambda_2'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [Wavelength.Value * Wavelength.Value * Jy_Per,
              2.0 * Flux_Density.Value * Wavelength.Value * Jy_Per],
           Inputs      => [Flux_Density.Value, Wavelength.Value],
           Std_Dev     => [Flux_Density.Std_Dev, Wavelength.Std_Dev],
           Correlation => Correlation);
   end Flux_Nu_From_Lambda;

   U2_1_1 : aliased constant String := "flux_density";
   function ST_Magnitude
     (Flux_Density : Unc.Measured;
      Correlation  : Unc.Matrix := Unc.Identity (1)) return Unc.Propagated
   is
      X : constant Real := U_Unwrap (ST_Magnitude (Flux_Density.Value));
   begin
      return
        Unc.Propagate
          (Limits      => [(U2_1_1'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    => [-2.5 / (Flux_Density.Value * Ln_10)],
           Inputs      => [Flux_Density.Value],
           Std_Dev     => [Flux_Density.Std_Dev],
           Correlation => Correlation);
   end ST_Magnitude;

end Ricemath_Astro_Obs.Flux_Density;
