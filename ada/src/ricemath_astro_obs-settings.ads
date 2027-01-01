--  The settings record with cited defaults, and the config text (.yml and
--  .env). Port of src/settings.rs and src/config.rs: the same keys, errors
--  (line, byte range) and written text. Nothing is read when the program
--  starts: a program calls Read_File or Apply_Yaml itself.
--
--  Not built: the _with forms of the dust and spectrum functions (this
--  package has no dust or spectrum functions yet). The record holds the
--  dust curve and the air index set, so the written text and the fingerprint
--  are those of the Rust crate.

with Ada.Strings.Unbounded;
with Interfaces;

package Ricemath_Astro_Obs.Settings
  with SPARK_Mode => Off
is
   subtype Real is Long_Float;

   type Curve_Id is (Ccm89, Ccm89_Odonnell94, Calzetti00, Smc_Bar_G03);
   type Air_Id is (Ciddor1996, Peck_Reeder1972, Edlen1953, Iugg1999);
   type Convention_Id is (Radio, Optical, Relativistic);

   Max_Dust : constant := 43;
   type Dust_Array is array (1 .. Max_Dust) of Real;
   type Air_Array is array (1 .. 5) of Real;

   type Settings_Record is record
      Curve                 : Curve_Id := Ccm89_Odonnell94;
      R_V                   : Real := 3.1;
      R_V_SD                : Real := 0.0;
      Dust                  : Dust_Array := [others => 0.0];
      Stellar_To_Nebular    : Real := 0.44;
      Stellar_To_Nebular_SD : Real := 0.03;
      Air                   : Air_Id := Ciddor1996;
      Air_Coef              : Air_Array := [others => 0.0];
      Convention            : Convention_Id := Optical;
      Ab_Zero_Point         : Real := 243.0 / 5.0;
      St_Zero_Point         : Real := 211.0 / 10.0;
      Seeing_Fried_Factor   : Real := 49.0 / 50.0;
      Seeing_Wavelength_Exp : Real := -1.0 / 5.0;
      Dawes_Coefficient     : Real := 116.0;
      Rayleigh_Exponent     : Real := 4.0;
   end record;

   function Default return Settings_Record;
   --  The defaults: every field has the value that the Rust crate gives.

   type Config_Error_Kind is
     (Unknown_Key,
      Unknown_Set,
      Bad_Number,
      Out_Of_Range,
      Negative_Std_Dev,
      Bad_Syntax,
      Too_Deep,
      Duplicate_Key,
      Duplicate_Section,
      Not_Supported);

   type Config_Error is record
      Kind  : Config_Error_Kind := Unknown_Key;
      Line  : Natural := 0;  --  First line is 1; 0 for a call of Set
      Start : Natural := 0;  --  Start byte of the key or value (from 0)
      Stop  : Natural := 0;  --  End byte, excluded
   end record;

   type Config_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Count : Natural := 0;  --  The count of the keys that were set

         when False =>
            Failure : Config_Error;
      end case;
   end record;

   function Kind_Name (Kind : Config_Error_Kind) return String;
   --  The name of the kind as the Rust crate writes it, such as UnknownKey.

   function Kind_Text (Kind : Config_Error_Kind) return String;
   --  One line that says what is wrong.

   procedure Get_Value
     (Item   : Settings_Record;
      Key    : String;
      Value  : out Real;
      Result : out Config_Result);

   procedure Get_Named
     (Item   : Settings_Record;
      Key    : String;
      Name   : out Ada.Strings.Unbounded.Unbounded_String;
      Result : out Config_Result);
   --  The selected dust curve, air index or velocity convention as text.
   --  A numeric or unknown key gives Unknown_Key and an empty Name.

   procedure Set
     (Item   : in out Settings_Record;
      Key    : String;
      Value  : Real;
      Result : out Config_Result);
   --  Same rules as the text "key: value". An error changes nothing.

   procedure Set_Named
     (Item   : in out Settings_Record;
      Key    : String;
      Name   : String;
      Result : out Config_Result);
   --  Selects a named set: dust_curve, air_index or velocity_convention.

   procedure Apply_Yaml
     (Item   : in out Settings_Record;
      Text   : String;
      Result : out Config_Result);
   --  Applies .yml text; only the section astroobs is read.

   procedure Apply_Env_Text
     (Item   : in out Settings_Record;
      Text   : String;
      Result : out Config_Result);
   --  Applies .env text: lines NAME=value with the prefix RICEMATH_ASTROOBS_.

   procedure Read_File
     (Name   : String;
      Item   : in out Settings_Record;
      Result : out Config_Result);
   --  Reads a .yml file by its name and applies it. A file that cannot be
   --  read gives Bad_Syntax with line 0.

   function Yaml (Item : Settings_Record) return String;
   --  The written text: every key with its number and its citation.

   function Fingerprint (Item : Settings_Record) return Interfaces.Unsigned_64;
   --  The FNV-1a 64 bit hash of the written text.

   function Fingerprint_Hex (Item : Settings_Record) return String;
   --  The fingerprint as 16 lower case hex digits.

   type Value_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The value of a _with call, or the error of the plain call.

   --  The _with forms: with Default each gives the bits of the plain call.
   function AB_Magnitude_With
     (Item : Settings_Record; Flux_Density : Real) return Value_Result;
   function Flux_Density_From_AB_With
     (Item : Settings_Record; Magnitude : Real) return Value_Result;
   function ST_Magnitude_With
     (Item : Settings_Record; Flux_Density : Real) return Value_Result;
   function Flux_Density_From_ST_With
     (Item : Settings_Record; Magnitude : Real) return Value_Result;
   function Dawes_Limit_With
     (Item : Settings_Record; Aperture : Real) return Value_Result;
   function Seeing_Fwhm_Fried_With
     (Item : Settings_Record; Wavelength, R0 : Real) return Value_Result;
   function Seeing_Fwhm_Power_With
     (Item                                       : Settings_Record;
      Fwhm_Ref, Wavelength, Reference_Wavelength : Real) return Value_Result;
   function Rayleigh_Optical_Depth_With
     (Item                                                        :
        Settings_Record;
      Tau_Ref, Wavelength, Wavelength_Ref, Pressure, Pressure_Ref : Real)
      return Value_Result;
end Ricemath_Astro_Obs.Settings;
