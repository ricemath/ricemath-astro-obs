with Ada.Directories;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Astro_Obs.Ozone;

--  Given the ozone reference files, when each row is replayed, then values
--  are within 16 eps of the scale and errors name the same input.
package body Ozone_Tests is
   use AUnit.Assertions;
   use Ricemath_Astro_Obs;

   package Oz32 is new Ricemath_Astro_Obs.Ozone (Float);
   package Oz64 is new Ricemath_Astro_Obs.Ozone (Long_Float);

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding function Name (T : Case_Type) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Case_Type);

   type Fields is array (1 .. 9) of Ada.Strings.Unbounded.Unbounded_String;

   function Fixture (Name : String) return String
   is (if Ada.Directories.Exists ("../tests/data/" & Name)
       then "../tests/data/" & Name
       else "tests/data/" & Name);

   procedure Split (Line : String; Row : out Fields; Count : out Natural) is
      Start : Positive := Line'First;
   begin
      Count := 0;
      for I in Line'First .. Line'Last + 1 loop
         if I > Line'Last or else Line (I) = ASCII.HT then
            Count := Count + 1;
            Row (Count) :=
              Ada.Strings.Unbounded.To_Unbounded_String (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
   end Split;

   function Text (Row : Fields; I : Positive) return String
   is (Ada.Strings.Unbounded.To_String (Row (I)));

   function Number (S : String) return Long_Float is
   begin
      if S = "inf" then
         return Long_Float'Last * 2.0;
      elsif S = "-inf" then
         return -(Long_Float'Last * 2.0);
      elsif S = "nan" then
         declare
            Zero : constant Long_Float := Long_Float'Value ("0.0");
         begin
            return Zero / Zero;
         end;
      end if;
      return Long_Float'Value (S);
   end Number;

   generic
      type Real is digits <>;
      with package Oz is new Ricemath_Astro_Obs.Ozone (Real);
   function Replay (File : String) return Natural;
   --  Returns the number of rows replayed. Asserts on every row.

   function Replay (File : String) return Natural is
      Input : Ada.Text_IO.File_Type;
      Row   : Fields;
      Count : Natural;
      Rows  : Natural := 0;
      Head  : Boolean := True;

      function One (S : String) return Real is (Real (Number (S)));

      function List (S : String) return Oz.Real_Array is
         N : Natural := 1;
      begin
         for C of S loop
            if C = ',' then
               N := N + 1;
            end if;
         end loop;
         declare
            Result : Oz.Real_Array (0 .. N - 1);
            Start  : Positive := S'First;
            K      : Natural := 0;
         begin
            for I in S'First .. S'Last + 1 loop
               if I > S'Last or else S (I) = ',' then
                  Result (K) := One (S (Start .. I - 1));
                  K := K + 1;
                  Start := I + 1;
               end if;
            end loop;
            return Result;
         end;
      end List;

      procedure Check_Row is
         Fn    : constant String := Text (Row, 1);
         Arg   : array (1 .. 4) of Ada.Strings.Unbounded.Unbounded_String;
         Got   : Oz.Result;
         Want  : constant String := Text (Row, 6);
         Colon : Natural := 0;
      begin
         for I in 1 .. 4 loop
            Arg (I) := Row (I + 1);
         end loop;
         declare
            function A (I : Positive) return String
            is (Ada.Strings.Unbounded.To_String (Arg (I)));
         begin
            if Fn = "ozone_column_from_dobson" then
               Got := Oz.Ozone_Column_From_Dobson (One (A (1)));
            elsif Fn = "ozone_optical_depth" then
               Got := Oz.Ozone_Optical_Depth (One (A (1)), One (A (2)));
            elsif Fn = "ozone_extinction_magnitude" then
               Got := Oz.Ozone_Extinction_Magnitude (One (A (1)), One (A (2)));
            elsif Fn = "ozone_cross_section_interpolated" then
               Got := Oz.Ozone_Cross_Section_Interpolated
                 (List (A (1)), List (A (2)), One (A (3)));
            else
               Got := Oz.Ozone_Optical_Depth_From_Table
                 (List (A (1)), List (A (2)), One (A (3)), One (A (4)));
            end if;
         end;
         if Want /= "-" then
            Assert (not Got.Ok, "error expected: " & Fn & " " & Want);
            for I in Want'Range loop
               if Want (I) = ':' then
                  Colon := I;
               end if;
            end loop;
            if Colon > 0 then
               Assert (Got.Failure.Kind = Invalid_Input
                       and then Got.Failure.Name.all = Want (Colon + 1 .. Want'Last),
                       "error name: " & Fn & " " & Want);
            else
               Assert (Got.Failure.Kind = No_Value, "no value: " & Fn);
            end if;
            return;
         end if;
         Assert (Got.Ok, "unexpected error: " & Fn & " " & Text (Row, 2));
         declare
            O     : constant Long_Float := Number (Text (Row, 7));
            Scale : constant Long_Float := Number (Text (Row, 8));
            Y     : constant Long_Float := Long_Float (Got.Value);
            Bound : constant Long_Float :=
              16.0 * Long_Float (Real'Epsilon) * Scale;
         begin
            Assert (abs (Y - O) <= Bound, "route O: " & Fn & " " & Text (Row, 2));
            if Text (Row, 9) /= "-" then
               declare
                  X : constant Long_Float := Number (Text (Row, 9));
               begin
                  Assert (abs (Y - X) <= Bound + abs (X - O),
                          "route X: " & Fn);
               end;
            end if;
         end;
      end Check_Row;
   begin
      Ada.Text_IO.Open (Input, Ada.Text_IO.In_File, Fixture (File));
      while not Ada.Text_IO.End_Of_File (Input) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (Input);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               if Head then
                  Head := False;
               else
                  Split (Line, Row, Count);
                  Assert (Count = 9, "row width");
                  Check_Row;
                  Rows := Rows + 1;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (Input);
      return Rows;
   end Replay;

   function Replay_32 is new Replay (Float, Oz32);
   function Replay_64 is new Replay (Long_Float, Oz64);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Replay_64 ("ozone.tsv") >= 40, "rows of ozone.tsv");
      Assert (Replay_32 ("ozone_f32.tsv") >= 40, "rows of ozone_f32.tsv");
   end Test_Replay;

   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Oz64;
      Table : constant Real_Array := [1.0, 2.0];
      A : constant Result := Ozone_Column_From_Dobson (-1.0);
      B : constant Result := Ozone_Optical_Depth (-1.0e-21, 300.0);
      C : constant Result := Ozone_Cross_Section_Interpolated (Table, Table, 3.0);
      D : constant Result := Ozone_Optical_Depth_From_Table (Table, Table, 3.0, 1.0);
      E : constant Result := Ozone_Extinction_Magnitude (0.1, 0.5);
      F : constant Result := Ozone_Optical_Depth (1.0e300, 1.0e300);
   begin
      Assert (not A.Ok and then A.Failure.Name.all = "dobson", "dobson");
      Assert (not B.Ok and then B.Failure.Name.all = "cross_section", "sigma");
      Assert (not C.Ok and then C.Failure.Name.all = "wavelength", "outside");
      Assert (not D.Ok and then D.Failure.Name.all = "wavelength", "table");
      Assert (not E.Ok and then E.Failure.Name.all = "airmass", "airmass");
      Assert (not F.Ok and then F.Failure.Kind = No_Value, "overflow");
   end Test_Invalid;

   overriding function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ozone");
   end Name;

   overriding procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "Ozone reference replay");
      Register_Routine (T, Test_Invalid'Access, "Ozone invalid input");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Item   : constant AUnit.Test_Cases.Test_Case_Access := new Case_Type;
   begin
      Result.Add_Test (Item);
      return Result;
   end Suite;
end Ozone_Tests;
