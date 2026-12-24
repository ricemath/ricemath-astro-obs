with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Astro_Obs.Uncertainty
  with SPARK_Mode => Off
is
   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Tol : constant Real := 1.0E-12;

   function Good_Dev (S : Real) return Boolean
   is (S = S and then S >= 0.0 and then S <= Real'Last);

   function Make (Value, Std_Dev : Real) return Measured is
   begin
      if not Good_Dev (Std_Dev) then
         raise Bad_Std_Dev with "std_dev is negative, infinite or NaN";
      end if;
      return (Value => Value, Std_Dev => Std_Dev);
   end Make;

   function Image (P : Propagated) return String
   is (case P.Note is
         when No_Note    => "",
         when Near_Limit =>
           (if P.Input = null
            then "near_limit"
            else "near_limit: " & P.Input.all));

   function Identity (N : Positive) return Matrix is
      R : Matrix (1 .. N, 1 .. N) := [others => [others => 0.0]];
   begin
      for I in 1 .. N loop
         R (I, I) := 1.0;
      end loop;
      return R;
   end Identity;

   procedure Check_Correlation (R : Matrix) is
      N     : constant Positive := R'Length (1);
      L     : Matrix (1 .. N, 1 .. N) := [others => [others => 0.0]];
      D     : Real;
      S     : Real;
      Pivot : Real;
   begin
      for I in 1 .. N loop
         if R (I, I) /= 1.0 then
            raise Bad_Correlation
              with "correlation matrix has a diagonal other than 1";
         end if;
         for J in 1 .. I - 1 loop
            if not (R (I, J) = R (I, J) and then abs R (I, J) <= Real'Last)
              or else R (I, J) /= R (J, I)
            then
               raise Bad_Correlation
                 with "correlation matrix is not symmetric";
            end if;
            if abs R (I, J) > 1.0 + Tol then
               raise Bad_Correlation
                 with "correlation matrix is not positive semidefinite";
            end if;
         end loop;
      end loop;
      for J in 1 .. N loop
         D := R (J, J);
         for K in 1 .. J - 1 loop
            D := D - L (J, K) * L (J, K);
         end loop;
         if D < -Tol then
            raise Bad_Correlation
              with "correlation matrix is not positive semidefinite";
         end if;
         Pivot := (if D > Tol then Fns.Sqrt (D) else 0.0);
         L (J, J) := Pivot;
         for I in J + 1 .. N loop
            S := R (I, J);
            for K in 1 .. J - 1 loop
               S := S - L (I, K) * L (J, K);
            end loop;
            if Pivot > 0.0 then
               L (I, J) := S / Pivot;
            elsif abs S > 1.0E-9 then
               raise Bad_Correlation
                 with "correlation matrix is not positive semidefinite";
            end if;
         end loop;
      end loop;
   end Check_Correlation;

   function Propagate
     (Limits      : Limit_Array;
      Plain_Value : Real;
      Gradient    : Real_Array;
      Inputs      : Real_Array;
      Std_Dev     : Real_Array;
      Correlation : Matrix) return Propagated
   is
      N   : constant Positive := Gradient'Length;
      Var : Real := 0.0;
      Sd  : Real;
      Res : Propagated (N);
   begin
      for I in 1 .. N loop
         if not Good_Dev (Std_Dev (I)) then
            raise Bad_Std_Dev
              with
                "std_dev of input `"
                & Limits (I).Name.all
                & "` is negative, infinite or NaN";
         end if;
      end loop;
      Check_Correlation (Correlation);
      for I in 1 .. N loop
         if not (Gradient (I) = Gradient (I)
                 and then abs Gradient (I) <= Real'Last)
         then
            raise Unavailable_Value with "a derivative is not finite";
         end if;
      end loop;
      for I in 1 .. N loop
         for J in 1 .. N loop
            Var :=
              Var
              + Gradient (I)
                * Gradient (J)
                * Std_Dev (I)
                * Std_Dev (J)
                * Correlation (I, J);
         end loop;
      end loop;
      Sd := Fns.Sqrt (Real'Max (Var, 0.0));
      if not (Sd = Sd and then Sd <= Real'Last) then
         raise Unavailable_Value with "the standard deviation is not finite";
      end if;
      Res.Value := Plain_Value;
      Res.Std_Dev := Sd;
      Res.Gradient := Gradient;
      for I in 1 .. N loop
         if Inputs (I) - 2.0 * Std_Dev (I) < Limits (I).Low
           or else Inputs (I) + 2.0 * Std_Dev (I) > Limits (I).High
         then
            Res.Note := Near_Limit;
            Res.Input := Limits (I).Name;
            exit;
         end if;
      end loop;
      return Res;
   end Propagate;
end Ricemath_Astro_Obs.Uncertainty;
