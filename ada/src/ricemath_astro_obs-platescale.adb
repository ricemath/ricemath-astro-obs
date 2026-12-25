with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Astro_Obs.Platescale
  with SPARK_Mode => Off
is
   --  Float arithmetic and elementary math functions require SPARK Off.
   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Pi_64         : constant Long_Float := 3.141592653589793;
   Airy_64       : constant Long_Float := 1.2196698912665045;
   Pi            : constant Real := Real (Pi_64);
   Half_Pi       : constant Real := Real (Pi_64 / 2.0);
   Airy          : constant Real := Real (Airy_64);
   Finite_Text   : aliased constant String := "must be finite";
   Positive_Text : aliased constant String :=
     "must be finite and greater than 0";
   Size_Text     : aliased constant String := "must be nonnegative";
   Angle_Text    : aliased constant String := "must be in [0, pi)";
   Half_Text     : aliased constant String :=
     "must be finite and less than pi/2 in size";
   Sine_Text     : aliased constant String :=
     "the sine of the diffraction angle exceeds one";
   Not_Finite    : aliased constant String :=
     "the result is not a finite value of the type";
   Focal_Name    : aliased constant String := "focal_length";
   Size_Name     : aliased constant String := "size";
   Angle_Name    : aliased constant String := "angle";
   Offset_Name   : aliased constant String := "offset";
   Wave_Name     : aliased constant String := "wavelength";
   Aperture_Name : aliased constant String := "aperture";

   function Is_Finite (V : Real) return Boolean
   is (V = V and then abs V <= Real'Last);

   function Fail (Name, Reason : Text) return Result
   is (Ok => False, Failure => Invalid (Name, Reason));

   function Value_Of (V : Real) return Result
   is (if Is_Finite (V)
       then (Ok => True, Value => V)
       else (Ok => False, Failure => No_Value_Error (Not_Finite'Access)));

   function Positive (V : Real) return Boolean
   is (Is_Finite (V) and then V > 0.0);

   function Plate_Scale (Focal_Length : Real) return Result
   is (if not Positive (Focal_Length)
       then Fail (Focal_Name'Access, Positive_Text'Access)
       else Value_Of (1.0 / Focal_Length));

   function Angular_Size (Size : Real; Focal_Length : Real) return Result is
   begin
      if not Is_Finite (Size) then
         return Fail (Size_Name'Access, Finite_Text'Access);
      elsif Size < 0.0 then
         return Fail (Size_Name'Access, Size_Text'Access);
      elsif not Positive (Focal_Length) then
         return Fail (Focal_Name'Access, Positive_Text'Access);
      end if;
      return
        Value_Of (2.0 * Fns.Arctan (Size / (Focal_Length + Focal_Length)));
   end Angular_Size;

   function Size_From_Angle (Angle : Real; Focal_Length : Real) return Result
   is
   begin
      if not Is_Finite (Angle) then
         return Fail (Angle_Name'Access, Finite_Text'Access);
      elsif not (Angle >= 0.0 and then Angle < Pi) then
         return Fail (Angle_Name'Access, Angle_Text'Access);
      elsif not Positive (Focal_Length) then
         return Fail (Focal_Name'Access, Positive_Text'Access);
      end if;
      return Value_Of (2.0 * Focal_Length * Fns.Tan (Angle * 0.5));
   end Size_From_Angle;

   function Focal_Plane_Angle
     (Offset : Real; Focal_Length : Real) return Result is
   begin
      if not Is_Finite (Offset) then
         return Fail (Offset_Name'Access, Finite_Text'Access);
      elsif not Positive (Focal_Length) then
         return Fail (Focal_Name'Access, Positive_Text'Access);
      end if;
      return Value_Of (Fns.Arctan (Offset, Focal_Length));
   end Focal_Plane_Angle;

   function Focal_Plane_Offset
     (Angle : Real; Focal_Length : Real) return Result is
   begin
      if not (Is_Finite (Angle) and then abs Angle < Half_Pi) then
         return Fail (Angle_Name'Access, Half_Text'Access);
      elsif not Positive (Focal_Length) then
         return Fail (Focal_Name'Access, Positive_Text'Access);
      end if;
      return Value_Of (Focal_Length * Fns.Tan (Angle));
   end Focal_Plane_Offset;

   function Diffraction_Limit
     (Wavelength : Real; Aperture : Real) return Result
   is
      Sine : Real;
   begin
      if not Positive (Wavelength) then
         return Fail (Wave_Name'Access, Positive_Text'Access);
      elsif not Positive (Aperture) then
         return Fail (Aperture_Name'Access, Positive_Text'Access);
      end if;
      Sine := Airy * (Wavelength / Aperture);
      if Sine > 1.0 then
         return (Ok => False, Failure => No_Value_Error (Sine_Text'Access));
      end if;
      return Value_Of (Fns.Arcsin (Sine));
   end Diffraction_Limit;
   U2_10_1 : aliased constant String := "focal_length";
   function Plate_Scale
     (Focal_Length : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (1))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Plate_Scale (Focal_Length.Value));
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U2_10_1'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [-1.0 / (Focal_Length.Value * Focal_Length.Value)],
           Inputs      =>
             [Focal_Length.Value],
           Std_Dev     =>
             [Focal_Length.Std_Dev],
           Correlation => Correlation);
   end Plate_Scale;

   U2_11_1 : aliased constant String := "angle";
   U2_11_2 : aliased constant String := "focal_length";
   function Size_From_Angle
     (Angle, Focal_Length : Unc.Measured;
      Correlation : Unc.Matrix := Unc.Identity (2))
      return Unc.Propagated
   is
      X : constant Real :=
        U_Unwrap (Size_From_Angle (Angle.Value, Focal_Length.Value));
      T : constant Real := Fns.Tan (Angle.Value * 0.5);
   begin
      return
        Unc.Propagate
          (Limits      =>
             [(U2_11_1'Access, 0.0, Pi),
              (U2_11_2'Access, 0.0, Real'Last)],
           Plain_Value => X,
           Gradient    =>
             [Focal_Length.Value * (1.0 + T * T),
              2.0 * T],
           Inputs      =>
             [Angle.Value,
              Focal_Length.Value],
           Std_Dev     =>
             [Angle.Std_Dev,
              Focal_Length.Std_Dev],
           Correlation => Correlation);
   end Size_From_Angle;

end Ricemath_Astro_Obs.Platescale;
