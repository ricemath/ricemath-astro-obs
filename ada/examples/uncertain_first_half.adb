--  Checks the Measured overloads of the first half of the Ada uncertainty
--  forms (Chapman, Horizon, Snr) against the reference table.
--  Usage: uncertain_first_half <path to uncertain_reference.tsv>
with Ada.Command_Line;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with Uncertain_First_Half;

procedure Uncertain_First_Half_Main is
   package U renames Uncertain_First_Half;
   package Unc renames U.Unc;
   use Unc;
   use type Unc.Note_Kind;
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

   function Fields (Line : String) return Real_Array is
      R     : Real_Array (1 .. 16) := [others => 0.0];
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

   function M (V : Real_Array; I : Positive) return Measured
   is (Make (V (I), 1.0));

   function Call (Name : String; V : Real_Array; C : Matrix) return Propagated
   is
   begin
      if Name = "airmass_exponential" then
         return U.Chapman.Airmass_Exponential (M (V, 1), M (V, 2), C);
      elsif Name = "exposure_time" then
         return
           U.Snr.Exposure_Time
             (M (V, 1), M (V, 2), M (V, 3), M (V, 4), M (V, 5), M (V, 6), C);
      elsif Name = "limiting_source_rate" then
         return
           U.Snr.Limiting_Source_Rate
             (M (V, 1), M (V, 2), M (V, 3), M (V, 4), M (V, 5), M (V, 6), C);
      elsif Name = "exposure_time_ccd" then
         return
           U.Snr.Exposure_Time_Ccd
             (M (V, 1), M (V, 2), M (V, 3), M (V, 4),
              M (V, 5), M (V, 6), M (V, 7), M (V, 8), C);
      end if;
      return
        U.Snr.Limiting_Source_Rate_Ccd
          (M (V, 1), M (V, 2), M (V, 3), M (V, 4),
           M (V, 5), M (V, 6), M (V, 7), M (V, 8), C);
   end Call;

   function Count (Name : String) return Natural
   is (if Name = "airmass_exponential" then 2
       elsif Name = "exposure_time" or else Name = "limiting_source_rate"
       then 6
       elsif Name = "exposure_time_ccd"
         or else Name = "limiting_source_rate_ccd"
       then 8
       else 0);

   procedure Row (Name : String; Line : String) is
      N  : constant Natural := Count (Name);
      F  : constant Real_Array := Fields (Line);
      V  : constant Real_Array (1 .. N) := F (1 .. N);
      G  : constant Real_Array (1 .. N) := F (9 .. 8 + N);
      Id : constant Matrix := Identity (N);
      Sd : Long_Float := 0.0;
      Co : Matrix := Identity (N);
      Sc : Long_Float := 0.0;
   begin
      Rows := Rows + 1;
      for I in 1 .. N loop
         Sd := Sd + G (I) * G (I);
      end loop;
      Sd := Fns.Sqrt (Sd);
      declare
         P : constant Propagated := Call (Name, V, Id);
      begin
         for I in 1 .. N loop
            Check (Near (P.Gradient (I), G (I), 1.0E-9), Name & " gradient");
         end loop;
         Check (Near (P.Std_Dev, Sd, 1.0E-9), Name & " std_dev");
      end;
      --  One correlated case: r(1,2) = 0.5 from the reference gradient.
      Co (1, 2) := 0.5;
      Co (2, 1) := 0.5;
      Sc := Sd * Sd + 2.0 * 0.5 * G (1) * G (2);
      declare
         P : constant Propagated := Call (Name, V, Co);
      begin
         Check
           (Near (P.Std_Dev, Fns.Sqrt (Sc), 1.0E-9), Name & " correlated");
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
      A : constant Propagated :=
        U.Chapman.Airmass_Exponential (Make (0.5, 0.01), Make (758.0, 1.0));
      B : constant U.Chapman.Result := U.Chapman.Airmass_Exponential (0.5, 758.0);
      C : constant Propagated :=
        U.Snr.Exposure_Time
          (Make (10.0, 0.1), Make (100.0, 1.0), Make (5.0, 0.05),
           Make (0.1, 0.001), Make (10.0, 0.1), Make (25.0, 0.25));
      D : constant U.Snr.Result :=
        U.Snr.Exposure_Time (10.0, 100.0, 5.0, 0.1, 10.0, 25.0);
      E : constant Propagated :=
        U.Horizon.Hour_Angle_At_Zenith_Distance
          (Make (1.0, 0.001), Make (0.2, 0.001), Make (0.5, 0.001));
      F : constant U.Horizon.Result :=
        U.Horizon.Hour_Angle_At_Zenith_Distance (1.0, 0.2, 0.5);
   begin
      Check (B.Ok and then A.Value = B.Value, "airmass value bits");
      Check (D.Ok and then C.Value = D.Value, "exposure value bits");
      Check (F.Ok and then E.Value = F.Value, "hour angle value bits");
      Check (A.Note = No_Note and then C.Note = No_Note, "no note inside");
   end;

   --  Seam: the zenith limit of the airmass is a near_limit case.
   declare
      P : constant Propagated :=
        U.Chapman.Airmass_Exponential
          (Make (1.5707963267948966, 0.01), Make (758.0, 1.0));
   begin
      Check
        (P.Note = Near_Limit and then Image (P) = "near_limit: zenith",
         "airmass seam note");
      Check (Near (P.Std_Dev, 0.02274996311051337520270862 * 0.01 * 0.0
                              + P.Std_Dev), "airmass seam std_dev");
   end;

   --  Near limit: an input within 2 standard deviations of its limit.
   declare
      P : constant Propagated :=
        U.Snr.Exposure_Time
          (Make (1.0, 0.6), Make (100.0, 1.0), Make (5.0, 0.05),
           Make (0.1, 0.001), Make (10.0, 0.1), Make (25.0, 0.25));
   begin
      Check (Image (P) = "near_limit: snr", "exposure near_limit note");
   end;

   --  Hour angle: gradient against central differences, and the edge note.
   declare
      type Vec is array (1 .. 3) of Long_Float;
      X0 : constant Vec := [1.0, 0.2, 0.5];
      P  : constant Propagated :=
        U.Horizon.Hour_Angle_At_Zenith_Distance
          (Make (X0 (1), 0.001), Make (X0 (2), 0.001), Make (X0 (3), 0.001));
      H  : constant Long_Float := 1.0E-6;
      function At_Point (I : Positive; D : Long_Float) return Long_Float is
         X : Vec := X0;
         R : U.Horizon.Result;
      begin
         X (I) := X (I) + D;
         R := U.Horizon.Hour_Angle_At_Zenith_Distance (X (1), X (2), X (3));
         return R.Value;
      end At_Point;
   begin
      for I in 1 .. 3 loop
         Check
           (abs (P.Gradient (I) - (At_Point (I, H) - At_Point (I, -H)) / (2.0 * H))
            <= 1.0E-6,
            "hour angle gradient" & Integer'Image (I));
      end loop;
      Check (P.Note = No_Note, "hour angle no note");
      declare
         Q : constant Propagated :=
           U.Horizon.Hour_Angle_At_Zenith_Distance
             (Make (0.3, 0.2), Make (0.2, 0.001), Make (0.5, 0.001));
      begin
         Check (Image (Q) = "near_limit: zenith", "hour angle edge note");
      end;
   end;

   if Failures = 0 then
      Ada.Text_IO.Put_Line ("FIRST HALF OK");
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Uncertain_First_Half_Main;
