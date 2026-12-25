--  Checks the Measured overloads of the first half of the Ada uncertainty
--  forms (Chapman, Horizon, Snr) against the reference table.
--  Usage: uncertain_first_half <path to uncertain_reference.tsv>
with Ada.Command_Line;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with Uncertain_First_Half;

procedure Uncertain_First_Half_Main is
   package U renames Uncertain_First_Half;
   --  Each package has its own Unc instance; Out_Rec holds a result of any.
   package CU renames U.Chapman.Unc;
   package SU renames U.Snr.Unc;
   package HU renames U.Horizon.Unc;
   use type CU.Note_Kind;
   use type SU.Note_Kind;
   use type HU.Note_Kind;
   type Vec is array (Positive range <>) of Long_Float;
   type Out_Rec (N : Positive) is record
      Value, Std_Dev : Long_Float;
      Gradient       : Vec (1 .. N);
      Note           : String (1 .. 40) := [others => ' '];
      Last           : Natural := 0;
   end record;
   function Pack (V, S : Long_Float; G : Vec; Img : String) return Out_Rec is
      R : Out_Rec (G'Length);
   begin
      R.Value := V;
      R.Std_Dev := S;
      R.Gradient := G;
      R.Last := Img'Length;
      R.Note (1 .. Img'Length) := Img;
      return R;
   end Pack;
   function Conv (P : CU.Propagated) return Out_Rec
   is (Pack (P.Value, P.Std_Dev, Vec (P.Gradient), CU.Image (P)));
   function Conv (P : SU.Propagated) return Out_Rec
   is (Pack (P.Value, P.Std_Dev, Vec (P.Gradient), SU.Image (P)));
   package Fns renames Ada.Numerics.Long_Elementary_Functions;

   Failures : Natural := 0;
   Rows     : Natural := 0;

   procedure Check (Ok : Boolean; What : String) is
   begin
      if not Ok then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAIL: " & What);
      end if;
   end Check;

   function Near (A, B : Long_Float; Tol : Long_Float := 1.0E-12) return Boolean
   is (abs (A - B) <= Tol * Long_Float'Max (abs B, 1.0E-300));

   function Fields (Line : String) return Vec is
      R     : Vec (1 .. 16) := [others => 0.0];
      Col   : Natural := 1;
      First : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT or else I = Line'Last then
            declare
               Last : constant Natural :=
                 (if Line (I) = ASCII.HT then I - 1 else I);
            begin
               if Col >= 3 and then Col <= 18 and then Last >= First then
                  R (Col - 2) := Long_Float'Value (Line (First .. Last));
               end if;
            end;
            Col := Col + 1;
            First := I + 1;
         end if;
      end loop;
      return R;
   end Fields;

   function Count (Name : String) return Natural
   is (if Name = "airmass_exponential" then 2
       elsif Name = "exposure_time" or else Name = "limiting_source_rate"
       then 6
       elsif Name = "exposure_time_ccd"
         or else Name = "limiting_source_rate_ccd"
       then 8
       else 0);

   function Cm (V : Vec; I : Positive) return CU.Measured
   is (CU.Make (V (I), 1.0));
   function Sm (V : Vec; I : Positive) return SU.Measured
   is (SU.Make (V (I), 1.0));

   function Call (Name : String; V : Vec; C : Vec; Corr : Boolean)
      return Out_Rec
   is
      N  : constant Positive := Count (Name);
      Cs : CU.Matrix (1 .. 2, 1 .. 2) := CU.Identity (2);
      Ss : SU.Matrix (1 .. N, 1 .. N) := SU.Identity (N);
   begin
      if Corr then
         Cs (1, 2) := C (1);
         Cs (2, 1) := C (1);
         Ss (1, 2) := C (1);
         Ss (2, 1) := C (1);
      end if;
      if Name = "airmass_exponential" then
         return
           Conv
             (U.Chapman.Airmass_Exponential (Cm (V, 1), Cm (V, 2), Cs));
      elsif Name = "exposure_time" then
         return
           Conv
             (U.Snr.Exposure_Time
                (Sm (V, 1), Sm (V, 2), Sm (V, 3), Sm (V, 4), Sm (V, 5),
                 Sm (V, 6), Ss));
      elsif Name = "limiting_source_rate" then
         return
           Conv
             (U.Snr.Limiting_Source_Rate
                (Sm (V, 1), Sm (V, 2), Sm (V, 3), Sm (V, 4), Sm (V, 5),
                 Sm (V, 6), Ss));
      elsif Name = "exposure_time_ccd" then
         return
           Conv
             (U.Snr.Exposure_Time_Ccd
                (Sm (V, 1), Sm (V, 2), Sm (V, 3), Sm (V, 4), Sm (V, 5),
                 Sm (V, 6), Sm (V, 7), Sm (V, 8), Ss));
      end if;
      return
        Conv
          (U.Snr.Limiting_Source_Rate_Ccd
             (Sm (V, 1), Sm (V, 2), Sm (V, 3), Sm (V, 4), Sm (V, 5),
              Sm (V, 6), Sm (V, 7), Sm (V, 8), Ss));
   end Call;

   procedure Row (Name : String; Line : String) is
      N  : constant Natural := Count (Name);
      F  : constant Vec := Fields (Line);
      V  : constant Vec (1 .. N) := F (1 .. N);
      G  : constant Vec (1 .. N) := F (9 .. 8 + N);
      Sd : Long_Float := 0.0;
      Sc : Long_Float;
   begin
      Rows := Rows + 1;
      for I in 1 .. N loop
         Sd := Sd + G (I) * G (I);
      end loop;
      Sc := Sd + 2.0 * 0.5 * G (1) * G (2);
      Sd := Fns.Sqrt (Sd);
      declare
         P : constant Out_Rec := Call (Name, V, [0.0], False);
      begin
         for I in 1 .. N loop
            Check (Near (P.Gradient (I), G (I), 1.0E-9), Name & " gradient" & Integer'Image (I) & Long_Float'Image (P.Gradient (I)) & Long_Float'Image (G (I)));
         end loop;
         Check (Near (P.Std_Dev, Sd, 1.0E-9), Name & " std_dev");
      end;
      --  One correlated case: r(1,2) = 0.5, from the reference gradient.
      declare
         P : constant Out_Rec := Call (Name, V, [0.5], True);
      begin
         Check (Near (P.Std_Dev, Fns.Sqrt (Sc), 1.0E-9), Name & " correlated");
      end;
   end Row;

   File : Ada.Text_IO.File_Type;
begin
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Ada.Command_Line.Argument (1));
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
         Tab  : Natural := 0;
      begin
         for I in Line'Range loop
            if Line (I) = ASCII.HT then
               Tab := I;
               exit;
            end if;
         end loop;
         if Tab > 0 and then Line (Line'First) /= '#'
           and then Count (Line (Line'First .. Tab - 1)) > 0
         then
            Row (Line (Line'First .. Tab - 1), Line);
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Check (Rows = 13, "row count");

   --  The value of each uncertain call has the bits of the plain call.
   declare
      A : constant CU.Propagated :=
        U.Chapman.Airmass_Exponential
          (CU.Make (0.5, 0.01), CU.Make (758.0, 1.0));
      B : constant U.Chapman.Result :=
        U.Chapman.Airmass_Exponential (0.5, 758.0);
      C : constant SU.Propagated :=
        U.Snr.Exposure_Time
          (SU.Make (10.0, 0.1), SU.Make (100.0, 1.0), SU.Make (5.0, 0.05),
           SU.Make (0.1, 0.001), SU.Make (10.0, 0.1), SU.Make (25.0, 0.25));
      D : constant U.Snr.Result :=
        U.Snr.Exposure_Time (10.0, 100.0, 5.0, 0.1, 10.0, 25.0);
      E : constant HU.Propagated :=
        U.Horizon.Hour_Angle_At_Zenith_Distance
          (HU.Make (1.0, 0.001), HU.Make (0.2, 0.001), HU.Make (0.5, 0.001));
      F : constant U.Horizon.Result :=
        U.Horizon.Hour_Angle_At_Zenith_Distance (1.0, 0.2, 0.5);
   begin
      Check (B.Ok and then A.Value = B.Value, "airmass value bits");
      Check (D.Ok and then C.Value = D.Value, "exposure value bits");
      Check (F.Ok and then E.Value = F.Value, "hour angle value bits");
      Check
        (A.Note = CU.No_Note and then C.Note = SU.No_Note,
         "no note inside the limits");
   end;

   --  Seam: the zenith limit of the airmass is a near_limit case.
   declare
      P : constant CU.Propagated :=
        U.Chapman.Airmass_Exponential
          (CU.Make (1.5707963267948966, 0.01), CU.Make (758.0, 1.0));
   begin
      Check (CU.Image (P) = "near_limit: zenith", "airmass seam note");
   end;

   --  Near limit: an input within 2 standard deviations of its limit.
   declare
      P : constant SU.Propagated :=
        U.Snr.Exposure_Time
          (SU.Make (1.0, 0.6), SU.Make (100.0, 1.0), SU.Make (5.0, 0.05),
           SU.Make (0.1, 0.001), SU.Make (10.0, 0.1), SU.Make (25.0, 0.25));
   begin
      Check (SU.Image (P) = "near_limit: snr", "exposure near_limit note");
   end;

   --  Hour angle: gradient against central differences, and the edge note.
   declare
      X0 : constant Vec (1 .. 3) := [1.0, 0.2, 0.5];
      P  : constant HU.Propagated :=
        U.Horizon.Hour_Angle_At_Zenith_Distance
          (HU.Make (X0 (1), 0.001), HU.Make (X0 (2), 0.001),
           HU.Make (X0 (3), 0.001));
      H  : constant Long_Float := 1.0E-6;
      function At_Point (I : Positive; D : Long_Float) return Long_Float is
         X : Vec (1 .. 3) := X0;
         R : U.Horizon.Result;
      begin
         X (I) := X (I) + D;
         R := U.Horizon.Hour_Angle_At_Zenith_Distance (X (1), X (2), X (3));
         return R.Value;
      end At_Point;
   begin
      for I in 1 .. 3 loop
         Check
           (abs (P.Gradient (I)
                 - (At_Point (I, H) - At_Point (I, -H)) / (2.0 * H))
            <= 1.0E-6,
            "hour angle gradient" & Integer'Image (I));
      end loop;
      Check (P.Note = HU.No_Note, "hour angle no note");
      declare
         Q : constant HU.Propagated :=
           U.Horizon.Hour_Angle_At_Zenith_Distance
             (HU.Make (0.31, 0.2), HU.Make (0.2, 0.001), HU.Make (0.5, 0.001));
      begin
         Check (HU.Image (Q) = "near_limit: zenith", "hour angle edge note");
      end;
   end;

   if Failures = 0 then
      Ada.Text_IO.Put_Line ("FIRST HALF OK");
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Uncertain_First_Half_Main;
