with Ada.Characters.Handling;
with Ada.Containers.Vectors;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Doc_Example;

package body Doc_Tests is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;

   Doc_Path : constant String := "../docs/ada.md";

   package Line_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);
   subtype Lines is Line_Vectors.Vector;

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Case_Type);

   function Read_Lines (Path : String) return Lines is
      File   : Ada.Text_IO.File_Type;
      Result : Lines;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (To_Unbounded_String (Ada.Text_IO.Get_Line (File)));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   function Find (Doc : Lines; Text : String) return Natural is
   begin
      for I in Doc.First_Index .. Doc.Last_Index loop
         if To_String (Doc (I)) = Text then
            return I;
         end if;
      end loop;
      return 0;
   end Find;

   --  Compare the block that follows the marker (a fence line, the lines,
   --  a fence line) with Expected. A fault names the line of docs/ada.md.
   procedure Compare_Block
     (Doc : Lines; Marker : String; Expected : Lines; What : String)
   is
      At_Marker : constant Natural := Find (Doc, Marker);
      First     : constant Natural := At_Marker + 2;
   begin
      Assert (At_Marker /= 0, "docs/ada.md has no line " & Marker);
      for K in 1 .. Natural (Expected.Length) loop
         declare
            Number : constant Natural := First + K - 1;
            Want   : constant String := To_String (Expected (K));
         begin
            Assert
              (Number <= Doc.Last_Index
               and then To_String (Doc (Number)) = Want,
               What & ": docs/ada.md line" & Number'Image & " differs from '"
               & Want & "'");
         end;
      end loop;
      Assert
        (First + Natural (Expected.Length) <= Doc.Last_Index
         and then
           To_String (Doc (First + Natural (Expected.Length))) = "```",
         What & ": docs/ada.md has extra lines after line"
         & Natural'Image (First + Natural (Expected.Length) - 1));
   end Compare_Block;

   Collected : Lines;

   procedure Collect (Line : String) is
   begin
      Collected.Append (To_Unbounded_String (Line));
   end Collect;

   procedure Test_Code (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Compare_Block
        (Read_Lines (Doc_Path),
         "<!-- example code of ada/examples/doc_example.adb -->",
         Read_Lines ("examples/doc_example.adb"),
         "example code");
   end Test_Code;

   procedure Test_Output (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Run is new Doc_Example.Run (Collect);
   begin
      Collected.Clear;
      Run;
      Assert (not Collected.Is_Empty, "the example wrote no line");
      Compare_Block
        (Read_Lines (Doc_Path),
         "<!-- expected output of ada/examples/example.adb -->",
         Collected,
         "example output");
   end Test_Output;

   --  Each public function of the spec files has a section in the document.
   procedure Test_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc    : constant Lines := Read_Lines (Doc_Path);
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
      Count  : Natural := 0;
   begin
      Ada.Directories.Start_Search (Search, "src", "ricemath_astro_obs-*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         for Spec_Line of Read_Lines (Ada.Directories.Full_Name (Item)) loop
            declare
               Text   : constant String := To_String (Spec_Line);
               Prefix : constant String := "   function ";
            begin
               if Text'Length > Prefix'Length
                 and then Text (Text'First .. Text'First + Prefix'Length - 1)
                          = Prefix
               then
                  declare
                     Rest : constant String :=
                       Text (Text'First + Prefix'Length .. Text'Last);
                     Stop : constant Natural :=
                       Ada.Strings.Fixed.Index (Rest, " ");
                     Name : constant String :=
                       (if Stop = 0 then Rest else Rest (Rest'First .. Stop - 1));
                  begin
                     Count := Count + 1;
                     Assert
                       (Find (Doc, "### `" & Name & "`") /= 0,
                        "docs/ada.md has no section for " & Name);
                  end;
               end if;
            end;
         end loop;
      end loop;
      Ada.Directories.End_Search (Search);
      Assert (Count > 40, "too few functions found in the spec files");
   end Test_Functions;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("docs/ada.md");
   end Name;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Code'Access, "example code equals ada/examples");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Output'Access, "example output equals the document");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Functions'Access, "each public function has a section");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Case_Type);
      return Result;
   end Suite;
end Doc_Tests;
