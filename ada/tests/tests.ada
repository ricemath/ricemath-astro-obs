with AUnit.Test_Suites;

package Version_Tests is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Version_Tests;

with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Airmass_Tests;
with Chapman_Extinction_Tests;
with Flux_Horizon_Tests;
with Ozone_Tests;
with Platescale_Tests;
with Refraction_Tests;
with Snr_Tests;
with Spectrum_Dust_Tests;
with Ricemath_Astro_Obs;

package body Version_Tests is
   use AUnit.Assertions;
   use Ricemath_Astro_Obs;

   package Float_Fits is new Line_Fits (Float);
   package Long_Fits is new Line_Fits (Long_Float);

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding function Name (T : Case_Type) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Case_Type);

   Zenith : aliased constant String := "zenith";
   Past   : aliased constant String := "above pi/2";
   Never  : aliased constant String := "never reaches";

   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 11
              and then Line (Line'First .. Line'First + 9) = "version = "
            then
               Ada.Text_IO.Close (File);
               return Line (Line'First + 11 .. Line'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Message (Invalid (Zenith'Access, Past'Access))
         = "invalid input zenith: above pi/2", "invalid input text");
      Assert
        (Message (No_Value_Error (Never'Access)) = "no value: never reaches",
         "no value text");
   end Test_Texts;

   procedure Test_Types (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F : constant Float_Fits.Line_Fit := (Slope => 0.5, Intercept => 1.0);
      L : constant Long_Fits.Line_Fit := (Slope => 0.5, Intercept => 1.0);
   begin
      Assert (F.Slope = 0.5 and then F.Intercept = 1.0, "Float fit");
      Assert (L.Slope = 0.5 and then L.Intercept = 1.0, "Long_Float fit");
   end Test_Types;

   overriding function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Crate basics");
   end Name;

   overriding procedure Register_Tests (T : in out Case_Type) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Version'Access, "Version equals Cargo.toml");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Texts'Access, "Error texts equal the Rust text");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Types'Access, "Public types for both float types");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Item   : constant AUnit.Test_Cases.Test_Case_Access := new Case_Type;
   begin
      Result.Add_Test (Item);
      Result.Add_Test (Airmass_Tests.Suite);
      Result.Add_Test (Chapman_Extinction_Tests.Suite);
      Result.Add_Test (Flux_Horizon_Tests.Suite);
      Result.Add_Test (Platescale_Tests.Suite);
      Result.Add_Test (Refraction_Tests.Suite);
      Result.Add_Test (Ozone_Tests.Suite);
      Result.Add_Test (Snr_Tests.Suite);
      Result.Add_Test (Spectrum_Dust_Tests.Suite);
      return Result;
   end Suite;
end Version_Tests;

with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with Version_Tests;

procedure Run_Tests is
   use type AUnit.Status;
   function Run is new AUnit.Run.Test_Runner_With_Status (Version_Tests.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Ada.Command_Line.Set_Exit_Status
     (if Run (Reporter) = AUnit.Success then Ada.Command_Line.Success
      else Ada.Command_Line.Failure);
end Run_Tests;
