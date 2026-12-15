with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Astro_Obs.Airmass;

package body Airmass_Tests is
   use AUnit.Assertions;
   use Ricemath_Astro_Obs;
   use Ada.Strings.Unbounded;

   package F32 is new Ricemath_Astro_Obs.Airmass (Float);
   package F64 is new Ricemath_Astro_Obs.Airmass (Long_Float);

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding function Name (T : Case_Type) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Case_Type);

   Max_Cols : constant := 16;
   type Cells is array (1 .. Max_Cols) of Unbounded_String;

   procedure Split (Line : String; Row : out Cells; Count : out Natural) is
      Start : Positive := Line'First;
   begin
      Count := 0;
      for I in Line'First .. Line'Last + 1 loop
         if I > Line'Last or else Line (I) = ASCII.HT then
            Count := Count + 1;
            Row (Count) := To_Unbounded_String (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
   end Split;

   --  The fixture float syntax: "nan", "inf", "-inf" or a decimal number.
   function To_Long (S : String) return Long_Float is
      Zero : constant Long_Float := 0.0;
   begin
      if S = "nan" then
         return Zero / Zero;
      elsif S = "inf" then
         return Long_Float'Last * 2.0;
      elsif S = "-inf" then
         return -(Long_Float'Last * 2.0);
      end if;
      return Long_Float'Value (S);
   end To_Long;

   --  The replay is generic: one instance for each float type.
   generic
      type Real is digits <>;
      with function To_Real (V : Long_Float) return Real;
      with package Air is new Ricemath_Astro_Obs.Airmass (Real);
      File : String;
   procedure Replay (Rows_Seen : out Natural; Failures : out Natural);

   procedure Replay (Rows_Seen : out Natural; Failures : out Natural) is
      Eps    : constant Long_Float := Long_Float (Real'Epsilon);
      Input  : Ada.Text_IO.File_Type;
      Row    : Cells;
      Count  : Natural;
      Header : Cells;
      Fields : Natural;

      function Col (Name : String) return Positive is
      begin
         for I in 1 .. Fields loop
            if To_String (Header (I)) = Name then
               return I;
            end if;
         end loop;
         raise Program_Error with "no column " & Name;
      end Col;

      function Cell (Name : String) return String
      is (To_String (Row (Col (Name))));

      procedure Fail (Why : String) is
      begin
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line (File & ": " & Why);
      end Fail;

      procedure Check_Row is
         Fn   : constant String := Cell ("function");
         A1   : constant Real := To_Real (To_Long (Cell ("a1")));
         Got  : Air.Result (True);
         Bad  : Boolean := False;
         Want : constant String := Cell ("error");
      begin
         if Fn = "airmass_plane_parallel" then
            declare
               R : constant Air.Result := Air.Airmass_Plane_Parallel (A1);
            begin
               if R.Ok then
                  Got := R;
               else
                  Bad := True;
                  Check_Error (R.Failure, Want, Fn);
               end if;
            end;
         end if;
      end Check_Row;
   begin
      Rows_Seen := 0;
      Failures := 0;
      Ada.Text_IO.Open (Input, Ada.Text_IO.In_File, File);
      Split (Ada.Text_IO.Get_Line (Input), Header, Fields);
      while not Ada.Text_IO.End_Of_File (Input) loop
         Split (Ada.Text_IO.Get_Line (Input), Row, Count);
         pragma Assert (Count = Fields);
         Check_Row;
      end loop;
      Ada.Text_IO.Close (Input);
   end Replay;
end Airmass_Tests;
