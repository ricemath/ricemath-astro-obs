with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Astro_Obs.Refraction
  with
    SPARK_Mode => Off
    --  Float arithmetic and float math functions.
is
   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Half_Pi_64 : constant Long_Float := 1.5707963267948966;
   Half_Pi    : constant Real := Real (Half_Pi_64);

   Apparent_Name : aliased constant String := "apparent_zenith";
   True_Name     : aliased constant String := "true_zenith";
   Index_Name    : aliased constant String := "index";
   Index_1_Name  : aliased constant String := "index_1";
   Index_2_Name  : aliased constant String := "index_2";
   A_Name        : aliased constant String := "a";
   B_Name        : aliased constant String := "b";
   Ratio_Name    : aliased constant String := "radius_ratio";

   Finite_Text   : aliased constant String := "must be finite";
   Zenith_Text   : aliased constant String :=
     "must be finite and in [0, pi/2]";
   Half_Text     : aliased constant String :=
     "must be finite, at least 0 and less than pi/2";
   Index_Text    : aliased constant String := "must be finite and at least 1";
   Positive_Text : aliased constant String :=
     "must be finite and greater than 0";
   Quarter_Text  : aliased constant String :=
     "must be at most a quarter of the largest value";
   Not_Finite    : aliased constant String :=
     "the result is not a finite value of the type";
   No_Ray_Text   : aliased constant String :=
     "no ray: the index times the sine of the zenith distance is above 1";
   No_Shell_Text : aliased constant String :=
     "no ray: the outgoing sine at the shell top is above 1";

   function Is_Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);

   function Fail (Name, Reason : Text) return Result
   is (Ok => False, Failure => Invalid (Name, Reason));

   function No_Value_Result (Reason : Text) return Result
   is (Ok => False, Failure => No_Value_Error (Reason));

   Passed : constant Result := (Ok => True, Value => 0.0);

   function Value_Of (V : Real) return Result is
   begin
      if Is_Finite (V) then
         return (Ok => True, Value => V);
      end if;
      return No_Value_Result (Not_Finite'Access);
   end Value_Of;

   function Sqrt_Complement (V : Real) return Real
   is (Fns.Sqrt ((1.0 - V) * (1.0 + V)));

   function Check_Zenith (Name : Text; Z : Real) return Result
   is (if not Is_Finite (Z)
       then Fail (Name, Finite_Text'Access)
       elsif Z >= 0.0 and then Z <= Half_Pi
       then Passed
       else Fail (Name, Zenith_Text'Access));

   function Check_Index (Name : Text; N : Real) return Result
   is (if not Is_Finite (N)
       then Fail (Name, Finite_Text'Access)
       elsif N >= 1.0
       then Passed
       else Fail (Name, Index_Text'Access));

   function Check_Ratio (V : Real) return Result
   is (if not Is_Finite (V) or else V <= 0.0
       then Fail (Ratio_Name'Access, Positive_Text'Access)
       elsif V <= Real'Last / 4.0
       then Passed
       else Fail (Ratio_Name'Access, Quarter_Text'Access));

   function Refraction_From_Apparent
     (Apparent_Zenith : Real; Index : Real) return Result
   is
      Zen     : constant Result :=
        Check_Zenith (Apparent_Name'Access, Apparent_Zenith);
      Idx     : constant Result := Check_Index (Index_Name'Access, Index);
      S, C, U : Real;
   begin
      if not Zen.Ok then
         return Zen;
      elsif not Idx.Ok then
         return Idx;
      end if;
      S := Fns.Sin (Apparent_Zenith);
      C := Fns.Cos (Apparent_Zenith);
      if S <= 0.0 or else Index <= 1.0 then
         return Passed;
      end if;
      U := Index * S;
      if U > 1.0 then
         return No_Value_Result (No_Ray_Text'Access);
      end if;
      return
        Value_Of
          (Fns.Arcsin
             (S
              * (Index - 1.0)
              * (Index + 1.0)
              / (Index * C + Sqrt_Complement (U))));
   end Refraction_From_Apparent;

   function Refraction_From_True
     (True_Zenith : Real; Index : Real) return Result
   is
      Zen                  : constant Result :=
        Check_Zenith (True_Name'Access, True_Zenith);
      Idx                  : constant Result :=
        Check_Index (Index_Name'Access, Index);
      S, C, V, Numer, Root : Real;
   begin
      if not Zen.Ok then
         return Zen;
      elsif not Idx.Ok then
         return Idx;
      end if;
      S := Fns.Sin (True_Zenith);
      if S <= 0.0 or else Index <= 1.0 then
         return Passed;
      end if;
      V := S / Index;
      Numer := V * (Index - 1.0) * (Index + 1.0);
      C := Fns.Cos (True_Zenith);
      if Index < 2.0 then
         Root := Fns.Sqrt ((Index - 1.0) * (Index + 1.0) + C * C);
      else
         Root := Index * Sqrt_Complement (V);
      end if;
      return Value_Of (Fns.Arcsin (Numer / (Root + C)));
   end Refraction_From_True;

   function Differential_Refraction
     (True_Zenith : Real; Index_1 : Real; Index_2 : Real) return Result
   is
      Zen                          : constant Result :=
        Check_Zenith (True_Name'Access, True_Zenith);
      One                          : constant Result :=
        Check_Index (Index_1_Name'Access, Index_1);
      Two                          : constant Result :=
        Check_Index (Index_2_Name'Access, Index_2);
      S, Gap, V1, V2, Numer, Denom : Real;
   begin
      if not Zen.Ok then
         return Zen;
      elsif not One.Ok then
         return One;
      elsif not Two.Ok then
         return Two;
      end if;
      S := Fns.Sin (True_Zenith);
      Gap := Index_2 - Index_1;
      if S <= 0.0 or else Gap = 0.0 then
         return Passed;
      end if;
      V1 := S / Index_1;
      V2 := S / Index_2;
      Numer := S * (Gap / (Index_1 * Index_2)) * (V1 + V2);
      Denom := V1 * Sqrt_Complement (V2) + V2 * Sqrt_Complement (V1);
      return Value_Of (Fns.Arcsin (Numer / Denom));
   end Differential_Refraction;

   function Refraction_Tan_Series
     (Apparent_Zenith : Real; A : Real; B : Real) return Result
   is
      T : Real;
   begin
      if not Is_Finite (Apparent_Zenith) then
         return Fail (Apparent_Name'Access, Finite_Text'Access);
      elsif Apparent_Zenith < 0.0 or else Apparent_Zenith >= Half_Pi then
         return Fail (Apparent_Name'Access, Half_Text'Access);
      elsif not Is_Finite (A) then
         return Fail (A_Name'Access, Finite_Text'Access);
      elsif not Is_Finite (B) then
         return Fail (B_Name'Access, Finite_Text'Access);
      end if;
      T := Fns.Tan (Apparent_Zenith);
      return Value_Of (T * (A + B * T * T));
   end Refraction_Tan_Series;

   function Refraction_Shell_From_Apparent
     (Apparent_Zenith : Real; Index : Real; Radius_Ratio : Real) return Result
   is
      Zen                          : constant Result :=
        Check_Zenith (Apparent_Name'Access, Apparent_Zenith);
      Idx                          : constant Result :=
        Check_Index (Index_Name'Access, Index);
      Rat                          : constant Result :=
        Check_Ratio (Radius_Ratio);
      S, Ratio, V, U, Numer, Denom : Real;
   begin
      if not Zen.Ok then
         return Zen;
      elsif not Idx.Ok then
         return Idx;
      elsif not Rat.Ok then
         return Rat;
      end if;
      S := Fns.Sin (Apparent_Zenith);
      Ratio := Radius_Ratio / (Radius_Ratio + 1.0);
      V := S * Ratio;
      if S <= 0.0 or else Index <= 1.0 then
         return Passed;
      end if;
      U := (Index * Ratio) * S;
      if U > 1.0 then
         return No_Value_Result (No_Shell_Text'Access);
      end if;
      Numer := ((Index - 1.0) * Ratio) * S * (1.0 + 1.0 / Index);
      Denom := Sqrt_Complement (V) + Sqrt_Complement (U) / Index;
      return Value_Of (Fns.Arcsin (Real'Min (Numer / Denom, 1.0)));
   end Refraction_Shell_From_Apparent;

   function Refraction_Shell_From_True
     (True_Zenith : Real; Index : Real; Radius_Ratio : Real) return Result
   is
      Zen : constant Result := Check_Zenith (True_Name'Access, True_Zenith);
      Idx : constant Result := Check_Index (Index_Name'Access, Index);
      Rat : constant Result := Check_Ratio (Radius_Ratio);
      Lo  : Real := 0.0;
      Hi  : Real := True_Zenith;
      Mid : Real;
      R   : Result;
   begin
      if not Zen.Ok then
         return Zen;
      elsif not Idx.Ok then
         return Idx;
      elsif not Rat.Ok then
         return Rat;
      elsif True_Zenith <= 0.0 or else Index <= 1.0 then
         return Passed;
      end if;
      for Step in 1 .. 200 loop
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

   function U_Unwrap (R : Result) return Real is
   begin
      if not R.Ok then
         raise Unc.Plain_Error with Message (R.Failure);
      end if;
      return R.Value;
   end U_Unwrap;

   U_N_Differential_Refraction_1 : aliased constant String := "true_zenith";
   U_N_Differential_Refraction_2 : aliased constant String := "index_1";
   U_N_Differential_Refraction_3 : aliased constant String := "index_2";
   function Differential_Refraction
     (True_Zenith, Index_1, Index_2 : Unc.Measured;
      Correlation                   : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated
   is
      X  : constant Real :=
        U_Unwrap
          (Differential_Refraction
             (True_Zenith.Value, Index_1.Value, Index_2.Value));
      S  : constant Real := Fns.Sin (True_Zenith.Value);
      C  : constant Real := Fns.Cos (True_Zenith.Value);
      function Root_Q (Index : Real) return Real
      is (if Index < 2.0
          then Fns.Sqrt ((Index - 1.0) * (Index + 1.0) + C * C)
          else Index * Fns.Sqrt ((1.0 - S / Index) * (1.0 + S / Index)));
      Q1 : constant Real := Root_Q (Index_1.Value);
      Q2 : constant Real := Root_Q (Index_2.Value);
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U_N_Differential_Refraction_1'Access,
               0.0,
               Real (1.5707963267948966)),
              (U_N_Differential_Refraction_2'Access, 1.0, Real'Last),
              (U_N_Differential_Refraction_3'Access, 1.0, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [C
              * (Index_2.Value - Index_1.Value)
              * (Index_1.Value + Index_2.Value)
              / ((Q1 + Q2) * Q1 * Q2),
              -S / (Index_1.Value * Q1),
              S / (Index_2.Value * Q2)],
           Inputs      => [True_Zenith.Value, Index_1.Value, Index_2.Value],
           Std_Dev     =>
             [True_Zenith.Std_Dev, Index_1.Std_Dev, Index_2.Std_Dev],
           Correlation => Correlation);
   end Differential_Refraction;

   use type Unc.Note_Kind;

   U2_Apparent : aliased constant String := "apparent_zenith";
   U2_True     : aliased constant String := "true_zenith";
   U2_Index    : aliased constant String := "index";
   U2_Ratio    : aliased constant String := "radius_ratio";
   U2_A        : aliased constant String := "a";
   U2_B        : aliased constant String := "b";

   function Zenith_Limit (Name : Text) return Unc.Limit
   is ((Name, 0.0, Real (1.5707963267948966)));

   function Index_Limit return Unc.Limit
   is ((U2_Index'Access, 1.0, Real'Last));

   function Sqrt_Complement (V : Real) return Real
   is (Fns.Sqrt ((1.0 - V) * (1.0 + V)));

   function Root_Q (Index, S, C : Real) return Real
   is (if Index < 2.0
       then Fns.Sqrt ((Index - 1.0) * (Index + 1.0) + C * C)
       else Index * Sqrt_Complement (S / Index));

   procedure Edge_Note (P : in out Unc.Propagated; Name : Text; Edge : Boolean)
   is
   begin
      if Edge and then P.Note = Unc.No_Note then
         P.Note := Unc.Near_Limit;
         P.Input := Name;
      end if;
   end Edge_Note;

   function Refraction_From_Apparent
     (Apparent_Zenith, Index : Unc.Measured;
      Correlation            : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap
          (Refraction_From_Apparent (Apparent_Zenith.Value, Index.Value));
      S : constant Real := Fns.Sin (Apparent_Zenith.Value);
      C : constant Real := Fns.Cos (Apparent_Zenith.Value);
      N : constant Real := Index.Value;
      R : constant Real := Sqrt_Complement (N * S);
      Edge : constant Real :=
        abs (N * C) * Apparent_Zenith.Std_Dev + abs S * Index.Std_Dev;
      P : Unc.Propagated :=
        Unc.Propagate
          (Limits      =>
             [Zenith_Limit (U2_Apparent'Access), Index_Limit],
           Plain_Value => X,
           Gradient    => [(N - 1.0) * (N + 1.0) / (R * (N * C + R)), S / R],
           Inputs      => [Apparent_Zenith.Value, N],
           Std_Dev     => [Apparent_Zenith.Std_Dev, Index.Std_Dev],
           Correlation => Correlation);
   begin
      Edge_Note (P, U2_Apparent'Access, N * S + 2.0 * Edge > 1.0);
      return P;
   end Refraction_From_Apparent;

   function Refraction_From_True
     (True_Zenith, Index : Unc.Measured;
      Correlation        : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Refraction_From_True (True_Zenith.Value, Index.Value));
      S : constant Real := Fns.Sin (True_Zenith.Value);
      C : constant Real := Fns.Cos (True_Zenith.Value);
      N : constant Real := Index.Value;
      Q : constant Real := Root_Q (N, S, C);
   begin
      return
        Unc.Propagate
          (Limits      => [Zenith_Limit (U2_True'Access), Index_Limit],
           Plain_Value => X,
           Gradient    => [(N - 1.0) * (N + 1.0) / (Q * (Q + C)), S / (N * Q)],
           Inputs      => [True_Zenith.Value, N],
           Std_Dev     => [True_Zenith.Std_Dev, Index.Std_Dev],
           Correlation => Correlation);
   end Refraction_From_True;

   function Refraction_Tan_Series
     (Apparent_Zenith, A, B : Unc.Measured;
      Correlation           : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated
   is
      X  : constant Real :=
        U_Unwrap
          (Refraction_Tan_Series
             (Apparent_Zenith.Value, A.Value, B.Value));
      T  : constant Real := Fns.Tan (Apparent_Zenith.Value);
      T2 : constant Real := T * T;
   begin
      return
        Unc.Propagate
          (Limits      =>
             [Zenith_Limit (U2_Apparent'Access),
              (U2_A'Access, -Real'Last, Real'Last),
              (U2_B'Access, -Real'Last, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [(1.0 + T2) * (A.Value + 3.0 * B.Value * T2), T, T * T2],
           Inputs      => [Apparent_Zenith.Value, A.Value, B.Value],
           Std_Dev     => [Apparent_Zenith.Std_Dev, A.Std_Dev, B.Std_Dev],
           Correlation => Correlation);
   end Refraction_Tan_Series;

   function Refraction_Shell_From_Apparent
     (Apparent_Zenith, Index, Radius_Ratio : Unc.Measured;
      Correlation                          : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated
   is
      X   : constant Real :=
        U_Unwrap
          (Refraction_Shell_From_Apparent
             (Apparent_Zenith.Value, Index.Value, Radius_Ratio.Value));
      Z   : constant Real := Apparent_Zenith.Value;
      N   : constant Real := Index.Value;
      K   : constant Real := Radius_Ratio.Value;
      S   : constant Real := Fns.Sin (Z);
      C   : constant Real := Fns.Cos (Z);
      Rho : constant Real := K / (K + 1.0);
      Vv  : constant Real := S * Rho;
      A   : constant Real := Sqrt_Complement (N * Vv);
      B   : constant Real := Sqrt_Complement (Vv);
      Cb  : constant Real := (N - 1.0) * (N + 1.0);
      Br  : constant Real := Cb / (A * B * (N * B + A));
      K1  : constant Real := (K + 1.0) * (K + 1.0);
      Sd_U : constant Real :=
        abs (N * Rho * C) * Apparent_Zenith.Std_Dev
        + abs (Rho * S) * Index.Std_Dev
        + abs (N * S / K1) * Radius_Ratio.Std_Dev;
      P   : Unc.Propagated :=
        Unc.Propagate
          (Limits      =>
             [Zenith_Limit (U2_Apparent'Access),
              Index_Limit,
              (U2_Ratio'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    => [Rho * C * Br, Vv / A, S / K1 * Br],
           Inputs      => [Z, N, K],
           Std_Dev     =>
             [Apparent_Zenith.Std_Dev, Index.Std_Dev, Radius_Ratio.Std_Dev],
           Correlation => Correlation);
   begin
      Edge_Note (P, U2_Apparent'Access, N * Rho * S + 2.0 * Sd_U > 1.0);
      return P;
   end Refraction_Shell_From_Apparent;

   function Refraction_Shell_From_True
     (True_Zenith, Index, Radius_Ratio : Unc.Measured;
      Correlation                      : Unc.Matrix := Unc.Identity (3))
      return Unc.Propagated
   is
      X   : constant Real :=
        U_Unwrap
          (Refraction_Shell_From_True
             (True_Zenith.Value, Index.Value, Radius_Ratio.Value));
      N   : constant Real := Index.Value;
      K   : constant Real := Radius_Ratio.Value;
      Za  : constant Real := True_Zenith.Value - X;
      S   : constant Real := Fns.Sin (Za);
      C   : constant Real := Fns.Cos (Za);
      Rho : constant Real := K / (K + 1.0);
      Vv  : constant Real := S * Rho;
      A   : constant Real := Sqrt_Complement (N * Vv);
      B   : constant Real := Sqrt_Complement (Vv);
      Cb  : constant Real := (N - 1.0) * (N + 1.0);
      Nb  : constant Real := N * B + A;
      W   : constant Real := Rho * C * Cb / (B * Nb);
      Den : constant Real := A + W;
      K1  : constant Real := (K + 1.0) * (K + 1.0);
      G   : constant Unc.Real_Array (1 .. 3) :=
        [W / Den, Vv / Den, S / K1 * Cb / (B * Nb) / Den];
      E   : constant Unc.Real_Array (1 .. 3) :=
        [N * Rho * C * (1.0 - G (1)),
         Rho * S - N * Rho * C * G (2),
         N * S / K1 - N * Rho * C * G (3)];
      Sd_U : constant Real :=
        abs E (1) * True_Zenith.Std_Dev
        + abs E (2) * Index.Std_Dev
        + abs E (3) * Radius_Ratio.Std_Dev;
      P   : Unc.Propagated :=
        Unc.Propagate
          (Limits      =>
             [Zenith_Limit (U2_True'Access),
              Index_Limit,
              (U2_Ratio'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    => G,
           Inputs      => [True_Zenith.Value, N, K],
           Std_Dev     =>
             [True_Zenith.Std_Dev, Index.Std_Dev, Radius_Ratio.Std_Dev],
           Correlation => Correlation);
   begin
      Edge_Note (P, U2_True'Access, N * Rho * S + 2.0 * Sd_U > 1.0);
      return P;
   end Refraction_Shell_From_True;

end Ricemath_Astro_Obs.Refraction;
