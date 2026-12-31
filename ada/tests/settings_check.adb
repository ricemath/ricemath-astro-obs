--  Checks the settings of the Ada package against the answers of the Rust
--  crate for the cases of tools/settings_cases/cases.tsv (no expected value
--  is typed here). Usage: settings_check <cases.tsv> <settings_results.tsv>

with Ada.Characters.Latin_1;
with Ada.Command_Line;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;
with Settings_Check_FD;
with Ricemath_Astro_Obs.Settings;

procedure Settings_Check is
   use Ada.Strings.Unbounded;
   use Ricemath_Astro_Obs.Settings;
   use type Interfaces.Unsigned_64;

   package FD renames Settings_Check_FD;

   function To_Bits is new
     Ada.Unchecked_Conversion (Real, Interfaces.Unsigned_64);
   function To_Real is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Real);

   HT       : constant Character := Ada.Characters.Latin_1.HT;
   Failures : Natural := 0;

   function Image (Value : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (Value), Ada.Strings.Left));

   function Unescape (Text : String) return String is
      Result : Unbounded_String;
      I      : Positive := Text'First;
   begin
      while I <= Text'Last loop
         if Text (I) = '\' and then I < Text'Last then
            I := I + 1;
            case Text (I) is
               when 'n'    =>
                  Append (Result, Ada.Characters.Latin_1.LF);

               when 't'    =>
                  Append (Result, HT);

               when 'r'    =>
                  Append (Result, Ada.Characters.Latin_1.CR);

               when others =>
                  Append (Result, Text (I));
            end case;
         else
            Append (Result, Text (I));
         end if;
         I := I + 1;
      end loop;
      return To_String (Result);
   end Unescape;

   function Hex (Value : Interfaces.Unsigned_64) return String is
      Digits_Text : constant String := "0123456789abcdef";
      Left        : Interfaces.Unsigned_64 := Value;
      Text        : String (1 .. 16);
   begin
      for I in reverse Text'Range loop
         Text (I) := Digits_Text (Digits_Text'First + Natural (Left and 15));
         Left := Left / 16;
      end loop;
      return Text;
   end Hex;

   function Field (Line : String; Number : Positive) return String is
      First : Positive := Line'First;
      Count : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = HT then
            if Count = Number then
               return Line (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return (if Count = Number then Line (First .. Line'Last) else "");
   end Field;

   procedure Check (Name, Got, Want : String) is
   begin
      if Got /= Want then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line
           ("FAIL " & Name & ": got " & Got & ", Rust " & Want);
      end if;
   end Check;

   function Show (Item : Settings_Record; Result : Config_Result) return String
   is
   begin
      if Result.Ok then
         return "ok" & HT & Image (Result.Count) & HT & Fingerprint_Hex (Item);
      end if;
      return
        "err"
        & HT
        & Kind_Name (Result.Failure.Kind)
        & HT
        & Image (Result.Failure.Line)
        & HT
        & Image (Result.Failure.Start)
        & HT
        & Image (Result.Failure.Stop);
   end Show;

   procedure Run_Case (Line, Want : String) is
      Item   : Settings_Record := Default;
      Result : Config_Result;
      Mode   : constant String := Field (Line, 1);
      Rest   : constant String :=
        Line (Line'First + Mode'Length + 1 .. Line'Last);
   begin
      if Mode = "yaml" then
         Apply_Yaml (Item, Unescape (Rest), Result);
      elsif Mode = "env" then
         Apply_Env_Text (Item, Unescape (Rest), Result);
      elsif Mode = "set" then
         Set (Item, Field (Rest, 1), Real'Value (Field (Rest, 2)), Result);
         if Result.Ok then
            Result := (Ok => True, Count => 1);
         end if;
      else
         Set_Named (Item, Field (Rest, 1), Field (Rest, 2), Result);
      end if;
      Check (Line, Show (Item, Result), Want);
      if Mode = "named" and then Result.Ok then
         declare
            Name : Unbounded_String;
         begin
            Get_Named (Item, Field (Rest, 1), Name, Result);
            Check
              ("named lookup succeeded", Boolean'Image (Result.Ok), "TRUE");
            Check ("named lookup", To_String (Name), Field (Rest, 2));
            if Result.Ok then
               Check ("named lookup count", Image (Result.Count), "0");
            end if;
         end;
      end if;
      if not Result.Ok then
         Check
           ("unchanged after " & Line,
            Fingerprint_Hex (Item),
            Fingerprint_Hex (Default));
      end if;
   end Run_Case;

   function Row (Rows : Unbounded_String; Name : String) return String is
      Text  : constant String := To_String (Rows);
      Start : constant Natural :=
        Ada.Strings.Fixed.Index (Text, Ada.Characters.Latin_1.LF & Name & HT);
   begin
      if Start = 0 then
         return "";
      end if;
      declare
         First : constant Positive := Start + Name'Length + 2;
         Stop  : constant Natural :=
           Ada.Strings.Fixed.Index
             (Text, String'[Ada.Characters.Latin_1.LF], First);
      begin
         return Text (First .. (if Stop = 0 then Text'Last else Stop - 1));
      end;
   end Row;

   Cases        : Ada.Text_IO.File_Type;
   Answers      : Ada.Text_IO.File_Type;
   Rows         : Unbounded_String;
   Answer_Lines : Unbounded_String;
begin
   Ada.Text_IO.Open
     (Cases, Ada.Text_IO.In_File, Ada.Command_Line.Argument (1));
   Ada.Text_IO.Open
     (Answers, Ada.Text_IO.In_File, Ada.Command_Line.Argument (2));
   while not Ada.Text_IO.End_Of_File (Answers) loop
      Append
        (Answer_Lines,
         Ada.Text_IO.Get_Line (Answers) & Ada.Characters.Latin_1.LF);
   end loop;
   Rows :=
     To_Unbounded_String
       (Ada.Characters.Latin_1.LF & To_String (Answer_Lines));
   Check
     ("fingerprint of the defaults",
      Fingerprint_Hex (Default),
      Row (Rows, "default"));
   declare
      Text : constant String := To_String (Answer_Lines);
      Pos  : Positive := Text'First;
      Stop : Natural;

      function Next_Answer return String is
      begin
         Stop :=
           Ada.Strings.Fixed.Index
             (Text, String'[Ada.Characters.Latin_1.LF], Pos);
         return Line : constant String := Text (Pos .. Stop - 1) do
            Pos := Stop + 1;
         end return;
      end Next_Answer;

      Skip : constant String := Next_Answer;
   begin
      while not Ada.Text_IO.End_Of_File (Cases) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (Cases);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Run_Case (Line, Next_Answer);
            end if;
         end;
      end loop;
      Check ("skipped header", Skip (Skip'First .. Skip'First + 6), "default");
   end;
   declare
      Item          : Settings_Record := Default;
      Result        : Config_Result;
      Plain         : constant FD.Result := FD.AB_Magnitude (2.0);
      Default_Value : constant Value_Result := AB_Magnitude_With (Item, 2.0);
   begin
      Check
        ("AB default is the plain call",
         Hex (To_Bits (Default_Value.Value)),
         Hex (To_Bits (Plain.Value)));
      Check ("plain row", Hex (To_Bits (Plain.Value)), Row (Rows, "plain"));
      Set (Item, "ab_zero_point", 48.5, Result);
      declare
         Changed : constant Real := AB_Magnitude_With (Item, 2.0).Value;
         Want    : constant Real :=
           To_Real
             (Interfaces.Unsigned_64'Value
                ("16#" & Row (Rows, "with_changed") & "#"));
      begin
         if abs (Changed - Want) > 1.0E-12 then
            Failures := Failures + 1;
            Ada.Text_IO.Put_Line ("FAIL changed AB magnitude");
         end if;
      end;
   end;
   --  Given a numeric or unknown key, named lookup reports Unknown_Key
   --  and clears a previous output without changing the settings.
   declare
      type Keys is array (Positive range <>) of Unbounded_String;
      Invalid_Keys : constant Keys :=
        [To_Unbounded_String ("ab_zero_point"),
         To_Unbounded_String ("no_such_key"),
         Null_Unbounded_String];
   begin
      for Key of Invalid_Keys loop
         declare
            Item   : constant Settings_Record := Default;
            Name   : Unbounded_String := To_Unbounded_String ("previous");
            Result : Config_Result;
         begin
            Get_Named (Item, To_String (Key), Name, Result);
            Check ("invalid named key", Boolean'Image (Result.Ok), "FALSE");
            if not Result.Ok then
               Check
                 ("named error kind",
                  Kind_Name (Result.Failure.Kind),
                  "UnknownKey");
               Check ("named error line", Image (Result.Failure.Line), "0");
            end if;
            Check ("named error output", To_String (Name), "");
         end;
      end loop;
   end;
   if Failures > 0 then
      Ada.Text_IO.Put_Line (Image (Failures) & " failures");
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   else
      Ada.Text_IO.Put_Line ("settings: all cases equal the Rust answers");
   end if;
end Settings_Check;
