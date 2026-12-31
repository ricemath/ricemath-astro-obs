with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Astro_Obs.Extinction;
with Ricemath_Astro_Obs.Flux_Density;
with Ricemath_Astro_Obs.Seeing;
with Ricemath_Astro_Obs.Settings_Data;

package body Ricemath_Astro_Obs.Settings
  with SPARK_Mode => Off
is
   use Ada.Strings.Unbounded;
   use type Interfaces.Unsigned_64;

   package Data renames Ricemath_Astro_Obs.Settings_Data;
   package FD is new Ricemath_Astro_Obs.Flux_Density (Real);
   package SE is new Ricemath_Astro_Obs.Seeing (Real);
   package EX is new Ricemath_Astro_Obs.Extinction (Real);

   HT : constant Character := Ada.Characters.Latin_1.HT;
   LF : constant Character := Ada.Characters.Latin_1.LF;
   CR : constant Character := Ada.Characters.Latin_1.CR;

   Prefix         : constant String := "RICEMATH_ASTROOBS_";
   Max_Key        : constant := 64;
   Max_Items      : constant := 256;
   Seeing_Default : constant Real := -1.0 / 5.0;

   -----------------------------------------------------------------------
   --  Names and data of the sets
   -----------------------------------------------------------------------

   function Curve_Data (Curve : Curve_Id) return Data.Values
   is (case Curve is
         when Ccm89            => Data.Ccm89,
         when Ccm89_Odonnell94 => Data.Ccm89_Odonnell94,
         when Calzetti00       => Data.Calzetti00,
         when Smc_Bar_G03      => Data.Smc_Bar_G03);

   function Air_Data (Air : Air_Id) return Data.Values
   is (case Air is
         when Ciddor1996      => Data.Ciddor1996,
         when Peck_Reeder1972 => Data.Peck_Reeder1972,
         when Edlen1953       => Data.Edlen1953,
         when Iugg1999        => Data.Iugg1999);

   function Layout (Curve : Curve_Id) return String
   is (case Curve is
         when Ccm89 | Ccm89_Odonnell94 =>
           "ir_a:0,ir_b:0,ir_power:0,opt_a:9,opt_b:9,"
           & "uv_a:7,uv_b:7,fuv_a:4,fuv_b:4,",
         when Calzetti00               =>
           "scale:0,red:2,blue:4,lambda_min:0,lambda_join:0,lambda_max:0,",
         when Smc_Bar_G03              =>
           "c1:0,c2:0,c3:0,c4:0,x0:0,gamma:0,f_form:3,");

   function Curve_Name (Curve : Curve_Id) return String
   is (case Curve is
         when Ccm89            => "ccm89",
         when Ccm89_Odonnell94 => "ccm89_odonnell94",
         when Calzetti00       => "calzetti00",
         when Smc_Bar_G03      => "smc_bar_g03");

   function Curve_Cite (Curve : Curve_Id) return String
   is (case Curve is
         when Ccm89 | Ccm89_Odonnell94 => "ccm89, odonnell94",
         when Calzetti00               => "calzetti00",
         when Smc_Bar_G03              => "gordon03");

   function Air_Name (Air : Air_Id) return String
   is (case Air is
         when Ciddor1996      => "ciddor1996",
         when Peck_Reeder1972 => "peck_reeder1972",
         when Edlen1953       => "edlen1953",
         when Iugg1999        => "iugg1999");

   function Air_Cite (Air : Air_Id) return String
   is (if Air = Iugg1999 then "greisen2006" else "shetrone2015");

   function Convention_Name (Item : Convention_Id) return String
   is (case Item is
         when Radio        => "radio",
         when Optical      => "optical",
         when Relativistic => "relativistic");

   function Air_Coef_Name (Air : Air_Id; Index : Positive) return String
   is (if Air = Iugg1999
       then
         (case Index is
            when 1      => "a0",
            when 2      => "a2",
            when others => "a4")
       else
         (case Index is
            when 1      => "a",
            when 2      => "b1",
            when 3      => "c1",
            when 4      => "b2",
            when others => "c2"));

   function Trim_Image (Value : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (Value), Ada.Strings.Left));

   function Coef_Name (Curve : Curve_Id; Index : Positive) return String is
      Rows  : constant String := Layout (Curve);
      Pos   : Positive := Rows'First;
      Seen  : Natural := 0;
      Colon : Positive;
      Count : Natural;
   begin
      loop
         Colon := Ada.Strings.Fixed.Index (Rows, ":", Pos);
         Count := Character'Pos (Rows (Colon + 1)) - Character'Pos ('0');
         if Count = 0 and then Index = Seen + 1 then
            return Rows (Pos .. Colon - 1);
         elsif Count > 0 and then Index <= Seen + Count then
            return
              Rows (Pos .. Colon - 1) & "_" & Trim_Image (Index - Seen - 1);
         end if;
         Seen := Seen + Natural'Max (Count, 1);
         Pos := Colon + 3;
         exit when Pos > Rows'Last;
      end loop;
      return "";
   end Coef_Name;

   function Coef_Count (Curve : Curve_Id) return Natural
   is (Curve_Data (Curve)'Length);

   function Air_Count (Air : Air_Id) return Natural
   is (Air_Data (Air)'Length);

   procedure Load_Curve (Item : in out Settings_Record; Curve : Curve_Id) is
      Values : constant Data.Values := Curve_Data (Curve);
   begin
      Item.Curve := Curve;
      Item.Dust := [others => 0.0];
      for I in Values'Range loop
         Item.Dust (I) := Values (I);
      end loop;
      case Curve is
         when Ccm89            =>
            Item.R_V := Data.Ccm89_R_V;
            Item.R_V_SD := Data.Ccm89_R_V_SD;

         when Ccm89_Odonnell94 =>
            Item.R_V := Data.Ccm89_Odonnell94_R_V;
            Item.R_V_SD := Data.Ccm89_Odonnell94_R_V_SD;

         when Calzetti00       =>
            Item.R_V := Data.Calzetti00_R_V;
            Item.R_V_SD := Data.Calzetti00_R_V_SD;

         when Smc_Bar_G03      =>
            Item.R_V := Data.Smc_Bar_G03_R_V;
            Item.R_V_SD := Data.Smc_Bar_G03_R_V_SD;
      end case;
   end Load_Curve;

   procedure Load_Air (Item : in out Settings_Record; Air : Air_Id) is
      Values : constant Data.Values := Air_Data (Air);
   begin
      Item.Air := Air;
      Item.Air_Coef := [others => 0.0];
      for I in Values'Range loop
         Item.Air_Coef (I) := Values (I);
      end loop;
   end Load_Air;

   function Default return Settings_Record is
      Item : Settings_Record;
   begin
      Load_Curve (Item, Ccm89_Odonnell94);
      Load_Air (Item, Ciddor1996);
      return Item;
   end Default;

   function Kind_Name (Kind : Config_Error_Kind) return String
   is (case Kind is
         when Unknown_Key       => "UnknownKey",
         when Unknown_Set       => "UnknownSet",
         when Bad_Number        => "BadNumber",
         when Out_Of_Range      => "OutOfRange",
         when Negative_Std_Dev  => "NegativeStdDev",
         when Bad_Syntax        => "BadSyntax",
         when Too_Deep          => "TooDeep",
         when Duplicate_Key     => "DuplicateKey",
         when Duplicate_Section => "DuplicateSection",
         when Not_Supported     => "NotSupported");

   function Kind_Text (Kind : Config_Error_Kind) return String
   is (case Kind is
         when Unknown_Key       => "unknown key",
         when Unknown_Set       => "unknown set name",
         when Bad_Number        => "not a finite number",
         when Out_Of_Range      => "value outside its range",
         when Negative_Std_Dev  => "negative standard deviation",
         when Bad_Syntax        => "bad syntax",
         when Too_Deep          =>
           "more than two levels below the section name",
         when Duplicate_Key     => "key occurs two times",
         when Duplicate_Section => "section occurs two times",
         when Not_Supported     => "YAML outside the supported subset");

   function Fail
     (Kind : Config_Error_Kind; Line, First, Stop : Natural := 0)
      return Config_Result
   is (Ok      => False,
       Failure => (Kind => Kind, Line => Line, Start => First, Stop => Stop));

   -----------------------------------------------------------------------
   --  Slots: the numbers that a key names
   -----------------------------------------------------------------------

   type Slot_Kind is
     (No_Slot,
      R_V_Slot,
      R_V_SD_Slot,
      Dust_Slot,
      Air_Slot,
      Stellar_Slot,
      Stellar_SD_Slot,
      Ab_Slot,
      St_Slot,
      Fried_Slot,
      Exponent_Slot,
      Dawes_Slot,
      Rayleigh_Slot);

   type Slot is record
      Kind  : Slot_Kind := No_Slot;
      Index : Natural := 0;
   end record;

   function Starts_With (Text, Head : String) return Boolean
   is (Text'Length >= Head'Length
       and then Text (Text'First .. Text'First + Head'Length - 1) = Head);

   function Ends_With (Text, Tail : String) return Boolean
   is (Text'Length >= Tail'Length
       and then Text (Text'Last - Tail'Length + 1 .. Text'Last) = Tail);

   function Dust_Slot_Of (Item : Settings_Record; Name : String) return Slot is
   begin
      for I in 1 .. Coef_Count (Item.Curve) loop
         if Coef_Name (Item.Curve, I) = Name then
            return (Dust_Slot, I);
         end if;
      end loop;
      return (No_Slot, 0);
   end Dust_Slot_Of;

   function Air_Slot_Of (Item : Settings_Record; Name : String) return Slot is
   begin
      for I in 1 .. Air_Count (Item.Air) loop
         if Air_Coef_Name (Item.Air, I) = Name then
            return (Air_Slot, I);
         end if;
      end loop;
      return (No_Slot, 0);
   end Air_Slot_Of;

   function Simple_Slot (Base : String; Sd : Boolean) return Slot is
   begin
      if Base = "stellar_to_nebular" then
         return (if Sd then (Stellar_SD_Slot, 0) else (Stellar_Slot, 0));
      elsif Sd then
         return (No_Slot, 0);
      elsif Base = "ab_zero_point" then
         return (Ab_Slot, 0);
      elsif Base = "st_zero_point" then
         return (St_Slot, 0);
      elsif Base = "seeing_fried_factor" then
         return (Fried_Slot, 0);
      elsif Base = "seeing_wavelength_exponent" then
         return (Exponent_Slot, 0);
      elsif Base = "dawes_coefficient" then
         return (Dawes_Slot, 0);
      elsif Base = "rayleigh_exponent" then
         return (Rayleigh_Slot, 0);
      end if;
      return (No_Slot, 0);
   end Simple_Slot;

   function Find_Slot
     (Item : Settings_Record; Base : String; Sd : Boolean) return Slot is
   begin
      if Starts_With (Base, "dust_curve.") then
         declare
            Rest : constant String := Base (Base'First + 11 .. Base'Last);
         begin
            if Rest = "r_v" then
               return (if Sd then (R_V_SD_Slot, 0) else (R_V_Slot, 0));
            end if;
            return (if Sd then (No_Slot, 0) else Dust_Slot_Of (Item, Rest));
         end;
      elsif Starts_With (Base, "air_index.") then
         return
           (if Sd
            then (No_Slot, 0)
            else Air_Slot_Of (Item, Base (Base'First + 10 .. Base'Last)));
      end if;
      return Simple_Slot (Base, Sd);
   end Find_Slot;

   function Read_Slot (Item : Settings_Record; Item_Slot : Slot) return Real
   is (case Item_Slot.Kind is
         when No_Slot         => 0.0,
         when R_V_Slot        => Item.R_V,
         when R_V_SD_Slot     => Item.R_V_SD,
         when Dust_Slot       => Item.Dust (Item_Slot.Index),
         when Air_Slot        => Item.Air_Coef (Item_Slot.Index),
         when Stellar_Slot    => Item.Stellar_To_Nebular,
         when Stellar_SD_Slot => Item.Stellar_To_Nebular_SD,
         when Ab_Slot         => Item.Ab_Zero_Point,
         when St_Slot         => Item.St_Zero_Point,
         when Fried_Slot      => Item.Seeing_Fried_Factor,
         when Exponent_Slot   => Item.Seeing_Wavelength_Exp,
         when Dawes_Slot      => Item.Dawes_Coefficient,
         when Rayleigh_Slot   => Item.Rayleigh_Exponent);

   procedure Write_Slot
     (Item : in out Settings_Record; Item_Slot : Slot; Value : Real) is
   begin
      case Item_Slot.Kind is
         when No_Slot         =>
            null;

         when R_V_Slot        =>
            Item.R_V := Value;

         when R_V_SD_Slot     =>
            Item.R_V_SD := Value;

         when Dust_Slot       =>
            Item.Dust (Item_Slot.Index) := Value;

         when Air_Slot        =>
            Item.Air_Coef (Item_Slot.Index) := Value;

         when Stellar_Slot    =>
            Item.Stellar_To_Nebular := Value;

         when Stellar_SD_Slot =>
            Item.Stellar_To_Nebular_SD := Value;

         when Ab_Slot         =>
            Item.Ab_Zero_Point := Value;

         when St_Slot         =>
            Item.St_Zero_Point := Value;

         when Fried_Slot      =>
            Item.Seeing_Fried_Factor := Value;

         when Exponent_Slot   =>
            Item.Seeing_Wavelength_Exp := Value;

         when Dawes_Slot      =>
            Item.Dawes_Coefficient := Value;

         when Rayleigh_Slot   =>
            Item.Rayleigh_Exponent := Value;
      end case;
   end Write_Slot;

   function Is_Set_Key (Key : String) return Boolean
   is (Key in "dust_curve" | "air_index" | "velocity_convention");

   function Base_Of (Key : String) return String
   is (if Ends_With (Key, "_sd")
       then Key (Key'First .. Key'Last - 3)
       else Key);

   procedure Limits (Base : String; Low, High : out Real; Open : out Boolean)
   is
   begin
      Open := False;
      Low := -Real'Last;
      High := Real'Last;
      if Base in "dust_curve.r_v" | "stellar_to_nebular" then
         Low := 0.0;
         Open := True;
      elsif Base = "seeing_fried_factor" then
         Low := 0.0;
         High := 2.0;
         Open := True;
      elsif Base = "ab_zero_point" then
         Low := 40.0;
         High := 60.0;
      elsif Base = "st_zero_point" then
         Low := 10.0;
         High := 30.0;
      elsif Base = "seeing_wavelength_exponent" then
         Low := -2.0;
         High := 2.0;
      elsif Base = "dawes_coefficient" then
         Low := 50.0;
         High := 300.0;
      elsif Base = "rayleigh_exponent" then
         Low := 3.0;
         High := 5.0;
      end if;
   end Limits;

   --  Rust set_num_kind: Kind is the failure kind when Ok is False.
   procedure Set_Number
     (Item  : in out Settings_Record;
      Key   : String;
      Value : Real;
      Kind  : out Config_Error_Kind;
      Ok    : out Boolean)
   is
      Base      : constant String := Base_Of (Key);
      Sd        : constant Boolean := Base'Length /= Key'Length;
      Target    : constant Slot := Find_Slot (Item, Base, Sd);
      Low, High : Real;
      Open      : Boolean;
      Bad_Value : Boolean;
   begin
      Kind := Unknown_Key;
      Ok := False;
      if Target.Kind = No_Slot then
         return;
      end if;
      Limits (Base, Low, High, Open);
      if Sd then
         if Value < 0.0 then
            Kind := Negative_Std_Dev;
            return;
         end if;
         Bad_Value := False;
      else
         Bad_Value :=
           Value < Low
           or else Value > High
           or else (Open and then Value <= Low);
      end if;
      if Bad_Value then
         Kind := Out_Of_Range;
         return;
      end if;
      Write_Slot (Item, Target, Value);
      if Target.Kind = R_V_Slot then
         Item.R_V_SD := 0.0;
      elsif Target.Kind = Stellar_Slot then
         Item.Stellar_To_Nebular_SD := 0.0;
      end if;
      Ok := True;
   end Set_Number;

   procedure Set_Named_Kind
     (Item : in out Settings_Record;
      Key  : String;
      Name : String;
      Kind : out Config_Error_Kind;
      Ok   : out Boolean) is
   begin
      Kind := Unknown_Set;
      Ok := False;
      if Key = "dust_curve" then
         for C in Curve_Id loop
            if Curve_Name (C) = Name then
               Load_Curve (Item, C);
               Ok := True;
            end if;
         end loop;
      elsif Key = "air_index" then
         for A in Air_Id loop
            if Air_Name (A) = Name then
               Load_Air (Item, A);
               Ok := True;
            end if;
         end loop;
      elsif Key = "velocity_convention" then
         for V in Convention_Id loop
            if Convention_Name (V) = Name then
               Item.Convention := V;
               Ok := True;
            end if;
         end loop;
      else
         Kind := Unknown_Key;
      end if;
   end Set_Named_Kind;

   procedure Get_Value
     (Item   : Settings_Record;
      Key    : String;
      Value  : out Real;
      Result : out Config_Result)
   is
      Base   : constant String := Base_Of (Key);
      Target : constant Slot :=
        Find_Slot (Item, Base, Base'Length /= Key'Length);
   begin
      Value := 0.0;
      if Target.Kind = No_Slot then
         Result := Fail (Unknown_Key);
      else
         Value := Read_Slot (Item, Target);
         Result := (Ok => True, Count => 0);
      end if;
   end Get_Value;

   procedure Get_Named
     (Item   : Settings_Record;
      Key    : String;
      Name   : out Unbounded_String;
      Result : out Config_Result) is
   begin
      Result := (Ok => True, Count => 0);
      if Key = "dust_curve" then
         Name := To_Unbounded_String (Curve_Name (Item.Curve));
      elsif Key = "air_index" then
         Name := To_Unbounded_String (Air_Name (Item.Air));
      elsif Key = "velocity_convention" then
         Name := To_Unbounded_String (Convention_Name (Item.Convention));
      else
         Name := Null_Unbounded_String;
         Result := Fail (Unknown_Key);
      end if;
   end Get_Named;

   procedure Set
     (Item   : in out Settings_Record;
      Key    : String;
      Value  : Real;
      Result : out Config_Result)
   is
      Kind : Config_Error_Kind;
      Ok   : Boolean;
   begin
      Set_Number (Item, Key, Value, Kind, Ok);
      Result := (if Ok then (Ok => True, Count => 1) else Fail (Kind));
   end Set;

   procedure Set_Named
     (Item   : in out Settings_Record;
      Key    : String;
      Name   : String;
      Result : out Config_Result)
   is
      Kind : Config_Error_Kind;
      Ok   : Boolean;
   begin
      Set_Named_Kind (Item, Key, Name, Kind, Ok);
      Result := (if Ok then (Ok => True, Count => 1) else Fail (Kind));
   end Set_Named;

   -----------------------------------------------------------------------
   --  Numbers as text
   -----------------------------------------------------------------------

   function Zeros (Count : Natural) return String
   is [1 .. Count => '0'];

   --  The shortest plain decimal text of a number that reads back equal.
   procedure Shortest
     (Value : Real; Text : out Unbounded_String; Digits_Used : out Natural)
   is
      Buffer : String (1 .. 48);
      Mag    : constant Real := abs Value;
      First  : Positive;
      Point  : Integer;
   begin
      if Mag = 0.0 then
         Text :=
           To_Unbounded_String
             (if Real'Copy_Sign (1.0, Value) < 0.0 then "-0" else "0");
         Digits_Used := 1;
         return;
      end if;
      for Aft in 1 .. 16 loop
         Ada.Long_Float_Text_IO.Put (Buffer, Mag, Aft => Aft, Exp => 3);
         exit when Real'Value (Buffer) = Mag;
      end loop;
      First := Ada.Strings.Fixed.Index (Buffer, "E");
      Point := Integer'Value (Buffer (First + 1 .. Buffer'Last)) + 1;
      declare
         Lead : constant Positive :=
           Ada.Strings.Fixed.Index_Non_Blank (Buffer);
         Mant : constant String :=
           Buffer (Lead .. Lead) & Buffer (Lead + 2 .. First - 1);
         Last : Natural := Mant'Last;
         Sign : constant String := (if Value < 0.0 then "-" else "");
      begin
         while Last > Mant'First and then Mant (Last) = '0' loop
            Last := Last - 1;
         end loop;
         declare
            Digits_Text : constant String (1 .. Last - Mant'First + 1) :=
              Mant (Mant'First .. Last);
            Count       : constant Natural := Digits_Text'Length;
         begin
            Digits_Used := Count;
            if Point <= 0 then
               Text :=
                 To_Unbounded_String
                   (Sign & "0." & Zeros (-Point) & Digits_Text);
            elsif Point >= Count then
               Text :=
                 To_Unbounded_String
                   (Sign & Digits_Text & Zeros (Point - Count));
            else
               Text :=
                 To_Unbounded_String
                   (Sign
                    & Digits_Text (1 .. Point)
                    & "."
                    & Digits_Text (Point + 1 .. Count));
            end if;
         end;
      end;
   end Shortest;

   function Plain_Text (Value : Real) return String is
      Text  : Unbounded_String;
      Count : Natural;
   begin
      Shortest (Value, Text, Count);
      return To_String (Text);
   end Plain_Text;

   function Num_Text (Value : Real; Fraction_Ok : Boolean) return String is
      Text  : Unbounded_String;
      Count : Natural;
      P, Qf : Real;
   begin
      Shortest (Value, Text, Count);
      if Fraction_Ok and then Real'Floor (Value) /= Value and then Count > 15
      then
         for Q in 1 .. 100_000 loop
            Qf := Real (Q);
            P := Real'Rounding (Value * Qf);
            if abs P <= 9_007_199_254_740_992.0 and then P / Qf = Value then
               return Plain_Text (P) & "/" & Trim_Image (Q);
            end if;
         end loop;
      end if;
      return To_String (Text);
   end Num_Text;

   --  Reads a number: sign, digits, point, exponent, or a fraction p/q.
   procedure Parse_Number (Text : String; Value : out Real; Ok : out Boolean)
   is
      Slash        : constant Natural := Ada.Strings.Fixed.Index (Text, "/");
      Pos          : Natural := Text'First;
      Int_F, Int_L : Natural := 0;
      Frac_F       : Natural := 1;
      Frac_L       : Natural := 0;
      Exp_Text     : Unbounded_String := To_Unbounded_String ("0");
      Negative     : Boolean := False;

      function Is_Digit (C : Character) return Boolean
      is (C in '0' .. '9');

      procedure Digits_Run (First, Last : out Natural) is
      begin
         First := Pos;
         while Pos <= Text'Last and then Is_Digit (Text (Pos)) loop
            Pos := Pos + 1;
         end loop;
         Last := Pos - 1;
      end Digits_Run;

      procedure Parse_Fraction is
         Start : Positive := Text'First;
         Num   : Real := 0.0;
         Den   : Real := 0.0;
         Good  : Boolean := Slash > Text'First and then Slash < Text'Last;
      begin
         if Text (Start) in '-' | '+' then
            Negative := Text (Start) = '-';
            Start := Start + 1;
         end if;
         Good := Good and then Start < Slash;
         for I in Start .. Text'Last loop
            if I /= Slash and then not Is_Digit (Text (I)) then
               Good := False;
            end if;
         end loop;
         if Good then
            for I in Start .. Slash - 1 loop
               Num := Num * 10.0 + Real (Character'Pos (Text (I)) - 48);
            end loop;
            for I in Slash + 1 .. Text'Last loop
               Den := Den * 10.0 + Real (Character'Pos (Text (I)) - 48);
            end loop;
         end if;
         if Good
           and then Num <= 9_007_199_254_740_992.0
           and then Den >= 1.0
           and then Den <= 9_007_199_254_740_992.0
         then
            Value := (if Negative then -(Num / Den) else Num / Den);
            Ok := True;
         end if;
      end Parse_Fraction;
   begin
      Value := 0.0;
      Ok := False;
      if Slash > 0 then
         Parse_Fraction;
         return;
      end if;
      if Pos <= Text'Last and then Text (Pos) in '-' | '+' then
         Negative := Text (Pos) = '-';
         Pos := Pos + 1;
      end if;
      Digits_Run (Int_F, Int_L);
      if Pos <= Text'Last and then Text (Pos) = '.' then
         Pos := Pos + 1;
         Digits_Run (Frac_F, Frac_L);
      end if;
      if Int_L < Int_F and then Frac_L < Frac_F then
         return;
      end if;
      if Pos <= Text'Last and then Text (Pos) in 'e' | 'E' then
         Pos := Pos + 1;
         declare
            Sign_Text   : constant String :=
              (if Pos <= Text'Last and then Text (Pos) in '-' | '+'
               then [Text (Pos)]
               else "");
            First, Last : Natural;
         begin
            Pos := Pos + Sign_Text'Length;
            Digits_Run (First, Last);
            if Last < First then
               return;
            end if;
            Exp_Text :=
              To_Unbounded_String
                ((if Sign_Text = "-" then "-" else "") & Text (First .. Last));
         end;
      end if;
      if Pos <= Text'Last then
         return;
      end if;
      declare
         Int_Part  : constant String :=
           (if Int_L >= Int_F then Text (Int_F .. Int_L) else "0");
         Frac_Part : constant String :=
           (if Frac_L >= Frac_F then Text (Frac_F .. Frac_L) else "0");
      begin
         Value :=
           Real'Value
             (Int_Part & "." & Frac_Part & "E" & To_String (Exp_Text));
         if Negative then
            Value := -Value;
         end if;
         Ok := abs Value <= Real'Last;
      exception
         when Constraint_Error =>
            Value := 0.0;
            Ok := False;
      end;
   end Parse_Number;

   -----------------------------------------------------------------------
   --  Written text and fingerprint
   -----------------------------------------------------------------------

   function Yaml (Item : Settings_Record) return String is
      Out_Text : Unbounded_String;
      Cite     : constant String := Curve_Cite (Item.Curve);
      Air_Ref  : constant String := Air_Cite (Item.Air);

      procedure Line (Text : String) is
      begin
         Append (Out_Text, Text & LF);
      end Line;
   begin
      Line ("astroobs:");
      Line ("  dust_curve:   # " & Cite);
      Line ("    set: " & Curve_Name (Item.Curve) & "   # " & Cite);
      Line
        ("    r_v: "
         & Num_Text (Item.R_V, Item.R_V_SD = 0.0)
         & "   # "
         & Cite);
      if Item.R_V_SD /= 0.0 then
         Line ("    r_v_sd: " & Plain_Text (Item.R_V_SD) & "   # " & Cite);
      end if;
      for I in 1 .. Coef_Count (Item.Curve) loop
         Line
           ("    "
            & Coef_Name (Item.Curve, I)
            & ": "
            & Num_Text (Item.Dust (I), True)
            & "   # "
            & Cite);
      end loop;
      Line
        ("  stellar_to_nebular: "
         & Num_Text (Item.Stellar_To_Nebular, Item.Stellar_To_Nebular_SD = 0.0)
         & "   # calzetti00");
      if Item.Stellar_To_Nebular_SD /= 0.0 then
         Line
           ("  stellar_to_nebular_sd: "
            & Plain_Text (Item.Stellar_To_Nebular_SD)
            & "   # calzetti00");
      end if;
      Line ("  air_index:   # " & Air_Ref);
      Line ("    set: " & Air_Name (Item.Air) & "   # " & Air_Ref);
      for I in 1 .. Air_Count (Item.Air) loop
         Line
           ("    "
            & Air_Coef_Name (Item.Air, I)
            & ": "
            & Num_Text (Item.Air_Coef (I), True)
            & "   # "
            & Air_Ref);
      end loop;
      Line
        ("  velocity_convention: "
         & Convention_Name (Item.Convention)
         & "   # greisen2006");
      Line
        ("  ab_zero_point: "
         & Num_Text (Item.Ab_Zero_Point, True)
         & "   # library_choice");
      Line
        ("  st_zero_point: "
         & Num_Text (Item.St_Zero_Point, True)
         & "   # library_choice");
      Line
        ("  seeing_fried_factor: "
         & Num_Text (Item.Seeing_Fried_Factor, True)
         & "   # library_choice");
      Line
        ("  seeing_wavelength_exponent: "
         & Num_Text (Item.Seeing_Wavelength_Exp, True)
         & "   # library_choice");
      Line
        ("  dawes_coefficient: "
         & Num_Text (Item.Dawes_Coefficient, True)
         & "   # library_choice");
      Line
        ("  rayleigh_exponent: "
         & Num_Text (Item.Rayleigh_Exponent, True)
         & "   # library_choice");
      return To_String (Out_Text);
   end Yaml;

   function Fingerprint (Item : Settings_Record) return Interfaces.Unsigned_64
   is
      Text : constant String := Yaml (Item);
      Hash : Interfaces.Unsigned_64 := 16#CBF2_9CE4_8422_2325#;
   begin
      for C of Text loop
         Hash := Hash xor Interfaces.Unsigned_64 (Character'Pos (C));
         Hash := Hash * 16#0000_0100_0000_01B3#;
      end loop;
      return Hash;
   end Fingerprint;

   function Fingerprint_Hex (Item : Settings_Record) return String is
      Hash        : Interfaces.Unsigned_64 := Fingerprint (Item);
      Digits_Text : constant String := "0123456789abcdef";
      Result      : String (1 .. 16);
   begin
      for I in reverse Result'Range loop
         Result (I) := Digits_Text (Digits_Text'First + Natural (Hash and 15));
         Hash := Hash / 16;
      end loop;
      return Result;
   end Fingerprint_Hex;

   -----------------------------------------------------------------------
   --  Config text: entries
   -----------------------------------------------------------------------

   type Entry_Type is record
      Key         : String (1 .. Max_Key) := [others => ' '];
      Key_Len     : Natural := 0;
      Value_First : Positive := 1;
      Value_Last  : Natural := 0;
      Line        : Natural := 0;
      Key_Start   : Natural := 0;
      Key_Stop    : Natural := 0;
      Value_Start : Natural := 0;
      Value_Stop  : Natural := 0;
      Set_Line    : Boolean := False;
   end record;

   type Entry_Array is array (1 .. Max_Items) of Entry_Type;

   type Entry_List is record
      Items   : Entry_Array;
      Count   : Natural := 0;
      Failed  : Boolean := False;
      Failure : Config_Error;
   end record;

   procedure Stop_With
     (List              : in out Entry_List;
      Kind              : Config_Error_Kind;
      Line, First, Stop : Natural) is
   begin
      List.Failed := True;
      List.Failure :=
        (Kind => Kind, Line => Line, Start => First, Stop => Stop);
   end Stop_With;

   procedure Add_Entry (List : in out Entry_List; Item : Entry_Type) is
   begin
      if List.Count = Max_Items then
         Stop_With
           (List, Bad_Syntax, Item.Line, Item.Key_Start, Item.Key_Stop);
      else
         List.Count := List.Count + 1;
         List.Items (List.Count) := Item;
      end if;
   end Add_Entry;

   function Is_Blank (C : Character) return Boolean
   is (C = ' ' or else C = HT);

   function Is_Key_Char (C : Character) return Boolean
   is (C in '0' .. '9' | 'a' .. 'z' | 'A' .. 'Z' | '_' | '.');

   function Trim_Last (S : String; First, Last : Integer) return Integer is
      Cut : Integer := Last;
   begin
      while Cut >= First and then (Is_Blank (S (Cut)) or else S (Cut) = CR)
      loop
         Cut := Cut - 1;
      end loop;
      return Cut;
   end Trim_Last;

   function First_Non_Blank (S : String; First, Last : Integer) return Integer
   is
      Cut : Integer := First;
   begin
      while Cut <= Last and then (Is_Blank (S (Cut)) or else S (Cut) = CR) loop
         Cut := Cut + 1;
      end loop;
      return Cut;
   end First_Non_Blank;

   function Strip_Comment (S : String; First, Last : Integer) return Integer is
      Quote : Character := ASCII.NUL;
      Prev  : Character := ' ';
      Cut   : Integer := Last;
   begin
      for I in First .. Last loop
         declare
            C : constant Character := S (I);
         begin
            if Quote /= ASCII.NUL and then C = Quote then
               Quote := ASCII.NUL;
            elsif Quote = ASCII.NUL
              and then (C = ''' or else C = '"')
              and then (Prev = ' ' or else Prev = ':')
            then
               Quote := C;
            elsif Quote = ASCII.NUL and then C = '#' and then Prev = ' ' then
               Cut := I - 1;
               exit;
            end if;
            Prev := C;
         end;
      end loop;
      while Cut >= First and then Is_Blank (S (Cut)) loop
         Cut := Cut - 1;
      end loop;
      return Cut;
   end Strip_Comment;

   --  The position of the colon that splits "key: value"; 0 if none.
   function Find_Split (S : String; First, Last : Integer) return Natural is
   begin
      for I in First .. Last - 1 loop
         if S (I) = ':' and then S (I + 1) = ' ' then
            return I;
         end if;
      end loop;
      return (if Last >= First and then S (Last) = ':' then Last else 0);
   end Find_Split;

   function Has_Char
     (S : String; First, Last : Integer; C : Character) return Boolean is
   begin
      for I in First .. Last loop
         if S (I) = C then
            return True;
         end if;
      end loop;
      return False;
   end Has_Char;

   function Plain_Value_Ok (S : String; First, Last : Positive) return Boolean
   is
      Fraction : constant Boolean := Has_Char (S, First, Last, '/');
   begin
      for I in First .. Last loop
         if not (Is_Key_Char (S (I))
                 or else S (I) in '+' | '-' | '/'
                 or else (Fraction and then Is_Blank (S (I))))
         then
            return False;
         end if;
      end loop;
      return True;
   end Plain_Value_Ok;

   procedure Parse_Value
     (S           : String;
      First, Last : Positive;
      In_First    : out Positive;
      In_Last     : out Natural;
      Kind        : out Config_Error_Kind;
      Ok          : out Boolean)
   is
      C : constant Character := S (First);
   begin
      In_First := First;
      In_Last := Last;
      Kind := Bad_Syntax;
      Ok := False;
      if C in '[' | '{' | '&' | '*' | '!' | '|' | '>' | '%' | '@' | '`'
        or else (C = '-' and then (First = Last or else S (First + 1) = ' '))
      then
         Kind := Not_Supported;
      elsif C = ''' or else C = '"' then
         if Last > First
           and then S (Last) = C
           and then not Has_Char (S, First + 1, Last - 1, C)
         then
            In_First := First + 1;
            In_Last := Last - 1;
            Ok := True;
         end if;
      else
         Ok := Plain_Value_Ok (S, First, Last);
      end if;
   end Parse_Value;

   -----------------------------------------------------------------------
   --  Config text: the YAML subset
   -----------------------------------------------------------------------

   type Part_Kind is (Outside, Mine, Other);

   type Block_State is record
      Active   : Boolean := False;
      Name     : String (1 .. Max_Key) := [others => ' '];
      Name_Len : Natural := 0;
      H_Line   : Natural := 0;
      H_Start  : Natural := 0;
      H_Stop   : Natural := 0;
      Indent   : Integer := -1;
      Members  : Natural := 0;
      D_Line   : Natural := 0;
      D_Start  : Natural := 0;
      D_Stop   : Natural := 0;
   end record;

   type Yaml_State is record
      Started      : Boolean := False;
      Seen_Section : Boolean := False;
      Part         : Part_Kind := Outside;
      Sec_Indent   : Integer := -1;
      Block        : Block_State;
   end record;

   type Where is record
      No         : Natural;
      Indent     : Natural;
      Key_Start  : Natural;
      Key_Stop   : Natural;
      Line_Start : Natural;
      Line_Stop  : Natural;
   end record;

   procedure Close_Block (State : in out Yaml_State; List : in out Entry_List)
   is
      B : Block_State renames State.Block;
   begin
      if B.Active then
         B.Active := False;
         if B.Members = 0 then
            Stop_With (List, Bad_Syntax, B.H_Line, B.H_Start, B.H_Stop);
         end if;
      end if;
   end Close_Block;

   procedure Top_Line
     (S           : String;
      State       : in out Yaml_State;
      List        : in out Entry_List;
      First, Last : Positive;
      No, Split   : Natural)
   is
      Name_Last : Integer;
   begin
      Close_Block (State, List);
      if List.Failed then
         return;
      elsif Split = 0 then
         Stop_With (List, Bad_Syntax, No, First - 1, Last);
         return;
      end if;
      Name_Last := Trim_Last (S, First, Split - 1);
      if S (First .. Name_Last) /= "astroobs" then
         State.Part := Other;
      elsif State.Seen_Section then
         Stop_With (List, Duplicate_Section, No, First - 1, Name_Last);
      elsif First_Non_Blank (S, Split + 1, Last) <= Last then
         Stop_With (List, Bad_Syntax, No, First - 1, Last);
      else
         State.Seen_Section := True;
         State.Part := Mine;
         State.Sec_Indent := -1;
      end if;
   end Top_Line;

   procedure Open_Block
     (State : in out Yaml_State; Key : String; At_Line : Where) is
   begin
      State.Block :=
        (Active   => True,
         Name     => [others => ' '],
         Name_Len => Key'Length,
         H_Line   => At_Line.No,
         H_Start  => At_Line.Key_Start,
         H_Stop   => At_Line.Key_Stop,
         others   => <>);
      State.Block.Name (1 .. Key'Length) := Key;
   end Open_Block;

   procedure Deeper_Block
     (State       : in out Yaml_State;
      List        : in out Entry_List;
      Value_Empty : Boolean;
      At_Line     : Where)
   is
      B : Block_State renames State.Block;
   begin
      if not B.Active then
         Stop_With
           (List,
            Bad_Syntax,
            At_Line.No,
            At_Line.Line_Start,
            At_Line.Line_Stop);
         return;
      elsif B.Indent < 0 then
         B.Indent := At_Line.Indent;
      end if;
      if At_Line.Indent > B.Indent then
         Stop_With
           (List, Too_Deep, At_Line.No, At_Line.Key_Start, At_Line.Key_Stop);
      elsif At_Line.Indent < B.Indent then
         Stop_With
           (List,
            Bad_Syntax,
            At_Line.No,
            At_Line.Line_Start,
            At_Line.Line_Stop);
      elsif Value_Empty then
         B.D_Line := At_Line.No;
         B.D_Start := At_Line.Key_Start;
         B.D_Stop := At_Line.Key_Stop;
      else
         B.Members := B.Members + 1;
      end if;
   end Deeper_Block;

   --  Rust member_target. Skip is True for a block header or a deeper
   --  header (no entry); Full holds the full key otherwise.
   procedure Member_Target
     (State       : in out Yaml_State;
      List        : in out Entry_List;
      Key         : String;
      Value_Empty : Boolean;
      At_Line     : Where;
      Full        : out Unbounded_String;
      Set_Line    : out Boolean;
      Skip        : out Boolean)
   is
      B : Block_State renames State.Block;
   begin
      Full := Null_Unbounded_String;
      Set_Line := False;
      Skip := True;
      if State.Sec_Indent < 0 then
         State.Sec_Indent := At_Line.Indent;
      end if;
      if B.Active and then B.D_Line /= 0 then
         if B.Indent >= 0 and then At_Line.Indent > B.Indent then
            Stop_With
              (List,
               Too_Deep,
               At_Line.No,
               At_Line.Key_Start,
               At_Line.Key_Stop);
         else
            Stop_With (List, Bad_Syntax, B.D_Line, B.D_Start, B.D_Stop);
         end if;
      elsif At_Line.Indent < State.Sec_Indent then
         Stop_With
           (List,
            Bad_Syntax,
            At_Line.No,
            At_Line.Line_Start,
            At_Line.Line_Stop);
      elsif At_Line.Indent = State.Sec_Indent then
         Close_Block (State, List);
         if List.Failed then
            return;
         elsif Key'Length > Max_Key then
            Stop_With
              (List,
               Unknown_Key,
               At_Line.No,
               At_Line.Key_Start,
               At_Line.Key_Stop);
         elsif Value_Empty then
            Open_Block (State, Key, At_Line);
         else
            Full := To_Unbounded_String (Key);
            Skip := False;
         end if;
      else
         Deeper_Block (State, List, Value_Empty, At_Line);
         if not List.Failed and then not Value_Empty then
            Set_Line := Key = "set";
            Full :=
              To_Unbounded_String
                (B.Name (1 .. B.Name_Len)
                 & (if Set_Line then "" else "." & Key));
            Skip := False;
            if Length (Full) > Max_Key then
               Stop_With
                 (List,
                  Unknown_Key,
                  At_Line.No,
                  At_Line.Key_Start,
                  At_Line.Key_Stop);
            end if;
         end if;
      end if;
   end Member_Target;

   procedure Member_Line
     (S           : String;
      State       : in out Yaml_State;
      List        : in out Entry_List;
      First, Last : Positive;
      At_Line     : Where;
      Split       : Natural)
   is
      Key_Last    : Integer;
      Value_First : Integer;
      Full        : Unbounded_String;
      Set_Line    : Boolean;
      Skip        : Boolean;
      In_First    : Positive;
      In_Last     : Natural;
      Kind        : Config_Error_Kind;
      Ok          : Boolean;
   begin
      if S (First) = '-' and then (First = Last or else S (First + 1) = ' ')
      then
         Stop_With
           (List,
            Not_Supported,
            At_Line.No,
            At_Line.Line_Start,
            At_Line.Line_Stop);
         return;
      elsif Split = 0 then
         Stop_With
           (List,
            Bad_Syntax,
            At_Line.No,
            At_Line.Line_Start,
            At_Line.Line_Stop);
         return;
      end if;
      Key_Last := Trim_Last (S, First, Split - 1);
      Value_First := First_Non_Blank (S, Split + 1, Last);
      for I in First .. Key_Last loop
         if not Is_Key_Char (S (I)) then
            Stop_With
              (List,
               (if S (First) in '[' | '{' | '?' | '&' | '*' | '!'
                then Not_Supported
                else Bad_Syntax),
               At_Line.No,
               At_Line.Key_Start,
               At_Line.Key_Stop);
            return;
         end if;
      end loop;
      if Key_Last < First then
         Stop_With
           (List, Bad_Syntax, At_Line.No, At_Line.Key_Start, At_Line.Key_Stop);
         return;
      end if;
      Member_Target
        (State,
         List,
         S (First .. Key_Last),
         Value_First > Last,
         At_Line,
         Full,
         Set_Line,
         Skip);
      if List.Failed or else Skip then
         return;
      end if;
      Parse_Value (S, Value_First, Last, In_First, In_Last, Kind, Ok);
      if not Ok then
         Stop_With (List, Kind, At_Line.No, Value_First - 1, Last);
         return;
      end if;
      declare
         Item : Entry_Type;
         Text : constant String := To_String (Full);
      begin
         Item.Key (1 .. Text'Length) := Text;
         Item.Key_Len := Text'Length;
         Item.Value_First := In_First;
         Item.Value_Last := In_Last;
         Item.Line := At_Line.No;
         Item.Key_Start := At_Line.Key_Start;
         Item.Key_Stop := At_Line.Key_Stop;
         Item.Value_Start := In_First - 1;
         Item.Value_Stop := In_Last;
         Item.Set_Line := Set_Line;
         Add_Entry (List, Item);
      end;
   end Member_Line;

   procedure Handle_Line
     (S         : String;
      State     : in out Yaml_State;
      List      : in out Entry_List;
      Raw_First : Positive;
      Raw_Last  : Integer;
      No        : Natural)
   is
      Indent     : Natural := 0;
      Body_First : Positive;
      Body_Last  : Integer;
      Split      : Natural;
   begin
      while Raw_First + Indent <= Raw_Last
        and then Is_Blank (S (Raw_First + Indent))
      loop
         Indent := Indent + 1;
      end loop;
      if Has_Char (S, Raw_First, Raw_First + Indent - 1, HT) then
         Stop_With
           (List, Bad_Syntax, No, Raw_First - 1, Raw_First - 1 + Indent);
         return;
      end if;
      Body_First := Raw_First + Indent;
      Body_Last := Strip_Comment (S, Body_First, Raw_Last);
      if Body_Last < Body_First then
         return;
      elsif Indent = 0 and then S (Body_First .. Body_Last) = "---" then
         if State.Started then
            Stop_With (List, Bad_Syntax, No, Raw_First - 1, Raw_First + 2);
         end if;
         State.Started := True;
         return;
      end if;
      State.Started := True;
      Split := Find_Split (S, Body_First, Body_Last);
      if Indent = 0 then
         Top_Line (S, State, List, Body_First, Body_Last, No, Split);
      elsif State.Part = Outside then
         Stop_With (List, Bad_Syntax, No, Body_First - 1, Body_Last);
      elsif State.Part = Mine then
         Member_Line
           (S,
            State,
            List,
            Body_First,
            Body_Last,
            (No         => No,
             Indent     => Indent,
             Key_Start  => Body_First - 1,
             Key_Stop   =>
               (if Split > 0
                then Trim_Last (S, Body_First, Split - 1)
                else Body_Last),
             Line_Start => Body_First - 1,
             Line_Stop  => Body_Last),
            Split);
      end if;
   end Handle_Line;

   procedure Scan_Yaml (S : String; List : out Entry_List) is
      State    : Yaml_State;
      Pos      : Positive := S'First;
      No       : Natural := 0;
      Stop     : Integer;
      Raw_Last : Integer;
   begin
      List.Count := 0;
      List.Failed := False;
      while Pos <= S'Last and then not List.Failed loop
         Stop := Pos;
         while Stop <= S'Last and then S (Stop) /= LF loop
            Stop := Stop + 1;
         end loop;
         Raw_Last := Stop - 1;
         if Raw_Last >= Pos and then S (Raw_Last) = CR then
            Raw_Last := Raw_Last - 1;
         end if;
         No := No + 1;
         Handle_Line (S, State, List, Pos, Raw_Last, No);
         Pos := Stop + 1;
      end loop;
      if not List.Failed then
         Close_Block (State, List);
      end if;
   end Scan_Yaml;

   -----------------------------------------------------------------------
   --  Config text: .env
   -----------------------------------------------------------------------

   procedure Env_Entry
     (S                     : String;
      List                  : in out Entry_List;
      Name_First, Name_Last : Positive;
      Val_First             : Positive;
      Val_Last              : Integer;
      No                    : Natural)
   is
      Item : Entry_Type;
      Pos  : Positive := Name_First + Prefix'Length;
      Len  : Natural := 0;
      VF   : Positive := Val_First;
      VL   : Integer := Val_Last;
   begin
      Item.Line := No;
      Item.Key_Start := Pos - 1;
      Item.Key_Stop := Name_Last;
      while Pos <= Name_Last loop
         declare
            C : Character := S (Pos);
         begin
            if Character'Pos (C) >= 128 or else Len >= Max_Key then
               Stop_With (List, Unknown_Key, No, Item.Key_Start, Name_Last);
               return;
            elsif C = '_' and then Pos < Name_Last and then S (Pos + 1) = '_'
            then
               C := '.';
               Pos := Pos + 1;
            elsif C in 'A' .. 'Z' then
               C := Character'Val (Character'Pos (C) + 32);
            end if;
            Len := Len + 1;
            Item.Key (Len) := C;
            Pos := Pos + 1;
         end;
      end loop;
      Item.Key_Len := Len;
      if VL > VF
        and then (S (VF) = '"' or else S (VF) = ''')
        and then S (VL) = S (VF)
      then
         VF := VF + 1;
         VL := VL - 1;
      end if;
      Item.Value_First := VF;
      Item.Value_Last := VL;
      Item.Value_Start := VF - 1;
      Item.Value_Stop := VL;
      Add_Entry (List, Item);
   end Env_Entry;

   procedure Env_Line
     (S     : String;
      List  : in out Entry_List;
      First : Positive;
      Last  : Integer;
      No    : Natural)
   is
      B_First   : Integer := First_Non_Blank (S, First, Last);
      B_Last    : constant Integer := Trim_Last (S, First, Last);
      Eq        : Natural := 0;
      Name_Last : Integer;
   begin
      if B_First > B_Last or else S (B_First) = '#' then
         return;
      end if;
      if B_Last - B_First >= 6 and then S (B_First .. B_First + 6) = "export "
      then
         B_First := First_Non_Blank (S, B_First + 7, B_Last);
      end if;
      if B_Last - B_First + 1 < Prefix'Length
        or else S (B_First .. B_First + Prefix'Length - 1) /= Prefix
      then
         return;
      end if;
      for I in B_First .. B_Last loop
         if S (I) = '=' then
            Eq := I;
            exit;
         end if;
      end loop;
      if Eq = 0 then
         Stop_With (List, Bad_Syntax, No, B_First - 1, B_Last);
         return;
      end if;
      Name_Last := Trim_Last (S, B_First, Eq - 1);
      declare
         VF : constant Integer := First_Non_Blank (S, Eq + 1, B_Last);
      begin
         Env_Entry (S, List, B_First, Name_Last, VF, B_Last, No);
      end;
   end Env_Line;

   procedure Scan_Env (S : String; List : out Entry_List) is
      Pos      : Positive := S'First;
      No       : Natural := 0;
      Stop     : Integer;
      Raw_Last : Integer;
   begin
      List.Count := 0;
      List.Failed := False;
      while Pos <= S'Last and then not List.Failed loop
         Stop := Pos;
         while Stop <= S'Last and then S (Stop) /= LF loop
            Stop := Stop + 1;
         end loop;
         Raw_Last := Stop - 1;
         No := No + 1;
         Env_Line (S, List, Pos, Raw_Last, No);
         Pos := Stop + 1;
      end loop;
   end Scan_Env;

   -----------------------------------------------------------------------
   --  Apply
   -----------------------------------------------------------------------

   function Located
     (Item : Entry_Type; Kind : Config_Error_Kind) return Config_Result
   is (if Kind in Unknown_Key | Duplicate_Key
       then Fail (Kind, Item.Line, Item.Key_Start, Item.Key_Stop)
       else Fail (Kind, Item.Line, Item.Value_Start, Item.Value_Stop));

   procedure Apply_Phase
     (Target : in out Settings_Record;
      S      : String;
      List   : Entry_List;
      Phase  : Natural;
      Result : out Config_Result)
   is
      Kind : Config_Error_Kind;
      Ok   : Boolean;
      Num  : Real;
   begin
      Result := (Ok => True, Count => List.Count);
      for I in 1 .. List.Count loop
         declare
            E    : Entry_Type renames List.Items (I);
            Key  : constant String := E.Key (1 .. E.Key_Len);
            Text : constant String := S (E.Value_First .. E.Value_Last);
            Set  : constant Boolean := Is_Set_Key (Key);
            Sd   : constant Boolean := Ends_With (Key, "_sd");
         begin
            Ok := True;
            Kind := Unknown_Key;
            if Phase = 0 and then Set then
               Set_Named_Kind (Target, Key, Text, Kind, Ok);
            elsif not Set and then Sd = (Phase = 2) and then Phase > 0 then
               Parse_Number (Text, Num, Ok);
               Kind := Bad_Number;
               if Ok then
                  Set_Number (Target, Key, Num, Kind, Ok);
               end if;
            end if;
            if not Ok then
               Result := Located (E, Kind);
               return;
            end if;
         end;
      end loop;
   end Apply_Phase;

   procedure Apply_Entries
     (Item   : in out Settings_Record;
      S      : String;
      List   : Entry_List;
      Result : out Config_Result)
   is
      Target : Settings_Record := Item;
   begin
      for I in 1 .. List.Count loop
         declare
            E : Entry_Type renames List.Items (I);
         begin
            for J in 1 .. I - 1 loop
               if List.Items (J).Key (1 .. List.Items (J).Key_Len)
                 = E.Key (1 .. E.Key_Len)
               then
                  Result := Located (E, Duplicate_Key);
                  return;
               end if;
            end loop;
            if E.Set_Line and then not Is_Set_Key (E.Key (1 .. E.Key_Len)) then
               Result := Located (E, Unknown_Key);
               return;
            end if;
         end;
      end loop;
      if List.Failed then
         Result := (Ok => False, Failure => List.Failure);
         return;
      end if;
      for Phase in 0 .. 2 loop
         Apply_Phase (Target, S, List, Phase, Result);
         if not Result.Ok then
            return;
         end if;
      end loop;
      Item := Target;
      Result := (Ok => True, Count => List.Count);
   end Apply_Entries;

   procedure Apply_Yaml
     (Item : in out Settings_Record; Text : String; Result : out Config_Result)
   is
      S    : constant String (1 .. Text'Length) := Text;
      List : Entry_List;
   begin
      Scan_Yaml (S, List);
      Apply_Entries (Item, S, List, Result);
   end Apply_Yaml;

   procedure Apply_Env_Text
     (Item : in out Settings_Record; Text : String; Result : out Config_Result)
   is
      S    : constant String (1 .. Text'Length) := Text;
      List : Entry_List;
   begin
      Scan_Env (S, List);
      Apply_Entries (Item, S, List, Result);
   end Apply_Env_Text;

   procedure Read_File
     (Name : String; Item : in out Settings_Record; Result : out Config_Result)
   is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Name);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & LF);
      end loop;
      Ada.Text_IO.Close (File);
      Apply_Yaml (Item, To_String (Text), Result);
   exception
      when
        Ada.Text_IO.Name_Error
        | Ada.Text_IO.Use_Error
        | Ada.Text_IO.Status_Error
      =>
         Result := Fail (Bad_Syntax);
   end Read_File;

   -----------------------------------------------------------------------
   --  The _with forms
   -----------------------------------------------------------------------

   Ab_Default    : constant Real := 243.0 / 5.0;
   St_Default    : constant Real := 211.0 / 10.0;
   Fried_Default : constant Real := 49.0 / 50.0;

   function Of_FD (R : FD.Result; Shift : Real) return Value_Result
   is (if R.Ok
       then (Ok => True, Value => R.Value + Shift)
       else (Ok => False, Failure => R.Failure));

   function AB_Magnitude_With
     (Item : Settings_Record; Flux_Density : Real) return Value_Result
   is (Of_FD
         (FD.AB_Magnitude (Flux_Density), Ab_Default - Item.Ab_Zero_Point));

   function Flux_Density_From_AB_With
     (Item : Settings_Record; Magnitude : Real) return Value_Result
   is (Of_FD
         (FD.Flux_Density_From_AB
            (Magnitude - (Ab_Default - Item.Ab_Zero_Point)),
          0.0));

   function ST_Magnitude_With
     (Item : Settings_Record; Flux_Density : Real) return Value_Result
   is (Of_FD
         (FD.ST_Magnitude (Flux_Density), St_Default - Item.St_Zero_Point));

   function Flux_Density_From_ST_With
     (Item : Settings_Record; Magnitude : Real) return Value_Result
   is (Of_FD
         (FD.Flux_Density_From_ST
            (Magnitude + (Item.St_Zero_Point - St_Default)),
          0.0));

   function Of_SE (R : SE.Result; Factor : Real) return Value_Result
   is (if R.Ok
       then (Ok => True, Value => R.Value * Factor)
       else (Ok => False, Failure => R.Failure));

   function Dawes_Limit_With
     (Item : Settings_Record; Aperture : Real) return Value_Result
   is (Of_SE (SE.Dawes_Limit (Aperture), Item.Dawes_Coefficient / 116.0));

   function Seeing_Fwhm_Fried_With
     (Item : Settings_Record; Wavelength, R0 : Real) return Value_Result
   is (Of_SE
         (SE.Seeing_Fwhm_Fried (Wavelength, R0),
          Item.Seeing_Fried_Factor / Fried_Default));

   function Seeing_Fwhm_Power_With
     (Item                                       : Settings_Record;
      Fwhm_Ref, Wavelength, Reference_Wavelength : Real) return Value_Result
   is
      R : constant SE.Result :=
        SE.Seeing_Fwhm_Power (Fwhm_Ref, Wavelength, Reference_Wavelength);
   begin
      if not R.Ok or else Item.Seeing_Wavelength_Exp = Seeing_Default then
         return Of_SE (R, 1.0);
      end if;
      return
        (Ok    => True,
         Value =>
           Fwhm_Ref
           * Ada.Numerics.Long_Elementary_Functions.Exp
               (Item.Seeing_Wavelength_Exp
                * Ada.Numerics.Long_Elementary_Functions.Log
                    (Wavelength / Reference_Wavelength)));
   end Seeing_Fwhm_Power_With;

   function Rayleigh_Optical_Depth_With
     (Item                                                        :
        Settings_Record;
      Tau_Ref, Wavelength, Wavelength_Ref, Pressure, Pressure_Ref : Real)
      return Value_Result
   is
      R : constant EX.Result :=
        EX.Rayleigh_Optical_Depth
          (Tau_Ref, Wavelength, Wavelength_Ref, Pressure, Pressure_Ref);
   begin
      if not R.Ok then
         return (Ok => False, Failure => R.Failure);
      elsif Item.Rayleigh_Exponent = 4.0 then
         return (Ok => True, Value => R.Value);
      end if;
      return
        (Ok    => True,
         Value =>
           (Tau_Ref * (Pressure / Pressure_Ref))
           * Ada.Numerics.Long_Elementary_Functions."**"
               (Wavelength_Ref / Wavelength, Item.Rayleigh_Exponent));
   end Rayleigh_Optical_Depth_With;
end Ricemath_Astro_Obs.Settings;
