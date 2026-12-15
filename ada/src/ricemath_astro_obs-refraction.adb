with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Astro_Obs.Refraction
  with SPARK_Mode => Off
is
   --  Float arithmetic and elementary math functions require SPARK Off.
   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Half_Pi       : constant Real := Real (3.141592653589793 / 2.0);
   Finite_Text   : aliased constant String := "must be finite";
   Zenith_Text   : aliased constant String :=
     "must be finite and in [0, pi/2]";
   Series_Text   : aliased constant String :=
     "must be finite, at least 0 and less than pi/2";
   Index_Text    : aliased constant String :=
     "must be finite and at least 1";
   Positive_Text : aliased constant String :=
     "must be finite and greater than 0";
   Quarter_Text  : aliased constant String :=
     "must be at most a quarter of the largest value";
   Ray_Text      : aliased constant String :=
     "no ray: the index times the sine of the zenith distance is above 1";
   Shell_Text    : aliased constant String :=
     "no ray: the outgoing sine at the shell top is above 1";
   Not_Finite    : aliased constant String :=
     "the result is not a finite value of the type";
   Apparent_Name : aliased constant String := "apparent_zenith";
   True_Name     : aliased constant String := "true_zenith";
   Index_Name    : aliased constant String := "index";
   Index_1_Name  : aliased constant String := "index_1";
   Index_2_Name  : aliased constant String := "index_2";
   A_Name        : aliased constant String := "a";
   B_Name        : aliased constant String := "b";
   Ratio_Name    : aliased constant String := "radius_ratio";

   function Is_Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);

   function Fail (Name, Reason : Text) return Result
   is (Ok => False, Failure => Invalid (Name, Reason));

   function No_Ray (Reason : Text) return Result
   is (Ok => False, Failure => No_Value_Error (Reason));

   function Value_Of (V : Real) return Result
   is (if Is_Finite (V)
       then (Ok => True, Value => V)
       else (Ok => False, Failure => No_Value_Error (Not_Finite'Access)));

   --  asin of a value above 1 in size is a NaN in Rust: it has no value.
   function Asin_Of (V : Real) return Result
   is (if V = V and then abs V <= 1.0
       then Value_Of (Fns.Arcsin (V))
       else (Ok => False,
             Failure => No_Value_Error (Not_Finite'Access)));

   function Sqrt_Complement (V : Real) return Real
   is (Fns.Sqrt ((1.0 - V) * (1.0 + V)));

   --  The check of a zenith: Bad is the first failure, else Ok.
   function Check_Zenith (Name : Text; Z : Real) return Result is
   begin
      if not Is_Finite (Z) then
         return Fail (Name, Finite_Text'Access);
      elsif not (Z >= 0.0 and then Z <= Half_Pi) then
         return Fail (Name, Zenith_Text'Access);
      end if;
      return (Ok => True, Value => 0.0);
   end Check_Zenith;

   function Check_Index (Name : Text; N : Real) return Result is
   begin
      if not Is_Finite (N) then
         return Fail (Name, Finite_Text'Access);
      elsif N < 1.0 then
         return Fail (Name, Index_Text'Access);
      end if;
      return (Ok => True, Value => 0.0);
   end Check_Index;

   function Check_Ratio (R : Real) return Result is
   begin
      if not (Is_Finite (R) and then R > 0.0) then
         return Fail (Ratio_Name'Access, Positive_Text'Access);
      elsif not (R <= Real'Last / 4.0) then
         return Fail (Ratio_Name'Access, Quarter_Text'Access);
      end if;
      return (Ok => True, Value => 0.0);
   end Check_Ratio;

   function Refraction_From_Apparent
     (Apparent_Zenith : Real; Index : Real) return Result
   is
      Z : constant Result :=
        Check_Zenith (Apparent_Name'Access, Apparent_Zenith);
      N : constant Result := Check_Index (Index_Name'Access, Index);
      S, C, U : Real;
   begin
      if not Z.Ok then
         return Z;
      elsif not N.Ok then
         return N;
      end if;
      S := Fns.Sin (Apparent_Zenith);
      C := Fns.Cos (Apparent_Zenith);
      if S <= 0.0 or else Index <= 1.0 then
         return (Ok => True, Value => 0.0);
      end if;
      U := Index * S;
      if U > 1.0 then
         return No_Ray (Ray_Text'Access);
      end if;
      return
        Asin_Of
          (S * (Index - 1.0) * (Index + 1.0)
           / (Index * C + Sqrt_Complement (U)));
   end Refraction_From_Apparent;

   function Refraction_From_True
     (True_Zenith : Real; Index : Real) return Result
   is
      Z : constant Result := Check_Zenith (True_Name'Access, True_Zenith);
      N : constant Result := Check_Index (Index_Name'Access, Index);
      S, V, Numer, C, Root : Real;
   begin
      if not Z.Ok then
         return Z;
      elsif not N.Ok then
         return N;
      end if;
      S := Fns.Sin (True_Zenith);
      if S <= 0.0 or else Index <= 1.0 then
         return (Ok => True, Value => 0.0);
      end if;
      V := S / Index;
      Numer := V * (Index - 1.0) * (Index + 1.0);
      C := Fns.Cos (True_Zenith);
      Root :=
        (if Index < 2.0
         then Fns.Sqrt ((Index - 1.0) * (Index + 1.0) + C * C)
         else Index * Sqrt_Complement (V));
      return Asin_Of (Numer / (Root + C));
   end Refraction_From_True;

   function Differential_Refraction
     (True_Zenith : Real; Index_1 : Real; Index_2 : Real) return Result
   is
      Z  : constant Result := Check_Zenith (True_Name'Access, True_Zenith);
      N1 : constant Result := Check_Index (Index_1_Name'Access, Index_1);
      N2 : constant Result := Check_Index (Index_2_Name'Access, Index_2);
      S, Gap, V1, V2 : Real;
   begin
      if not Z.Ok then
         return Z;
      elsif not N1.Ok then
         return N1;
      elsif not N2.Ok then
         return N2;
      end if;
      S := Fns.Sin (True_Zenith);
      Gap := Index_2 - Index_1;
      if S <= 0.0 or else Gap = 0.0 then
         return (Ok => True, Value => 0.0);
      end if;
      V1 := S / Index_1;
      V2 := S / Index_2;
      return
        Asin_Of
          (S * (Gap / (Index_1 * Index_2)) * (V1 + V2)
           / (V1 * Sqrt_Complement (V2) + V2 * Sqrt_Complement (V1)));
   end Differential_Refraction;

   function Refraction_Tan_Series
     (Apparent_Zenith : Real; A : Real; B : Real) return Result
   is
      T : Real;
   begin
      if not Is_Finite (Apparent_Zenith) then
         return Fail (Apparent_Name'Access, Finite_Text'Access);
      elsif not (Apparent_Zenith >= 0.0 and then Apparent_Zenith < Half_Pi)
      then
         return Fail (Apparent_Name'Access, Series_Text'Access);
      elsif not Is_Finite (A) then
         return Fail (A_Name'Access, Finite_Text'Access);
      elsif not Is_Finite (B) then
         return Fail (B_Name'Access, Finite_Text'Access);
      end if;
      T := Fns.Tan (Apparent_Zenith);
      return Value_Of (T * (A + B * T * T));
   end Refraction_Tan_Series;

   function Refraction_Shell_From_Apparent
     (Apparent_Zenith : Real; Index : Real; Radius_Ratio : Real)
      return Result
   is
      Z : constant Result :=
        Check_Zenith (Apparent_Name'Access, Apparent_Zenith);
      N : constant Result := Check_Index (Index_Name'Access, Index);
      R : constant Result := Check_Ratio (Radius_Ratio);
      S, Ratio, V, U, Numer, Denom : Real;
   begin
      if not Z.Ok then
         return Z;
      elsif not N.Ok then
         return N;
      elsif not R.Ok then
         return R;
      end if;
      S := Fns.Sin (Apparent_Zenith);
      Ratio := Radius_Ratio / (Radius_Ratio + 1.0);
      V := S * Ratio;
      if S <= 0.0 or else Index <= 1.0 then
         return (Ok => True, Value => 0.0);
      end if;
      U := (Index * Ratio) * S;
      if U > 1.0 then
         return No_Ray (Shell_Text'Access);
      end if;
      Numer := ((Index - 1.0) * Ratio) * S * (1.0 + 1.0 / Index);
      Denom := Sqrt_Complement (V) + Sqrt_Complement (U) / Index;
      return Asin_Of (Real'Min (Numer / Denom, 1.0));
   end Refraction_Shell_From_Apparent;

   function Refraction_Shell_From_True
     (True_Zenith : Real; Index : Real; Radius_Ratio : Real) return Result
   is
      Z : constant Result := Check_Zenith (True_Name'Access, True_Zenith);
      N : constant Result := Check_Index (Index_Name'Access, Index);
      R : constant Result := Check_Ratio (Radius_Ratio);
      Lo : Real := 0.0;
      Hi : Real := True_Zenith;
      Mid : Real;
   begin
      if not Z.Ok then
         return Z;
      elsif not N.Ok then
         return N;
      elsif not R.Ok then
         return R;
      elsif True_Zenith <= 0.0 or else Index <= 1.0 then
         return (Ok => True, Value => 0.0);
      end if;
      for Step in 1 .. 200 loop
         Mid := Lo + (Hi - Lo) * 0.5;
         exit when Mid <= Lo or else Mid >= Hi;
         declare
            Q : constant Result :=
              Refraction_Shell_From_Apparent (Mid, Index, Radius_Ratio);
         begin
            if Q.Ok and then Mid + Q.Value <= True_Zenith then
               Lo := Mid;
            else
               Hi := Mid;
            end if;
         end;
      end loop;
      return Value_Of (True_Zenith - Lo);
   end Refraction_Shell_From_True;
end Ricemath_Astro_Obs.Refraction;
