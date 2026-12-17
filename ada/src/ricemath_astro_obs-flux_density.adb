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
      return Value_Of (Ab - G * Fns.Log (Flux_Density, 10.0));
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
      return Value_Of (-(G * Fns.Log (Flux_Density, 10.0) + St));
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
end Ricemath_Astro_Obs.Flux_Density;
