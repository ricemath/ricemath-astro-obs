with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Astro_Obs.Chapman
  with
    SPARK_Mode => Off
    --  Float arithmetic and float math functions.
is
   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);

   --  Half of pi as the Rust f64 constant, rounded to Real.
   C64     : constant Long_Float := 1.5707963267948966;
   Half_Pi : constant Real := Real (C64);

   Levels    : constant := 8;
   Max_Terms : constant := 2**13;

   Zenith_Name   : aliased constant String := "zenith";
   Ratio_Name    : aliased constant String := "radius_ratio";
   Finite_Text   : aliased constant String := "must be finite";
   Zenith_Text   : aliased constant String :=
     "must be finite and in [0, pi/2]";
   Positive_Text : aliased constant String :=
     "must be finite and greater than 0";
   Quarter       : aliased constant String :=
     "must be at most a quarter of the largest value";
   Not_Finite    : aliased constant String :=
     "the result is not a finite value of the type";

   type Ray is record
      R          : Real;
      C          : Real;
      Sin_Factor : Real;
   end record;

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

   --  Same as the Rust hypot: no overflow of the squares.
   function Hypot (X, Y : Real) return Real is
      A  : constant Real := abs X;
      B  : constant Real := abs Y;
      Hi : constant Real := Real'Max (A, B);
      Lo : constant Real := Real'Min (A, B);
      Q  : Real;
   begin
      if Hi = 0.0 then
         return 0.0;
      end if;
      Q := Lo / Hi;
      return Hi * Fns.Sqrt (1.0 + Q * Q);
   end Hypot;

   --  1e-20 built as in the Rust code, by exact steps.
   function Tail_Ratio return Real is
      Hundred : constant Real := 100.0;
      E4      : constant Real := Hundred * Hundred;
      E8      : constant Real := E4 * E4;
      E16     : constant Real := E8 * E8;
   begin
      return 1.0 / (E16 * E4);
   end Tail_Ratio;

   --  Height in scale heights, quotient form.
   function Height (S : Real; Ry : Ray) return Real is
      Root : constant Real := Hypot (Ry.R + S * Ry.C, S * Ry.Sin_Factor);
   begin
      return S * (S + 2.0 * Ry.R * Ry.C) / (Root + Ry.R);
   end Height;

   --  exp (-h (s)) * w (u), or 0 when that is not finite.
   function Integrand (U : Real; Ry : Ray) return Real is
      Sinh_U : constant Real := Fns.Sinh (U);
      Cosh_U : constant Real := Fns.Cosh (U);
      S, Y   : Real;
   begin
      if not (Is_Finite (Sinh_U) and then Is_Finite (Cosh_U)) then
         return 0.0;
      end if;
      S := Fns.Exp (Half_Pi * Sinh_U);
      if not Is_Finite (S) then
         return 0.0;
      end if;
      Y := Fns.Exp (-Height (S, Ry)) * (S * Half_Pi * Cosh_U);
      return (if Is_Finite (Y) then Y else 0.0);
   end Integrand;

   --  Adds spacing * g (sign * k * spacing) until a term is below 1e-20
   --  of the running sum.
   function Extend_Side
     (Sum_In : Real; Stride : Positive; Sign : Real; Spacing : Real; Ry : Ray)
      return Real
   is
      Ratio : constant Real := Tail_Ratio;
      Sum   : Real := Sum_In;
      Index : Positive := 1;
      Term  : Real;
   begin
      for Unused in 1 .. Max_Terms loop
         Term := Spacing * Integrand (Sign * Real (Index) * Spacing, Ry);
         Sum := Sum + Term;
         exit when abs Term <= Ratio * abs Sum;
         Index := Index + Stride;
      end loop;
      return Sum;
   end Extend_Side;

   function Both_Sides
     (Sum : Real; Stride : Positive; Spacing : Real; Ry : Ray) return Real
   is (Extend_Side
         (Extend_Side (Sum, Stride, 1.0, Spacing, Ry),
          Stride,
          -1.0,
          Spacing,
          Ry));

   function Quadrature (Ry : Ray) return Real is
      Spacing  : Real := 0.5;
      Sum      : Real := Spacing * Integrand (0.0, Ry);
      Previous : Real;
   begin
      Sum := Both_Sides (Sum, 1, Spacing, Ry);
      for Unused in 1 .. Levels loop
         Previous := Sum;
         Spacing := Spacing * 0.5;
         Sum := Both_Sides (Previous * 0.5, 2, Spacing, Ry);
         if abs (Sum - Previous) <= 4.0 * Real'Model_Epsilon * abs Sum then
            return Sum;
         end if;
      end loop;
      return Sum;
   end Quadrature;

   function Airmass_Exponential
     (Zenith : Real; Radius_Ratio : Real) return Result
   is
      C, Sin_Factor : Real;
   begin
      if not Is_Finite (Zenith) then
         return Fail (Zenith_Name'Access, Finite_Text'Access);
      end if;
      if not (Zenith >= 0.0 and then Zenith <= Half_Pi) then
         return Fail (Zenith_Name'Access, Zenith_Text'Access);
      end if;
      if not (Is_Finite (Radius_Ratio) and then Radius_Ratio > 0.0) then
         return Fail (Ratio_Name'Access, Positive_Text'Access);
      end if;
      if not (Radius_Ratio <= Real'Last / 4.0) then
         return Fail (Ratio_Name'Access, Quarter'Access);
      end if;
      if Zenith <= 0.0 then
         return (Ok => True, Value => 1.0);
      end if;
      C := Fns.Cos (Zenith);
      Sin_Factor := Fns.Sqrt (Real'Max ((1.0 - C) * (1.0 + C), 0.0));
      return
        Value_Of
          (Quadrature ((R => Radius_Ratio, C => C, Sin_Factor => Sin_Factor)));
   end Airmass_Exponential;

   package Fns64 is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   function U_Unwrap (R : Result) return Real is
   begin
      if not R.Ok then
         raise Unc.Plain_Error with Message (R.Failure);
      end if;
      return R.Value;
   end U_Unwrap;

   --  The derivatives of the airmass by the same exp-sinh rule, in Long_Float
   --  (the integral of the derivative is the derivative of the integral).
   function Gradient_Of (Zenith, Ratio : Real) return Unc.Real_Array is
      Z      : constant Long_Float := Long_Float (Zenith);
      Rr     : constant Long_Float := Long_Float (Ratio);
      C      : constant Long_Float := Fns64.Cos (Z);
      Sn     : constant Long_Float := Fns64.Sin (Z);
      Dr, Dc : Long_Float := 0.0;
      Step   : constant Long_Float := 1.0 / 32.0;
   begin
      for K in -192 .. 192 loop
         declare
            U    : constant Long_Float := Long_Float (K) * Step;
            S    : constant Long_Float := Fns64.Exp (C64 * Fns64.Sinh (U));
            W    : constant Long_Float := S * C64 * Fns64.Cosh (U) * Step;
            A    : constant Long_Float := Rr + S * C;
            B    : constant Long_Float := S * Sn;
            Rho  : constant Long_Float := Fns64.Sqrt (A * A + B * B);
            H    : constant Long_Float := S * (S + 2.0 * Rr * C) / (Rho + Rr);
            E    : constant Long_Float := Fns64.Exp (-H) * W;
            DhDr : Long_Float;
         begin
            if E = E and then abs E <= Long_Float'Last then
               DhDr := -S * S * Sn * Sn / (Rho * (Rr + S * C + Rho));
               Dr := Dr - E * DhDr;
               Dc := Dc - E * (Rr * S / Rho);
            end if;
         end;
      end loop;
      return [Real (-Dc * Sn), Real (Dr)];
   end Gradient_Of;

   U_N_Airmass_Exponential_1 : aliased constant String := "zenith";
   U_N_Airmass_Exponential_2 : aliased constant String := "radius_ratio";
   function Airmass_Exponential
     (Zenith, Radius_Ratio : Unc.Measured;
      Correlation          : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Airmass_Exponential (Zenith.Value, Radius_Ratio.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Airmass_Exponential_1'Access, 0.0, Half_Pi),
              (U_N_Airmass_Exponential_2'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    => Gradient_Of (Zenith.Value, Radius_Ratio.Value),
           Inputs      => [Zenith.Value, Radius_Ratio.Value],
           Std_Dev     => [Zenith.Std_Dev, Radius_Ratio.Std_Dev],
           Correlation => Correlation);
   end Airmass_Exponential;
end Ricemath_Astro_Obs.Chapman;
