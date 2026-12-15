with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Astro_Obs.Refraction
  with SPARK_Mode => Off
is
   --  Float arithmetic and elementary functions require SPARK Off.
   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);
   C64           : constant Long_Float := 1.5707963267948966;
   Half_Pi       : constant Real := Real (C64);
   Apparent_Name : aliased constant String := "apparent_zenith";
   True_Name     : aliased constant String := "true_zenith";
   Index_Name    : aliased constant String := "index";
   Index_1_Name  : aliased constant String := "index_1";
   Index_2_Name  : aliased constant String := "index_2";
   Ratio_Name    : aliased constant String := "radius_ratio";
   A_Name        : aliased constant String := "a";
   B_Name        : aliased constant String := "b";
   Finite_Text   : aliased constant String := "must be finite";
   Zenith_Text   : aliased constant String :=
     "must be finite and in [0, pi/2]";
   Open_Text     : aliased constant String :=
     "must be finite, at least 0 and less than pi/2";
   Index_Text    : aliased constant String := "must be finite and at least 1";
   Positive_Text : aliased constant String :=
     "must be finite and greater than 0";
   Quarter_Text  : aliased constant String :=
     "must be at most a quarter of the largest value";
   Ray_Text      : aliased constant String :=
     "no ray: the index times the sine of the zenith distance is above 1";
   Shell_Text    : aliased constant String :=
     "no ray: the outgoing sine at the shell top is above 1";
   Result_Text   : aliased constant String :=
     "the result is not a finite value of the type";
   function Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);
   function Value_Of (V : Real) return Result
   is (if Finite (V)
       then (True, V)
       else (False, No_Value_Error (Result_Text'Access)));
   function Complement (V : Real) return Real
   is (Fns.Sqrt ((1.0 - V) * (1.0 + V)));
   function Check
     (Name : Text; V, Lo, Hi : Real; Why : Text; Open_End : Boolean := False)
      return Error
   is (if not Finite (V)
       then Invalid (Name, Finite_Text'Access)
       elsif V < Lo or else V > Hi or else (Open_End and then V = Hi)
       then Invalid (Name, Why)
       else (Kind => None));
   function Inputs (Name : Text; Z, N : Real) return Error is
      E : constant Error := Check (Name, Z, 0.0, Half_Pi, Zenith_Text'Access);
   begin
      return
        (if E.Kind /= None
         then E
         else Check (Index_Name'Access, N, 1.0, Real'Last, Index_Text'Access));
   end Inputs;
   function Shell_Inputs (Name : Text; Z, N, R : Real) return Error is
      E : constant Error := Inputs (Name, Z, N);
   begin
      if E.Kind /= None then
         return E;
      elsif not (Finite (R) and then R > 0.0) then
         return Invalid (Ratio_Name'Access, Positive_Text'Access);
      elsif R > Real'Last / 4.0 then
         return Invalid (Ratio_Name'Access, Quarter_Text'Access);
      end if;
      return (Kind => None);
   end Shell_Inputs;
   function Refraction_From_Apparent
     (Apparent_Zenith, Index : Real) return Result
   is
      E                     : constant Error :=
        Inputs (Apparent_Name'Access, Apparent_Zenith, Index);
      S, C, U, Numer, Denom : Real;
   begin
      if E.Kind /= None then
         return (False, E);
      end if;
      S := Fns.Sin (Apparent_Zenith);
      C := Fns.Cos (Apparent_Zenith);
      if S <= 0.0 or else Index <= 1.0 then
         return (True, 0.0);
      end if;
      U := Index * S;
      if U > 1.0 then
         return (False, No_Value_Error (Ray_Text'Access));
      end if;
      Numer := S * (Index - 1.0) * (Index + 1.0);
      Denom := Index * C + Complement (U);
      return Value_Of (Fns.Arcsin (Numer / Denom));
   end Refraction_From_Apparent;
   function Refraction_From_True (True_Zenith, Index : Real) return Result is
      E                    : constant Error :=
        Inputs (True_Name'Access, True_Zenith, Index);
      S, V, Numer, C, Root : Real;
   begin
      if E.Kind /= None then
         return (False, E);
      end if;
      S := Fns.Sin (True_Zenith);
      if S <= 0.0 or else Index <= 1.0 then
         return (True, 0.0);
      end if;
      V := S / Index;
      Numer := V * (Index - 1.0) * (Index + 1.0);
      C := Fns.Cos (True_Zenith);
      Root :=
        (if Index < 2.0
         then Fns.Sqrt ((Index - 1.0) * (Index + 1.0) + C * C)
         else Index * Complement (V));
      return Value_Of (Fns.Arcsin (Numer / (Root + C)));
   end Refraction_From_True;
   function Differential_Refraction
     (True_Zenith, Index_1, Index_2 : Real) return Result
   is
      E                            : Error :=
        Check
          (True_Name'Access, True_Zenith, 0.0, Half_Pi, Zenith_Text'Access);
      S, Gap, V1, V2, Numer, Denom : Real;
   begin
      if E.Kind /= None then
         return (False, E);
      end if;
      E :=
        Check
          (Index_1_Name'Access, Index_1, 1.0, Real'Last, Index_Text'Access);
      if E.Kind /= None then
         return (False, E);
      end if;
      E :=
        Check
          (Index_2_Name'Access, Index_2, 1.0, Real'Last, Index_Text'Access);
      if E.Kind /= None then
         return (False, E);
      end if;
      S := Fns.Sin (True_Zenith);
      Gap := Index_2 - Index_1;
      if S <= 0.0 or else Gap = 0.0 then
         return (True, 0.0);
      end if;
      V1 := S / Index_1;
      V2 := S / Index_2;
      Numer := S * (Gap / (Index_1 * Index_2)) * (V1 + V2);
      Denom := V1 * Complement (V2) + V2 * Complement (V1);
      return Value_Of (Fns.Arcsin (Numer / Denom));
   end Differential_Refraction;
   function Refraction_Tan_Series (Apparent_Zenith, A, B : Real) return Result
   is
      E : constant Error :=
        Check
          (Apparent_Name'Access,
           Apparent_Zenith,
           0.0,
           Half_Pi,
           Open_Text'Access,
           True);
      T : Real;
   begin
      if E.Kind /= None then
         return (False, E);
      end if;
      if not Finite (A) then
         return (False, Invalid (A_Name'Access, Finite_Text'Access));
      elsif not Finite (B) then
         return (False, Invalid (B_Name'Access, Finite_Text'Access));
      end if;
      T := Fns.Tan (Apparent_Zenith);
      return Value_Of (T * (A + B * T * T));
   end Refraction_Tan_Series;
   function Refraction_Shell_From_Apparent
     (Apparent_Zenith, Index, Radius_Ratio : Real) return Result
   is
      E                            : constant Error :=
        Shell_Inputs
          (Apparent_Name'Access, Apparent_Zenith, Index, Radius_Ratio);
      S, Ratio, V, U, Numer, Denom : Real;
   begin
      if E.Kind /= None then
         return (False, E);
      end if;
      S := Fns.Sin (Apparent_Zenith);
      Ratio := Radius_Ratio / (Radius_Ratio + 1.0);
      V := S * Ratio;
      if S <= 0.0 or else Index <= 1.0 then
         return (True, 0.0);
      end if;
      U := (Index * Ratio) * S;
      if U > 1.0 then
         return (False, No_Value_Error (Shell_Text'Access));
      end if;
      Numer := ((Index - 1.0) * Ratio) * S * (1.0 + 1.0 / Index);
      Denom := Complement (V) + Complement (U) / Index;
      return Value_Of (Fns.Arcsin (Real'Min (Numer / Denom, 1.0)));
   end Refraction_Shell_From_Apparent;
   function Refraction_Shell_From_True
     (True_Zenith, Index, Radius_Ratio : Real) return Result
   is
      E   : constant Error :=
        Shell_Inputs (True_Name'Access, True_Zenith, Index, Radius_Ratio);
      Lo  : Real := 0.0;
      Hi  : Real := True_Zenith;
      Mid : Real;
      R   : Result;
   begin
      if E.Kind /= None then
         return (False, E);
      end if;
      if True_Zenith <= 0.0 or else Index <= 1.0 then
         return (True, 0.0);
      end if;
      for I in 1 .. 200 loop
         Mid := Lo + (Hi - Lo) * 0.5;
         exit when Mid <= Lo or else Mid >= Hi;
         R := Refraction_Shell_From_Apparent (Mid, Index, Radius_Ratio);
         if R.Ok and then Mid + R.Value <= True_Zenith then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      return Value_Of (True_Zenith - Lo);
   end Refraction_Shell_From_True;
end Ricemath_Astro_Obs.Refraction;
