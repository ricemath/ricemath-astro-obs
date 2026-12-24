--  Checks the Measured overloads of Seeing against the reference table.
--  Usage: uncertain_conformance <path to uncertain_reference.tsv>
with Ada.Command_Line;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with Uncertain_Seeing;

procedure Uncertain_Conformance is
   package S renames Uncertain_Seeing;
   use S.Unc;

   Failures : Natural := 0;
   Rows     : Natural := 0;

   procedure Check (Ok : Boolean; What : String) is
   begin
      if not Ok then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAIL: " & What);
      end if;
   end Check;

   function Near (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0E-12 * Long_Float'Max (abs B, 1.0E-300));

   function Fields (Line : String) return Real_Array is
      --  Columns 3 .. 18 of the tab-separated line; blank ones are skipped.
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

   procedure Row (Name : String; Line : String) is
      F  : constant Real_Array := Fields (Line);
      N  : constant Positive := (if Name = "seeing_fwhm_power" then 3
                                 elsif Name = "seeing_fwhm_fried" then 2
                                 else 1);
      V  : constant Real_Array (1 .. N) := F (1 .. N);
      G  : constant Real_Array (1 .. N) := F (9 .. 8 + N);
      P1 : Propagated (N);
      Sd : Long_Float := 0.0;
   begin
      Rows := Rows + 1;
      for I in 1 .. N loop
         Sd := Sd + G (I) * G (I);
      end loop;
      Sd := Ada.Numerics.Long_Elementary_Functions.Sqrt (Sd);
      if Name = "dawes_limit" then
         P1 := (S.Dawes_Limit (Make (V (1), 1.0)));
      elsif Name = "seeing_fwhm_fried" then
         P1 := (S.Seeing_Fwhm_Fried (Make (V (1), 1.0), Make (V (2), 1.0)));
      else
         P1 :=
           (S.Seeing_Fwhm_Power
              (Make (V (1), 1.0), Make (V (2), 1.0), Make (V (3), 1.0)));
      end if;
      for I in 1 .. N loop
         Check (Near (P1.Gradient (I), G (I)), Name & " gradient");
      end loop;
      Check (Near (P1.Std_Dev, Sd), Name & " std_dev");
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
         if Tab > 0 and then Line (Line'First) /= '#' then
            declare
               Name : constant String := Line (Line'First .. Tab - 1);
            begin
               if Name = "dawes_limit"
                 or else Name = "seeing_fwhm_fried"
                 or else Name = "seeing_fwhm_power"
               then
                  Row (Name, Line);
               end if;
            end;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Check (Rows = 6, "row count");

   --  Plain literal calls resolve without qualification.
   declare
      use S;
      R : constant Result := Dawes_Limit (100.0);
      Q : constant Result := Dawes_Limit (-1.0);
   begin
      Check (R.Ok and then not Q.Ok, "plain literal calls");
      --  The value of the measured form has the bits of the plain form.
      Check
        (Dawes_Limit (Make (100.0, 1.0)).Value = R.Value, "value bits");
   end;

   --  Edge cases: exact input, bad deviation, near_limit, plain error.
   declare
      P : constant Propagated := S.Dawes_Limit (Exact (100.0));
   begin
      Check (P.Std_Dev = 0.0, "exact gives zero deviation");
      Check (Image (P) = "", "exact has no note");
   end;
   begin
      declare
         M : constant Measured := Make (1.0, -1.0);
      begin
         Check (M.Value = 0.0, "unreachable");
      end;
   exception
      when Bad_Std_Dev =>
         Check (True, "bad std_dev");
   end;
   declare
      P : constant Propagated := S.Dawes_Limit (Make (1.0, 0.6));
   begin
      Check (Image (P) = "near_limit: aperture", "near_limit image");
   end;
   begin
      declare
         P : constant Propagated := S.Dawes_Limit (Exact (-1.0));
      begin
         Check (P.Value = 0.0, "unreachable");
      end;
   exception
      when Plain_Error =>
         Check (True, "plain error");
   end;

   if Failures = 0 then
      Ada.Text_IO.Put_Line ("CONFORMANCE OK");
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Uncertain_Conformance;
