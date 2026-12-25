with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Astro_Obs.Airmass
  with
    SPARK_Mode => Off
    --  Float arithmetic and float math functions.
is
   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);

   --  Half of pi as the Rust f64 constant, rounded to Real.
   C64     : constant Long_Float := 1.5707963267948966;
   Half_Pi : constant Real := Real (C64);

   Zenith_Name  : aliased constant String := "zenith";
   Ratio_Name   : aliased constant String := "radius_ratio";
   Finite_Text  : aliased constant String := "must be finite";
   Zenith_Open  : aliased constant String :=
     "must be finite, at least 0 and less than pi/2";
   Zenith_Close : aliased constant String := "must be finite and in [0, pi/2]";
   Positive     : aliased constant String :=
     "must be finite and greater than 0";
   Quarter      : aliased constant String :=
     "must be at most a quarter of the largest value";
   Not_Finite   : aliased constant String :=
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

   --  Same as the Rust hypot: no overflow of the squares.
   function Hypot (X, Y : Real) return Real is
      A  : constant Real := abs X;
      B  : constant Real := abs Y;
      Hi : constant Real := Real'Max (A, B);
      Lo : constant Real := Real'Min (A, B);
      R  : Real;
   begin
      if Hi = 0.0 then
         return 0.0;
      end if;
      R := Lo / Hi;
      return Hi * Fns.Sqrt (1.0 + R * R);
   end Hypot;

   function Airmass_Plane_Parallel (Zenith : Real) return Result is
   begin
      if not Is_Finite (Zenith) then
         return Fail (Zenith_Name'Access, Finite_Text'Access);
      end if;
      if not (Zenith >= 0.0 and then Zenith < Half_Pi) then
         return Fail (Zenith_Name'Access, Zenith_Open'Access);
      end if;
      return Value_Of (1.0 / Fns.Cos (Zenith));
   end Airmass_Plane_Parallel;

   function Airmass_Spherical
     (Zenith : Real; Radius_Ratio : Real) return Result
   is
      C, RC, Top, Root, X : Real;
   begin
      if not Is_Finite (Zenith) then
         return Fail (Zenith_Name'Access, Finite_Text'Access);
      end if;
      if not (Zenith >= 0.0 and then Zenith <= Half_Pi) then
         return Fail (Zenith_Name'Access, Zenith_Close'Access);
      end if;
      if not (Is_Finite (Radius_Ratio) and then Radius_Ratio > 0.0) then
         return Fail (Ratio_Name'Access, Positive'Access);
      end if;
      if not (Radius_Ratio <= Real'Last / 4.0) then
         return Fail (Ratio_Name'Access, Quarter'Access);
      end if;
      C := Fns.Cos (Zenith);
      RC := Radius_Ratio * C;
      Top := 2.0 * Radius_Ratio + 1.0;
      Root := Hypot (RC, Fns.Sqrt (Top));
      if C >= 0.0 then
         X := Top / (Root + RC);
      else
         X := Root - RC;
      end if;
      return Value_Of (X);
   end Airmass_Spherical;

   --  Six interpolative formulas. Same steps as src/airmass.rs.
   Pi_Real : constant Real := Real (3.141592653589793);

   Range_80 : aliased constant String :=
     "must be finite and in [0, 80 degrees]";
   Range_85 : aliased constant String :=
     "must be finite and in [0, 85 degrees]";

   --  Whole plus groups of four decimal digits, built in Real.
   function Dec
     (Whole : Natural; G1 : Natural; G2 : Natural := 0; G3 : Natural := 0)
      return Real
   is
      Frac : Real := 0.0;
   begin
      if G3 /= 0 or else G2 /= 0 or else G1 /= 0 then
         Frac := Real (G3);
         Frac := (Frac) / 10000.0;
         Frac := (Frac + Real (G2)) / 10000.0;
         Frac := (Frac + Real (G1)) / 10000.0;
      end if;
      return Real (Whole) + Frac;
   end Dec;

   function Check (Zenith, Top : Real; Why : Text) return Result is
   begin
      if not Is_Finite (Zenith) then
         return Fail (Zenith_Name'Access, Finite_Text'Access);
      end if;
      if not (Zenith >= 0.0 and then Zenith <= Top) then
         return Fail (Zenith_Name'Access, Why);
      end if;
      return (Ok => True, Value => 0.0);
   end Check;

   function Airmass_Young_Irvine (Zenith : Real) return Result is
      C     : constant Result :=
        Check (Zenith, 80.0 * Pi_Real / 180.0, Range_80'Access);
      S, S2 : Real;
   begin
      if not C.Ok then
         return C;
      end if;
      S := 1.0 / Fns.Cos (Zenith);
      S2 := S * S;
      return Value_Of (S * (1.0 - Dec (0, 12) * (S2 - 1.0)));
   end Airmass_Young_Irvine;

   function Airmass_Hardie (Zenith : Real) return Result is
      C    : constant Result :=
        Check (Zenith, 85.0 * Pi_Real / 180.0, Range_85'Access);
      S, T : Real;
   begin
      if not C.Ok then
         return C;
      end if;
      S := 1.0 / Fns.Cos (Zenith);
      T := S - 1.0;
      return
        Value_Of
          (S
           - Dec (0, 18, 1670) * T
           - Dec (0, 28, 7500) * T * T
           - Dec (0, 8, 830) * T * T * T);
   end Airmass_Hardie;

   function Airmass_Rozenberg (Zenith : Real) return Result is
      C  : constant Result := Check (Zenith, Half_Pi, Zenith_Close'Access);
      Co : Real;
   begin
      if not C.Ok then
         return C;
      end if;
      Co := Fns.Cos (Zenith);
      return Value_Of (1.0 / (Co + Dec (0, 250) * Fns.Exp (-(11.0 * Co))));
   end Airmass_Rozenberg;

   function Airmass_Kasten_Young (Zenith : Real) return Result is
      C                     : constant Result :=
        Check (Zenith, Half_Pi, Zenith_Close'Access);
      Co, Z_Deg, Base, Term : Real;
   begin
      if not C.Ok then
         return C;
      end if;
      Co := Fns.Cos (Zenith);
      Z_Deg := Zenith * 180.0 / Pi_Real;
      Base := Dec (96, 799, 5000) - Z_Deg;
      Term := Fns.Exp (-(Dec (1, 6364) * Fns.Log (Base)));
      return Value_Of (1.0 / (Co + Dec (0, 5057, 2000) * Term));
   end Airmass_Kasten_Young;

   function Airmass_Young (Zenith : Real) return Result is
      C                    : constant Result :=
        Check (Zenith, Half_Pi, Zenith_Close'Access);
      Co, C2, C3, Num, Den : Real;
   begin
      if not C.Ok then
         return C;
      end if;
      Co := Fns.Cos (Zenith);
      C2 := Co * Co;
      C3 := C2 * Co;
      Num :=
        Dec (1, 24, 3200) * C2 + Dec (0, 1483, 8600) * Co + Dec (0, 96, 4670);
      Den :=
        C3
        + Dec (0, 1498, 6400) * C2
        + Dec (0, 102, 9630) * Co
        + Dec (0, 3, 397, 8000);
      return Value_Of (Num / Den);
   end Airmass_Young;

   function Airmass_Pickering (Zenith : Real) return Result is
      C                        : constant Result :=
        Check (Zenith, Half_Pi, Zenith_Close'Access);
      Z_Deg, H, H_Pow, Arg_Deg : Real;
   begin
      if not C.Ok then
         return C;
      end if;
      Z_Deg := Zenith * 180.0 / Pi_Real;
      H := Real'Max (90.0 - Z_Deg, 0.0);
      H_Pow :=
        (if H > 0.0 then Fns.Exp (Dec (1, 1000) * Fns.Log (H)) else 0.0);
      Arg_Deg := H + 244.0 / (165.0 + 47.0 * H_Pow);
      return Value_Of (1.0 / Fns.Sin (Arg_Deg * Pi_Real / 180.0));
   end Airmass_Pickering;

   function U_Unwrap (R : Result) return Real is
   begin
      if not R.Ok then
         raise Unc.Plain_Error with Message (R.Failure);
      end if;
      return R.Value;
   end U_Unwrap;

   U_N_Airmass_Plane_Parallel_1 : aliased constant String := "zenith";
   function Airmass_Plane_Parallel
     (Zenith : Unc.Measured; Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated
   is
      X : constant Real := U_Unwrap (Airmass_Plane_Parallel (Zenith.Value));
      C : constant Real := Fns.Cos (Zenith.Value);
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Airmass_Plane_Parallel_1'Access,
               0.0,
               Real (1.5707963267948966))],
           Plain_Value => X,
           Gradient    => [Fns.Sin (Zenith.Value) / (C * C)],
           Inputs      => [Zenith.Value],
           Std_Dev     => [Zenith.Std_Dev],
           Correlation => Correlation);
   end Airmass_Plane_Parallel;

   U_N_Airmass_Spherical_1 : aliased constant String := "zenith";
   U_N_Airmass_Spherical_2 : aliased constant String := "radius_ratio";
   function Airmass_Spherical
     (Zenith, Radius_Ratio : Unc.Measured;
      Correlation          : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X    : constant Real :=
        U_Unwrap (Airmass_Spherical (Zenith.Value, Radius_Ratio.Value));
      S    : constant Real := Fns.Sin (Zenith.Value);
      C    : constant Real := Fns.Cos (Zenith.Value);
      R    : constant Real := Radius_Ratio.Value;
      Root : constant Real := Fns.Sqrt ((R * C) * (R * C) + (2.0 * R + 1.0));
      W    : constant Real := R * C * C + 1.0;
      Dr   : constant Real :=
        (if C >= 0.0 then S * S / (Root * (W + C * Root)) else W / Root - C);
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Airmass_Spherical_1'Access, 0.0, Real (1.5707963267948966)),
              (U_N_Airmass_Spherical_2'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    => [R * X * S / Root, Dr],
           Inputs      => [Zenith.Value, Radius_Ratio.Value],
           Std_Dev     => [Zenith.Std_Dev, Radius_Ratio.Std_Dev],
           Correlation => Correlation);
   end Airmass_Spherical;

end Ricemath_Astro_Obs.Airmass;
