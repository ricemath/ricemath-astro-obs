with Ada.Directories;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Astro_Obs.Refraction;

package body Refraction_Tests is
   use AUnit.Assertions;
   use Ricemath_Astro_Obs;
   use Ada.Strings.Unbounded;

   package Ref32 is new Ricemath_Astro_Obs.Refraction (Float);
   package Ref64 is new Ricemath_Astro_Obs.Refraction (Long_Float);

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

   --  Zero is a run-time value: the compiler must not fold the division.
   Zero : constant Long_Float := Long_Float'Value ("0.0");

   function To_Long (S : String) return Long_Float
   is (if S = "nan" then Zero / Zero
       elsif S = "inf" then 1.0 / Zero
       elsif S = "-inf" then -1.0 / Zero
       else Long_Float'Value (S));

   type Outcome (Ok : Boolean := True) is record
      Value : Long_Float := 0.0;
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;

   Names : constant array (1 .. 6) of access constant String :=
     [new String'("refraction_from_apparent"),
      new String'("refraction_from_true"),
      new String'("differential_refraction"),
      new String'("refraction_tan_series"),
      new String'("refraction_shell_from_apparent"),
      new String'("refraction_shell_from_true")];

   type Counts is array (Names'Range) of Natural;

   generic
      type Real is digits <>;
      with package Ref is new Ricemath_Astro_Obs.Refraction (Real);
   function Replay (File : String; Tally : in out Counts) return Natural;

   function Replay (File : String; Tally : in out Counts) return Natural is
      Eps      : constant Long_Float := Long_Float (Real'Model_Epsilon);
      Input    : Ada.Text_IO.File_Type;
      Row      : Cells;
      Header   : Cells;
      Count    : Natural;
      Fields   : Natural;
      Failures : Natural := 0;
      Index    : Natural;

      function Cell (Name : String) return String is
      begin
         for I in 1 .. Fields loop
            if To_String (Header (I)) = Name then
               return To_String (Row (I));
            end if;
         end loop;
         raise Program_Error with "no column " & Name;
      end Cell;

      function Arg (Name : String) return Real
      is (Real (To_Long (Cell (Name))));

      procedure Fail (Why : String) is
      begin
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line (File & ": " & Why);
      end Fail;

      function Run_Row return Outcome is
         A1 : constant Real := Arg ("a1");
         A2 : constant Real := Arg ("a2");
         R  : Ref.Result;
      begin
         case Index is
            when 1 => R := Ref.Refraction_From_Apparent (A1, A2);
            when 2 => R := Ref.Refraction_From_True (A1, A2);
            when 3 => R := Ref.Differential_Refraction (A1, A2, Arg ("a3"));
            when 4 => R := Ref.Refraction_Tan_Series (A1, A2, Arg ("a3"));
            when 5 =>
               R := Ref.Refraction_Shell_From_Apparent (A1, A2, Arg ("a3"));
            when others =>
               R := Ref.Refraction_Shell_From_True (A1, A2, Arg ("a3"));
         end case;
         return (if R.Ok then (True, Long_Float (R.Value))
                 else (False, 0.0, R.Failure));
      end Run_Row;

      procedure Check_Error (R : Outcome; Want : String) is
         Prefix : constant String := "InvalidInput:";
         Named  : constant Boolean :=
           Want'Length > Prefix'Length
           and then Want (Want'First .. Want'First + Prefix'Length - 1)
                    = Prefix;
      begin
         if R.Ok
           or else (Named
                    and then (R.Failure.Kind /= Invalid_Input
                              or else R.Failure.Name.all
                                      /= Want (Want'First + Prefix'Length
                                               .. Want'Last)))
           or else (not Named and then R.Failure.Kind /= No_Value)
         then
            Fail (Names (Index).all & ": expected " & Want
                  & ", got something else");
         end if;
      end Check_Error;

      procedure Check_Value (R : Outcome) is
         O     : constant Long_Float := To_Long (Cell ("o"));
         Scale : constant Long_Float := To_Long (Cell ("scale"));
         Bound : constant Long_Float := To_Long (Cell ("k")) * (Eps * Scale);
      begin
         if not R.Ok then
            Fail (Names (Index).all & ": unexpected error "
                  & Message (R.Failure));
         elsif (Scale = 0.0 and then R.Value /= O)
           or else not (abs (R.Value - O) <= Bound)
         then
            Fail (Names (Index).all & ": route O: got" & R.Value'Image);
         elsif Cell ("x") /= "-"
           and then not (abs (R.Value - To_Long (Cell ("x")))
                         <= Bound + abs (To_Long (Cell ("x")) - O))
         then
            Fail (Names (Index).all & ": route X: got" & R.Value'Image);
         end if;
      end Check_Value;
   begin
      Ada.Text_IO.Open (Input, Ada.Text_IO.In_File, File);
      loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (Input);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Split (Line, Header, Fields);
               exit;
            end if;
         end;
      end loop;
      while not Ada.Text_IO.End_Of_File (Input) loop
         Split (Ada.Text_IO.Get_Line (Input), Row, Count);
         Index := 0;
         if Count = Fields then
            for I in Names'Range loop
               if Cell ("function") = Names (I).all then
                  Index := I;
               end if;
            end loop;
         end if;
         if Index /= 0 then
            Tally (Index) := Tally (Index) + 1;
            if Cell ("error") = "-" then
               Check_Value (Run_Row);
            else
               Check_Error (Run_Row, Cell ("error"));
            end if;
         end if;
      end loop;
      Ada.Text_IO.Close (Input);
      return Failures;
   end Replay;

   function Fixture (Name : String) return String
   is (if Ada.Directories.Exists ("../tests/fixtures/" & Name)
       then "../tests/fixtures/" & Name
       else "tests/fixtures/" & Name);

   function Data (Name : String) return String
   is (if Ada.Directories.Exists ("../tests/data/" & Name)
       then "../tests/data/" & Name
       else "tests/data/" & Name);

   function Replay_32 is new Replay (Float, Ref32);
   function Replay_64 is new Replay (Long_Float, Ref64);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tally    : Counts := [others => 0];
      Failures : Natural := 0;
   begin
      Failures := Failures + Replay_64 (Fixture ("values.tsv"), Tally);
      Failures := Failures + Replay_64 (Data ("shellrefraction.tsv"), Tally);
      Failures := Failures + Replay_32 (Fixture ("values_f32.tsv"), Tally);
      Failures :=
        Failures + Replay_32 (Data ("shellrefraction_f32.tsv"), Tally);
      Assert (Failures = 0, "refraction rows differ from the reference data");
      for I in Tally'Range loop
         Assert (Tally (I) > 0, Names (I).all & ": no rows replayed");
      end loop;
   end Test_Replay;

   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Ref64.Result := Ref64.Refraction_From_Apparent (2.0, 1.0003);
      N : constant Ref64.Result :=
        Ref64.Refraction_Shell_From_True (0.5, 1.0003, 0.0);
   begin
      Assert (not R.Ok and then R.Failure.Kind = Invalid_Input
              and then R.Failure.Name.all = "apparent_zenith"
              and then R.Failure.Reason.all
                       = "must be finite and in [0, pi/2]",
              "zenith above pi/2");
      Assert (not N.Ok and then N.Failure.Name.all = "radius_ratio",
              "radius ratio 0");
   end Test_Invalid;

   overriding function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Refraction");
   end Name;

   overriding procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Replay'Access, "Six refraction functions equal the reference data");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Invalid'Access, "Invalid refraction input");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      R : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      R.Add_Test (AUnit.Test_Cases.Test_Case_Access'(new Case_Type));
      return R;
   end Suite;
end Refraction_Tests;
